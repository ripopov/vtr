//! Waveform block framing, column transforms, and activity scans.

mod encode;
pub(crate) use encode::{BlockInput, EncodedColumn, EncodedColumns, EncoderScratch, encode};

use crate::{
    codec::Decompressor,
    error::{Error, Result},
    hierarchy::SignalKind,
    signal::{SignalValue, packed_len},
    varint::Reader,
    wire::Cursor,
    xform::{self, Xform},
};

pub(crate) const IMPLICIT_TICK_LIMIT: u32 = 1 << 20;
pub const HEADER_LEN: usize = 40;
pub const INDEX_ENTRY_LEN: usize = 16;
pub const NO_BLOCK: u32 = u32::MAX;
pub const COMPACT_FLAG: u32 = 1 << 31;
pub static CODE_BYTES: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

#[derive(Clone, Copy, Debug)]
pub struct BlockHeader {
    pub start_time: u64,
    pub end_time: u64,
    pub n_times: u32,
    pub n_signals: u32,
    pub group_size: u32,
    pub n_dirty: u32,
    pub n_groups: u32,
    pub tt_len: u32,
}

impl BlockHeader {
    pub fn parse(payload: &[u8]) -> Result<Self> {
        let mut cursor = Cursor::new(payload);
        let header = BlockHeader {
            start_time: cursor.u64()?,
            end_time: cursor.u64()?,
            n_times: cursor.u32()?,
            n_signals: cursor.u32()?,
            group_size: cursor.u32()?,
            n_dirty: cursor.u32()?,
            n_groups: cursor.u32()?,
            tt_len: cursor.u32()?,
        };
        let size = (header.tt_len as usize)
            .checked_add(HEADER_LEN)
            .and_then(|n| n.checked_add((header.n_dirty as usize).checked_mul(INDEX_ENTRY_LEN)?))
            .and_then(|n| n.checked_add((header.n_groups as usize).checked_mul(4)?))
            .ok_or_else(|| Error::corrupt("signal block index size overflow"))?;
        if size > payload.len() {
            return Err(Error::Corrupt("signal block index exceeds section"));
        }
        Ok(header)
    }

    pub(crate) fn implicit_times(&self) -> Result<Option<Vec<u64>>> {
        if self.tt_len != 0 {
            return Ok(None);
        }
        if !(1..=IMPLICIT_TICK_LIMIT).contains(&self.n_times)
            || self.end_time.checked_sub(self.start_time) != Some(u64::from(self.n_times - 1))
        {
            return Err(Error::Corrupt("invalid implicit time axis"));
        }
        Ok(Some((self.start_time..=self.end_time).collect()))
    }

    #[must_use]
    pub fn index_off(&self) -> usize {
        HEADER_LEN + self.tt_len as usize
    }
    #[must_use]
    pub fn prev_off(&self) -> usize {
        self.index_off() + self.n_dirty as usize * INDEX_ENTRY_LEN
    }
    #[must_use]
    pub fn data_off(&self) -> usize {
        self.prev_off() + self.n_groups as usize * 4
    }
}

pub fn decode_time_table(p: &[u8], h: &BlockHeader, d: &mut Decompressor) -> Result<Vec<u64>> {
    if let Some(times) = h.implicit_times()? {
        return Ok(times);
    }
    let blob = &p[HEADER_LEN..h.index_off()];
    let mut raw = Vec::new();
    crate::wire::decompress_blob(blob, None, d, &mut raw)?;
    h.explicit_times(&raw)
}

impl BlockHeader {
    pub(crate) fn explicit_times(&self, raw: &[u8]) -> Result<Vec<u64>> {
        let mut r = Reader::new(raw);
        let first = r.u64()?;
        if first != self.start_time || self.n_times == 0 || self.end_time < first {
            return Err(Error::Corrupt("invalid wave time bounds"));
        }
        let mut prefix = 1;
        if r.buf.get(r.pos) == Some(&0) {
            r.u8()?;
            prefix = r.u32()?;
            if !(2..=IMPLICIT_TICK_LIMIT).contains(&prefix)
                || prefix >= self.n_times
                || u64::from(prefix - 1) > self.end_time - first
            {
                return Err(Error::Corrupt("invalid consecutive tick prefix"));
            }
        }
        if (self.n_times - prefix) as usize > raw.len() - r.pos {
            return Err(Error::Corrupt("invalid wave time count"));
        }
        let mut out = Vec::with_capacity(self.n_times as usize);
        let mut time = first + u64::from(prefix - 1);
        out.extend(first..=time);
        for _ in prefix..self.n_times {
            let delta = r.u64()?;
            if delta == 0 {
                return Err(Error::Corrupt("duplicate wave timestamp"));
            }
            time = time
                .checked_add(delta)
                .ok_or(Error::Corrupt("wave time overflow"))?;
            out.push(time);
        }
        if r.pos != raw.len() || time != self.end_time {
            return Err(Error::Corrupt("wave time table bounds disagree"));
        }
        Ok(out)
    }
}

#[must_use]
pub fn find_group(p: &[u8], h: &BlockHeader, group: u32) -> Option<(u32, u64)> {
    let base = h.index_off();
    let n = h.n_dirty as usize;
    let entry = |i: usize| {
        let e = &p[base + i * INDEX_ENTRY_LEN..base + (i + 1) * INDEX_ENTRY_LEN];
        (
            u32::from_le_bytes(e[0..4].try_into().unwrap()),
            u32::from_le_bytes(e[4..8].try_into().unwrap()),
            u64::from_le_bytes(e[8..16].try_into().unwrap()),
        )
    };
    let (mut lo, mut hi) = (0usize, n);
    while lo < hi {
        let mid = usize::midpoint(lo, hi);
        let (g, clen, off) = entry(mid);
        match g.cmp(&group) {
            std::cmp::Ordering::Equal => return Some((clen, off)),
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
        }
    }
    None
}

pub fn dirty_groups<'a>(
    p: &'a [u8],
    h: &BlockHeader,
) -> impl Iterator<Item = (u32, u32, u64)> + 'a + use<'a> {
    let base = h.index_off();
    (0..h.n_dirty as usize).map(move |i| {
        let e = &p[base + i * INDEX_ENTRY_LEN..base + (i + 1) * INDEX_ENTRY_LEN];
        (
            u32::from_le_bytes(e[0..4].try_into().unwrap()),
            u32::from_le_bytes(e[4..8].try_into().unwrap()),
            u64::from_le_bytes(e[8..16].try_into().unwrap()),
        )
    })
}

#[must_use]
pub fn prev_dirty(p: &[u8], h: &BlockHeader, group: u32) -> u32 {
    if group >= h.n_groups {
        return NO_BLOCK;
    }
    let o = h.prev_off() + group as usize * 4;
    u32::from_le_bytes(p[o..o + 4].try_into().unwrap())
}

pub fn group_container<'a>(p: &'a [u8], h: &BlockHeader, clen: u32, off: u64) -> Result<&'a [u8]> {
    let s = h.data_off() + off as usize;
    let e = s + clen as usize;
    if e > p.len() {
        return Err(Error::Corrupt("group container out of range"));
    }
    Ok(&p[s..e])
}

pub(crate) struct Run<'a> {
    pub(crate) first: u32,
    pub(crate) count: u32,
    pub(crate) transform: Xform,
    pub(crate) blob: &'a [u8],
}
pub(crate) struct Group<'a> {
    pub(crate) first: u32,
    pub(crate) count: u32,
    pub(crate) aliases: Vec<(u32, u32)>,
    pub(crate) frames: &'a [u8],
    pub(crate) runs: Vec<Run<'a>>,
}

impl<'a> Group<'a> {
    pub(crate) fn parse(
        data: &'a [u8],
        header: &BlockHeader,
        id: u32,
        kinds: &[SignalKind],
    ) -> Result<Self> {
        let mut cursor = Cursor::new(data);
        let first = id
            .checked_mul(header.group_size)
            .ok_or_else(|| Error::corrupt("wave group index overflow"))?;
        let count = cursor.id()?;
        if count == 0 || count != header.group_size.min(header.n_signals - first) {
            return Err(Error::Corrupt("invalid wave group signal count"));
        }
        let alias_count = cursor.id()?;
        if alias_count > count || alias_count as usize > cursor.remaining() / 2 {
            return Err(Error::Corrupt("invalid wave alias count"));
        }
        let mut aliases = Vec::with_capacity(alias_count as usize);
        let mut previous = None;
        for _ in 0..alias_count {
            let local = cursor.id()?;
            let target = cursor.id()?;
            if local >= count
                || previous.is_some_and(|old| old >= local)
                || target >= first + local
                || kinds[target as usize] != kinds[(first + local) as usize]
            {
                return Err(Error::Corrupt("invalid wave alias"));
            }
            previous = Some(local);
            aliases.push((first + local, target));
        }
        let frames = cursor.blob()?;
        let run_count = cursor.id()?;
        if run_count > count || run_count as usize > cursor.remaining() / 3 {
            return Err(Error::Corrupt("invalid wave run count"));
        }
        let mut entries = Vec::with_capacity(run_count as usize);
        let mut signal = first;
        for _ in 0..run_count {
            let size = cursor.id()?;
            let transform = Xform::from_u8(cursor.byte()?)
                .ok_or_else(|| Error::corrupt("unknown wave transform"))?;
            let length = usize::try_from(cursor.var()?)
                .map_err(|_| Error::Corrupt("wave run size exceeds usize"))?;
            if size == 0 || size > first + count - signal {
                return Err(Error::Corrupt("invalid wave run range"));
            }
            entries.push((signal, size, transform, length));
            signal += size;
        }
        if signal != first + count {
            return Err(Error::Corrupt("wave runs do not cover group"));
        }
        let mut runs = Vec::with_capacity(run_count as usize);
        for (first, count, transform, length) in entries {
            runs.push(Run {
                first,
                count,
                transform,
                blob: cursor.take(length)?,
            });
        }
        cursor.done()?;
        Ok(Self {
            first,
            count,
            aliases,
            frames,
            runs,
        })
    }

    pub(crate) fn alias(&self, signal: u32) -> Option<u32> {
        self.aliases
            .binary_search_by_key(&signal, |&(alias, _)| alias)
            .ok()
            .map(|index| self.aliases[index].1)
    }
}

impl Run<'_> {
    pub(crate) fn decode_columns(
        &self,
        decoder: &mut Decompressor,
        out: &mut Vec<u8>,
    ) -> Result<Vec<std::ops::Range<usize>>> {
        crate::wire::decompress_blob(self.blob, None, decoder, out)?;
        let mut cursor = Cursor::new(out);
        if self.count as usize > out.len() {
            return Err(Error::Corrupt("wave run count exceeds data"));
        }
        let mut ranges = Vec::with_capacity(self.count as usize);
        let mut end = 0usize;
        for _ in 0..self.count {
            let length = usize::try_from(cursor.var()?)
                .map_err(|_| Error::Corrupt("column size exceeds usize"))?;
            let start = end;
            end = start
                .checked_add(length)
                .ok_or(Error::Corrupt("column size overflow"))?;
            ranges.push(start..end);
        }
        if end != cursor.remaining() {
            return Err(Error::Corrupt("wave columns do not cover run"));
        }
        let header = out.len() - end;
        for range in &mut ranges {
            range.start += header;
            range.end += header;
        }
        Ok(ranges)
    }
}

fn split_column(col: &[u8], kind: SignalKind) -> Result<(&[u8], &[u8], Option<usize>)> {
    let mut r = Reader::new(col);
    let word = r.u64()?;
    let hlen = (word >> 2) as usize;
    if r.pos + hlen > col.len() {
        return Err(Error::Corrupt("column header stream exceeds column"));
    }
    let w = if word & 2 == 0 {
        None
    } else {
        match kind {
            SignalKind::Bits { width, states } => Some(if word & 1 != 0 {
                packed_len(width, states)
            } else {
                (width as usize).div_ceil(8)
            }),
            SignalKind::Real => Some(8),
            SignalKind::VarLen => {
                return Err(Error::Corrupt("variable-length column marked eligible"));
            }
        }
    };
    Ok((&col[r.pos..r.pos + hlen], &col[r.pos + hlen..], w))
}

pub fn untransform_column(
    col: &mut Vec<u8>,
    kind: SignalKind,
    x: Xform,
    tmp: &mut Vec<u8>,
) -> Result<()> {
    if x == Xform::None || col.is_empty() || matches!(kind, SignalKind::Bits { width: 1, .. }) {
        return Ok(());
    }
    if col[0] == 0 {
        RegularWords::parse(col, kind)?;
        return Ok(());
    }
    let (_, val, width) = split_column(col, kind)?;
    let Some(width) = width else { return Ok(()) };
    let start = col.len() - val.len();
    if x == Xform::Dict {
        tmp.clear();
        xform::dict_decode(width, val, tmp)?;
        col.truncate(start);
        col.extend_from_slice(tmp);
    } else {
        if !val.len().is_multiple_of(width) {
            return Err(Error::Corrupt(
                "eligible column length is not a multiple of its entry width",
            ));
        }
        xform::inverse(x, width, &mut col[start..], tmp);
    }
    Ok(())
}

pub(crate) struct PeriodicBit {
    pub first: u32,
    pub step: u32,
    pub count: u32,
    pub code: u8,
}

impl PeriodicBit {
    pub fn parse(col: &[u8]) -> Result<Self> {
        let mut r = Reader::new(&col[1..]);
        let count = r.u32()?;
        let entry = r.u64()?;
        let first =
            u32::try_from(entry >> 5).map_err(|_| Error::Corrupt("invalid periodic bit start"))?;
        let step = r.u32()?;
        if r.pos != r.buf.len()
            || !(2..=IMPLICIT_TICK_LIMIT).contains(&count)
            || !matches!(entry & 31, 1 | 3)
            || step == 0
            || step > (u32::MAX - first) / (count - 1)
        {
            return Err(Error::Corrupt("invalid periodic bit column"));
        }
        Ok(Self {
            first,
            step,
            count,
            code: ((entry >> 1) & 1) as u8,
        })
    }
}

pub(crate) struct RegularWords<'a> {
    pub count: u32,
    pub first: u32,
    pub stride: u32,
    pub mode: u8,
    pub bytes: &'a [u8],
}

impl<'a> RegularWords<'a> {
    pub fn parse(col: &'a [u8], kind: SignalKind) -> Result<Self> {
        if !matches!(
            kind,
            SignalKind::Bits {
                width: 2..=64,
                states: 2
            }
        ) {
            return Err(Error::Corrupt("invalid regular word type"));
        }
        let mut r = Reader::new(&col[1..]);
        let count = r.u32()?;
        let first = r.u32()?;
        let stride = r.u32()?;
        let mode = r.u8()?;
        if !(2..=IMPLICIT_TICK_LIMIT).contains(&count)
            || stride == 0
            || stride > (u32::MAX - first) / (count - 1)
            || mode > 1
        {
            return Err(Error::Corrupt("invalid regular word column"));
        }
        let bytes = &r.buf[r.pos..];
        if mode == 0 && bytes.len() != count as usize * kind.packed_len().unwrap() {
            return Err(Error::Corrupt("invalid regular word length"));
        }
        Ok(Self {
            count,
            first,
            stride,
            mode,
            bytes,
        })
    }
}

pub(crate) fn distinct_tick_bound(col: &[u8], kind: SignalKind, ticks: u32) -> Result<u64> {
    // Ordinary columns have at least one header byte per sample.
    if col.first() != Some(&0) {
        return Ok(u64::from(ticks).min(col.len() as u64));
    }
    let count = match kind {
        SignalKind::Bits { width: 1, .. } => PeriodicBit::parse(col)?.count,
        _ => RegularWords::parse(col, kind)?.count,
    };
    Ok(u64::from(count.min(ticks)))
}

pub fn for_each_tidx(
    col: &[u8],
    kind: SignalKind,
    mut f: impl FnMut(u32) -> Result<()>,
) -> Result<()> {
    if col.is_empty() {
        return Ok(());
    }
    let (hdr, one_bit, shift) = if let SignalKind::Bits { width: 1, .. } = kind {
        if col[0] == 0 {
            let run = PeriodicBit::parse(col)?;
            for n in 0..run.count {
                f(run.first + n * run.step)?;
            }
            return Ok(());
        }
        (col, true, 0)
    } else {
        if col[0] == 0 {
            let words = RegularWords::parse(col, kind)?;
            for n in 0..words.count {
                f(words.first + n * words.stride)?;
            }
            return Ok(());
        }
        let mut r = Reader::new(col);
        let hlen = (r.u64()? >> 2) as usize;
        if r.pos + hlen > col.len() {
            return Err(Error::Corrupt("column header stream exceeds column"));
        }
        (
            &col[r.pos..r.pos + hlen],
            false,
            i32::from(matches!(kind, SignalKind::Bits { .. })),
        )
    };
    let (mut pos, mut tidx) = (0usize, 0u32);
    while pos < hdr.len() {
        let x = match hdr[pos] {
            b if b < 0x80 => {
                pos += 1;
                u64::from(b)
            }
            _ => {
                let mut r = Reader { buf: hdr, pos };
                let x = r.u64()?;
                pos = r.pos;
                x
            }
        };
        let dt = if one_bit {
            if x & 1 == 0 { x >> 1 } else { x >> 5 }
        } else {
            x >> shift
        };
        tidx = u32::try_from(dt)
            .ok()
            .and_then(|delta| tidx.checked_add(delta))
            .ok_or(Error::Corrupt("wave time index overflow"))?;
        f(tidx)?;
    }
    Ok(())
}

#[must_use]
pub fn frame_value(kind: SignalKind, frame: &[u8]) -> SignalValue<'_> {
    match kind {
        SignalKind::Bits { width, states } => SignalValue::Bits {
            width,
            states,
            data: frame,
        },
        SignalKind::Real => SignalValue::Real(f64::from_le_bytes(frame[..8].try_into().unwrap())),
        SignalKind::VarLen => SignalValue::VarLen(frame),
    }
}
