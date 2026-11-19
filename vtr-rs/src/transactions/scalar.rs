use super::{Transaction, TransactionBlockView, TransactionQuery, validate_transaction};
use crate::{
    Error, Result,
    records::{GeneratorId, Generators, RecordKind},
    schema::{TypeId, Types},
    wire::Cursor,
};

pub(super) fn eligible(
    types: &Types,
    generators: &Generators,
    rows: &[Transaction],
) -> Option<TypeId> {
    let datatype = generators.get(rows.first()?.generator).ok()?.payload_type;
    let words = types.get(datatype).ok()?.unsigned_words()?;
    if words > 256 {
        return None;
    }
    rows.iter()
        .all(|tx| {
            generators.get(tx.generator).is_ok_and(|generator| {
                generator.kind == RecordKind::Transaction && generator.payload_type == datatype
            }) && tx.attributes.is_empty()
                && tx.events.is_empty()
                && tx.stages.is_empty()
                && tx.child_blocks.is_empty()
        })
        .then_some(datatype)
}

pub(super) fn encode(
    types: &Types,
    datatype: TypeId,
    rows: &[&Transaction],
    ids: &[GeneratorId],
) -> Result<Vec<u8>> {
    let words = types
        .get(datatype)?
        .unsigned_words()
        .ok_or_else(|| Error::corrupt("invalid scalar page datatype"))?;
    let mut out = vec![2];
    out.extend_from_slice(&datatype.to_le_bytes());
    out.extend_from_slice(&super::checked_u32(rows.len())?.to_le_bytes());
    let mut values = Vec::with_capacity(rows.len());
    for column in 0..6 + words {
        let value = |tx: &Transaction| -> u64 {
            match column {
                0 => tx.id,
                1 => ids.binary_search(&tx.generator).unwrap() as u64,
                2 => tx.begin,
                3 => tx.end - tx.begin,
                4 => tx.parent,
                5 => u64::from((tx.span_kind << 4) | tx.status),
                _ => u64::from_le_bytes(
                    tx.payload[(column - 6) * 8..(column - 5) * 8]
                        .try_into()
                        .unwrap(),
                ),
            }
        };
        values.clear();
        values.extend(rows.iter().map(|row| value(row)));
        if column == 0 {
            for i in (1..values.len()).rev() {
                values[i] -= values[i - 1];
            }
        }
        if column == 2 {
            for i in (1..values.len()).rev() {
                values[i] = crate::varint::zigzag(values[i].wrapping_sub(values[i - 1]) as i64);
            }
        }
        let used = values.iter().fold(0, |used, value| used | value);
        let mut width = (64 - used.leading_zeros()).div_ceil(8) as usize;
        let mut relative = false;
        if column >= 6 && width > 1 {
            let difference =
                |value: u64, id: u64| crate::varint::zigzag(value.wrapping_sub(id) as i64);
            let used = values
                .iter()
                .zip(rows)
                .fold(0, |used, (&value, row)| used | difference(value, row.id));
            let bytes = (64 - used.leading_zeros()).div_ceil(8) as usize;
            if bytes < width {
                relative = true;
                width = bytes;
                for (value, row) in values.iter_mut().zip(rows) {
                    *value = difference(*value, row.id);
                }
            }
        }
        if column >= 6 && !relative && (1..16).contains(&used) {
            let bits = if used < 2 {
                1u8
            } else if used < 4 {
                2
            } else {
                4
            };
            out.push(9 + bits.trailing_zeros() as u8);
            for group in values.chunks(8 / usize::from(bits)) {
                out.push(group.iter().enumerate().fold(0, |byte, (i, &v)| {
                    byte | (v as u8) << (i * usize::from(bits))
                }));
            }
            continue;
        }
        out.push(width as u8 | if relative { 16 } else { 0 });
        let start = out.len();
        out.resize(start + width * rows.len(), 0);
        for (byte, plane) in out[start..].chunks_mut(rows.len()).enumerate() {
            for (destination, value) in plane.iter_mut().zip(&values) {
                *destination = (value >> (byte * 8)) as u8;
            }
        }
    }
    Ok(out)
}

pub(super) fn plane_length(column: usize, descriptor: u8, count: usize) -> Result<usize> {
    let width = if column >= 6 {
        descriptor & !16
    } else {
        descriptor
    };
    if column >= 6 && (9..=11).contains(&descriptor) {
        return Ok(count.div_ceil(8 >> (descriptor - 9)));
    }
    if width > 8 {
        return Err(Error::Corrupt("invalid scalar column width"));
    }
    usize::from(width)
        .checked_mul(count)
        .ok_or(Error::Corrupt("scalar plane size overflow"))
}

pub(super) fn decode<const SELECTIVE: bool, const IDS: bool>(
    raw: &[u8],
    expected: u64,
    view: &TransactionBlockView<'_>,
    mut visit: impl FnMut(Transaction) -> bool,
    query: Option<TransactionQuery>,
    selected_ids: &[u64],
) -> Result<bool> {
    let types = view.types;
    let generators = view.generators;
    let ids = &view.directory.ids;
    let limit = view.max_payload_bytes;
    let mut cursor = Cursor::new(raw);
    if cursor.byte()? != 2 {
        return Err(Error::Corrupt("invalid scalar page discriminator"));
    }
    let datatype = cursor.u32()?;
    let count = cursor.u32()? as usize;
    let words = types
        .get(datatype)?
        .unsigned_words()
        .ok_or_else(|| Error::corrupt("invalid scalar page datatype"))?;
    if count == 0
        || count as u64 != expected
        || words > 256
        || words * 8 > limit
        || count > raw.len()
    {
        return Err(Error::Corrupt("invalid scalar page schema/count"));
    }
    let mut planes = Vec::new();
    let mut widths = Vec::new();
    let mut relative = Vec::with_capacity(6 + words);
    for column in 0..6 + words {
        let descriptor = cursor.byte()?;
        let predicted = column >= 6 && descriptor & 16 != 0;
        relative.push(predicted);
        let width = usize::from(if predicted {
            descriptor ^ 16
        } else {
            descriptor
        });
        let data = cursor.take(plane_length(column, descriptor, count)?)?;
        if width > 8 {
            let used = (count % 8) << (width - 9);
            if (!used.is_multiple_of(8) && data[data.len() - 1] >> (used % 8) != 0)
                || data.iter().all(|&b| b == 0)
            {
                return Err(Error::Corrupt("invalid packed scalar column"));
            }
        } else if width != 0 && data[data.len() - count..].iter().all(|byte| *byte == 0) {
            return Err(Error::Corrupt("noncanonical scalar column width"));
        }
        planes.push(data);
        widths.push(width);
    }
    cursor.done()?;
    let declarations = ids
        .iter()
        .map(|&id| generators.get(id))
        .collect::<Result<Vec<_>>>()?;
    let mut id = 0u64;
    let mut begin = 0u64;
    for row in 0..count {
        let value = |column: usize| -> u64 {
            if widths[column] > 8 {
                let bits = 1 << (widths[column] - 9);
                let index = row * bits;
                return u64::from((planes[column][index / 8] >> (index % 8)) & ((1 << bits) - 1));
            }
            (0..widths[column]).fold(0, |value, byte| {
                value | u64::from(planes[column][byte * count + row]) << (byte * 8)
            })
        };
        let declaration = *declarations
            .get(
                usize::try_from(value(1))
                    .map_err(|_| Error::Corrupt("invalid scalar generator index"))?,
            )
            .ok_or_else(|| Error::corrupt("invalid scalar generator index"))?;
        let generator = declaration.id;
        if declaration.kind != RecordKind::Transaction || declaration.payload_type != datatype {
            return Err(Error::Corrupt("scalar generator schema mismatch"));
        }
        let classification = value(5);
        if classification > 255 {
            return Err(Error::Corrupt("scalar classification overflows"));
        }
        let time = value(2);
        begin = if row == 0 {
            time
        } else {
            begin.wrapping_add(crate::varint::unzigzag(time) as u64)
        };
        let end = begin
            .checked_add(value(3))
            .ok_or_else(|| Error::corrupt("scalar interval overflows"))?;
        let distance = value(0);
        id = id
            .checked_add(distance)
            .filter(|_| distance != 0)
            .ok_or(Error::Corrupt("invalid scalar ID delta"))?;
        let mut tx = Transaction {
            id,
            parent: value(4),
            generator,
            begin,
            end,
            status: classification as u8 & 15,
            span_kind: classification as u8 >> 4,
            ..Transaction::default()
        };
        // Unsigned planes are validated as columns, independently of row materialization.
        if (!SELECTIVE || query.is_none_or(|query| query.matches_owner(&tx)))
            && (!IDS || selected_ids.binary_search(&tx.id).is_ok())
        {
            tx.payload.reserve_exact(words * 8);
            for (column, &predicted) in relative.iter().enumerate().skip(6) {
                let value = value(column);
                let word = if predicted {
                    id.wrapping_add(crate::varint::unzigzag(value) as u64)
                } else {
                    value
                };
                tx.payload.extend_from_slice(&word.to_le_bytes());
            }
        }
        validate_transaction(&tx, declaration, u64::MAX)?;
        if !visit(tx) {
            return Ok(false);
        }
    }
    Ok(true)
}
