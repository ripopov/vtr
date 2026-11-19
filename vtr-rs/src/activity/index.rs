//! Source-bound exact activity ranges with bounded sidecar decoding.

use super::{
    Identity, container,
    format::{self, BLOCK_HEAD_LEN, BlockHead, Header, TAIL_HEAD_LEN},
};
use crate::{Error, Result, hierarchy::SignalId, trace::Reader, wire::Cursor};
use std::{future::Future, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexBlock {
    pub start: u64,
    pub end: u64,
    pub bytes: u64,
    pub delta: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub start: u64,
    pub end: u64,
    pub gap: u64,
}
#[derive(Clone, Debug)]
pub struct Index {
    header: Header,
    blocks: Vec<IndexBlock>,
    signals: Vec<Vec<Stretch>>,
    generators: Vec<(u32, Vec<(u64, u64)>)>,
}

/// Conservative estimates for decoded storage and peak loading workspace.
/// Excludes codec contexts and allocator overhead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryEstimate {
    pub resident: u64,
    pub peak: u64,
}

impl Index {
    /// Reads section counts without allocating signal tables or decompressing pages.
    pub fn estimate_memory(bytes: &[u8], identity: &Identity) -> Result<MemoryEstimate> {
        let entries = container::parse(bytes, |_| Ok(()))?;
        let first = entries
            .first()
            .filter(|entry| entry.kind == 1)
            .ok_or(Error::Corrupt("activity header missing"))?;
        let header = Header::decode(container::payload(bytes, first)?)?;
        if header.identity != *identity {
            return Err(Error::invalid(
                "activity index belongs to another recording",
            ));
        }
        let mut resident = u64::from(header.signals) * std::mem::size_of::<Vec<Stretch>>() as u64;
        let mut workspace = 0;
        for entry in &entries[1..] {
            let body = container::payload(bytes, entry)?;
            let (storage, blob) = match entry.kind {
                2 => {
                    let head = BlockHead::decode(body)?;
                    (
                        std::mem::size_of::<IndexBlock>() as u64
                            + u64::from(head.closed) * 2 * std::mem::size_of::<Stretch>() as u64,
                        &body[BLOCK_HEAD_LEN..],
                    )
                }
                3 => (
                    u64::from(format::tail_rows(body)?) * 2 * std::mem::size_of::<Stretch>() as u64,
                    &body[TAIL_HEAD_LEN..],
                ),
                4 => {
                    let mut cursor = Cursor::new(body);
                    cursor.u32()?;
                    let count = cursor.u32()?;
                    (
                        2 * std::mem::size_of::<(u32, Vec<(u64, u64)>)>() as u64
                            + u64::from(count) * 2 * 16,
                        cursor.take(cursor.remaining())?,
                    )
                }
                _ => return Err(Error::Corrupt("unknown activity section")),
            };
            // Decoded lists double their capacity; twice the row count bounds spare capacity.
            resident = resident
                .checked_add(storage)
                .ok_or(Error::Corrupt("activity memory overflow"))?;
            let raw = crate::codec::raw_len(blob)?;
            if raw >= crate::wire::MAX_BLOCK_BYTES {
                return Err(Error::Corrupt("activity page exceeds format limit"));
            }
            workspace = workspace.max(raw as u64);
        }
        let peak = resident
            .checked_add(bytes.len() as u64)
            .and_then(|n| n.checked_add(workspace))
            .and_then(|n| {
                n.checked_add(u64::from(header.signals) * std::mem::size_of::<Option<u64>>() as u64)
            })
            .and_then(|n| {
                n.checked_add((entries.capacity() * std::mem::size_of::<container::Entry>()) as u64)
            })
            .ok_or(Error::Corrupt("activity memory overflow"))?;
        Ok(MemoryEstimate { resident, peak })
    }

    pub fn open(path: impl AsRef<Path>, identity: &Identity) -> Result<Self> {
        Self::decode(&std::fs::read(path)?, identity)
    }
    pub fn decode(bytes: &[u8], identity: &Identity) -> Result<Self> {
        let mut future = std::pin::pin!(Self::decode_with(
            bytes,
            identity,
            |used| if used <= 256 << 20 {
                Ok(())
            } else {
                Err(Error::invalid(
                    "activity index exceeds the default memory limit",
                ))
            },
            || std::future::ready(Ok(()))
        ));
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match Future::poll(future.as_mut(), &mut context) {
            std::task::Poll::Ready(result) => result,
            std::task::Poll::Pending => unreachable!("synchronous sidecar decode does not yield"),
        }
    }
    pub fn decode_for(bytes: &[u8], reader: &Reader) -> Result<Self> {
        let index = Self::decode(bytes, &Identity::of(reader)?)?;
        index.verify_source(reader)?;
        Ok(index)
    }
    pub fn verify_source(&self, reader: &Reader) -> Result<()> {
        if self.identity() != Identity::of(reader)?
            || self.signal_count() != reader.signal_count()
            || self.blocks.len() != reader.block_count()
            || self.t_min()
                != reader
                    .waveform_time_range()
                    .map_or(0, |window| window.first)
        {
            return Err(Error::Corrupt("activity header does not match source"));
        }
        for (index, block) in self.blocks.iter().enumerate() {
            if (block.start, block.end) != reader.block_range(index)
                || block.bytes != reader.signal_block_bytes(index) + 24
            {
                return Err(Error::Corrupt("activity block does not match source"));
            }
        }
        for (generator, _) in &self.generators {
            reader.declarations().generators.get(*generator)?;
        }
        Ok(())
    }
    /// Validates all rows without materializing the activity index.
    pub async fn validate_with<F: Future<Output = Result<()>>>(
        bytes: &[u8],
        identity: &Identity,
        admit: impl FnMut(u64) -> Result<()>,
        checkpoint: impl FnMut() -> F,
    ) -> Result<()> {
        Self::decode_inner(bytes, identity, admit, checkpoint, false)
            .await
            .map(|_| ())
    }

    /// Admits memory before allocation and checkpoints while initializing tables and decoding rows.
    pub async fn decode_with<F: Future<Output = Result<()>>>(
        bytes: &[u8],
        identity: &Identity,
        admit: impl FnMut(u64) -> Result<()>,
        checkpoint: impl FnMut() -> F,
    ) -> Result<Self> {
        Self::decode_inner(bytes, identity, admit, checkpoint, true).await
    }

    async fn decode_inner<F: Future<Output = Result<()>>>(
        bytes: &[u8],
        identity: &Identity,
        mut admit: impl FnMut(u64) -> Result<()>,
        mut checkpoint: impl FnMut() -> F,
        retain: bool,
    ) -> Result<Self> {
        let mut used = bytes.len() as u64;
        admit(used)?;
        let entries = container::parse(bytes, |extra| admit(used.saturating_add(extra)))?;
        used = used
            .checked_add((entries.capacity() * std::mem::size_of::<container::Entry>()) as u64)
            .ok_or(Error::Corrupt("activity memory overflow"))?;
        admit(used)?;
        let generator_start = entries
            .iter()
            .position(|entry| entry.kind == 4)
            .unwrap_or(entries.len());
        let (wave_entries, generator_entries) = entries.split_at(generator_start);
        let [first, rest @ .., tail] = wave_entries else {
            return Err(Error::Corrupt("activity sections missing"));
        };
        if first.kind != 1
            || first.aux0 != 0
            || first.aux1 != 0
            || tail.kind != 3
            || tail.aux0 != 0
            || tail.aux1 != 0
            || rest.iter().any(|entry| entry.kind != 2)
        {
            return Err(Error::Corrupt("activity sections out of order"));
        }
        let header = Header::decode(container::payload(bytes, first)?)?;
        if header.identity != *identity {
            return Err(Error::invalid(
                "activity index belongs to another recording",
            ));
        }
        let count = header.signals as usize;
        used = used
            .checked_add((count as u64).saturating_mul(
                ((if retain {
                    std::mem::size_of::<Vec<Stretch>>()
                } else {
                    0
                }) + std::mem::size_of::<Option<u64>>()) as u64,
            ))
            .and_then(|value| {
                value.checked_add((rest.len() * std::mem::size_of::<IndexBlock>()) as u64)
            })
            .ok_or(Error::Corrupt("activity memory overflow"))?;
        admit(used)?;
        let mut index = Self {
            header,
            blocks: Vec::with_capacity(rest.len()),
            signals: Vec::with_capacity(if retain { count } else { 0 }),
            generators: Vec::new(),
        };
        let mut starts = Vec::with_capacity(count);
        for _ in 0..count {
            checkpoint().await?;
            if retain {
                index.signals.push(Vec::new());
            }
            starts.push(None);
        }
        let mut decompressor = crate::codec::Decompressor::new();
        let mut raw = Vec::new();
        for entry in rest.iter().chain(std::iter::once(tail)) {
            checkpoint().await?;
            let body = container::payload(bytes, entry)?;
            let (rows, closed, columns) = if entry.kind == 2 {
                let head = BlockHead::decode(body)?;
                if head.bytes < 24
                    || (head.start, head.end) != (entry.aux0, entry.aux1)
                    || index
                        .blocks
                        .last()
                        .is_some_and(|last| head.start < last.end)
                    || (index.blocks.is_empty() && head.start != index.header.t_min)
                {
                    return Err(Error::Corrupt("invalid activity block bounds"));
                }
                index.blocks.push(IndexBlock {
                    start: head.start,
                    end: head.end,
                    bytes: head.bytes,
                    delta: 1,
                });
                let blob = &body[BLOCK_HEAD_LEN..];
                admit_blob(blob, &mut raw, used, &mut admit)?;
                (
                    head.rows,
                    head.closed,
                    format::unpack::<6>(blob, &mut decompressor, &mut raw)?,
                )
            } else {
                let rows = format::tail_rows(body)?;
                let blob = &body[TAIL_HEAD_LEN..];
                admit_blob(blob, &mut raw, used, &mut admit)?;
                let columns = format::unpack::<3>(blob, &mut decompressor, &mut raw)?;
                (
                    rows,
                    0,
                    [columns[0], columns[1], columns[2], (0, 0), (0, 0), (0, 0)],
                )
            };
            if rows as usize > count || (index.blocks.is_empty() && index.header.t_min != 0) {
                return Err(Error::Corrupt("invalid activity row count"));
            }
            let mut cols = columns.map(|(begin, end)| Cursor::new(&raw[begin..end]));
            let mut signal = 0usize;
            let mut observed_closed = 0u64;
            for row in 0..rows {
                checkpoint().await?;
                let delta = usize::try_from(cols[0].var()?)
                    .map_err(|_| Error::Corrupt("activity signal delta overflow"))?;
                signal = signal
                    .checked_add(delta)
                    .filter(|&value| value < count)
                    .ok_or(Error::Corrupt("unknown activity signal"))?;
                if row != 0 && delta == 0 {
                    return Err(Error::Corrupt("duplicate activity row"));
                }
                let head = if entry.kind == 2 { cols[1].var()? } else { 2 };
                if entry.kind == 2 {
                    if head == 0 {
                        return Err(Error::Corrupt("empty activity row"));
                    }
                    if head & 1 != 0 {
                        if starts[signal].is_some() {
                            return Err(Error::Corrupt("activity signal opened twice"));
                        }
                        let block = index.blocks.last().unwrap();
                        let first = block
                            .start
                            .checked_add(cols[2].var()?)
                            .filter(|&time| time > index.header.t_min && time <= block.end)
                            .ok_or(Error::Corrupt("activity first change outside source block"))?;
                        starts[signal] = Some(first);
                    }
                    observed_closed = observed_closed
                        .checked_add(head >> 1)
                        .filter(|&value| value <= u64::from(closed))
                        .ok_or(Error::Corrupt("activity closed count mismatch"))?;
                }
                let stretches = usize::try_from(head >> 1)
                    .map_err(|_| Error::Corrupt("activity stretch count overflow"))?;
                if entry.kind == 2 && cols[3..].iter().any(|col| stretches > col.remaining()) {
                    return Err(Error::Corrupt("activity stretch count exceeds page"));
                }
                if retain && stretches != 0 {
                    let list = &mut index.signals[signal];
                    let needed = list
                        .len()
                        .checked_add(stretches)
                        .ok_or(Error::Corrupt("activity stretch count overflow"))?;
                    if needed > list.capacity() {
                        // The tail is the last allocation for this signal.
                        let capacity = if entry.kind == 3 {
                            needed
                        } else {
                            let old = list.capacity();
                            needed.max(
                                old.saturating_add(old / 2)
                                    .min(needed.checked_next_power_of_two().unwrap_or(needed)),
                            )
                        };
                        used = used
                            .checked_add(
                                ((capacity - list.capacity()) as u64)
                                    .saturating_mul(std::mem::size_of::<Stretch>() as u64),
                            )
                            .ok_or(Error::Corrupt("activity memory overflow"))?;
                        admit(used.saturating_add(raw.capacity() as u64))?;
                        list.try_reserve_exact(capacity - list.len())
                            .map_err(|_| Error::Corrupt("activity allocation failed"))?;
                    }
                }
                for _ in 0..head >> 1 {
                    checkpoint().await?;
                    let begin =
                        starts[signal].ok_or(Error::Corrupt("activity stretch has no start"))?;
                    let (length, silence, gap) = if entry.kind == 2 {
                        (cols[3].var()?, Some(cols[4].var()?), cols[5].var()?)
                    } else {
                        (cols[1].var()?, None, cols[2].var()?)
                    };
                    let end = begin
                        .checked_add(length)
                        .ok_or(Error::Corrupt("activity time overflow"))?;
                    let maximum = index
                        .blocks
                        .last()
                        .ok_or(Error::Corrupt("activity rows without source blocks"))?
                        .end;
                    if end > maximum || gap > 1 || (length == 0) != (gap == 0) {
                        return Err(Error::Corrupt("invalid exact activity stretch"));
                    }
                    if retain {
                        let list = &mut index.signals[signal];
                        list.push(Stretch {
                            start: begin,
                            end,
                            gap,
                        });
                    }
                    starts[signal] = match silence {
                        Some(gap) => Some(
                            end.checked_add(gap)
                                .filter(|&next| gap > 1 && next <= maximum)
                                .ok_or(Error::Corrupt("invalid activity silence"))?,
                        ),
                        None => None,
                    };
                }
            }
            if observed_closed != u64::from(closed) {
                return Err(Error::Corrupt("activity closed count mismatch"));
            }
            for col in cols {
                col.done()?;
            }
        }
        if starts.iter().any(Option::is_some) {
            return Err(Error::Corrupt("activity tail leaves stretches open"));
        }
        for entry in generator_entries {
            checkpoint().await?;
            if entry.kind != 4 || entry.aux0 != 0 || entry.aux1 != 0 {
                return Err(Error::Corrupt("invalid generator activity section"));
            }
            let mut body = Cursor::new(container::payload(bytes, entry)?);
            let generator = body.u32()?;
            let count = body.u32()? as usize;
            if count == 0
                || count > 4096
                || index
                    .generators
                    .last()
                    .is_some_and(|(id, _)| *id > generator)
            {
                return Err(Error::Corrupt("invalid generator activity rows"));
            }
            let blob = body.take(body.remaining())?;
            admit_blob(blob, &mut raw, used, &mut admit)?;
            let columns = format::unpack::<2>(blob, &mut decompressor, &mut raw)?;
            let mut cols = columns.map(|(a, b)| Cursor::new(&raw[a..b]));
            if index
                .generators
                .last()
                .is_none_or(|(id, _)| *id != generator)
            {
                if index.generators.len() == index.generators.capacity() {
                    let old = index.generators.capacity();
                    let capacity = old.saturating_mul(2).max(1);
                    used = used.saturating_add(
                        ((capacity - old) * std::mem::size_of::<(u32, Vec<(u64, u64)>)>()) as u64,
                    );
                    admit(used.saturating_add(raw.capacity() as u64))?;
                    index
                        .generators
                        .try_reserve_exact(capacity - index.generators.len())
                        .map_err(|_| Error::Corrupt("activity allocation failed"))?;
                }
                index.generators.push((generator, Vec::new()));
            }
            let list = &mut index.generators.last_mut().unwrap().1;
            let old = list.capacity();
            let needed = list
                .len()
                .checked_add(if retain {
                    count
                } else {
                    usize::from(list.is_empty())
                })
                .ok_or(Error::Corrupt("activity count overflow"))?;
            let capacity = if needed > old {
                needed.max(old.saturating_mul(2))
            } else {
                old
            };
            used = used.saturating_add((capacity.saturating_sub(old) as u64).saturating_mul(16));
            admit(used.saturating_add(raw.capacity() as u64))?;
            list.try_reserve_exact(capacity - list.len())
                .map_err(|_| Error::Corrupt("activity allocation failed"))?;
            let mut previous = 0u64;
            for _ in 0..count {
                checkpoint().await?;
                let begin = previous
                    .checked_add(cols[0].var()?)
                    .ok_or(Error::Corrupt("activity time overflow"))?;
                let end = begin
                    .checked_add(cols[1].var()?)
                    .ok_or(Error::Corrupt("activity time overflow"))?;
                if list
                    .last()
                    .is_some_and(|&(_, last)| begin <= last.saturating_add(1))
                {
                    return Err(Error::Corrupt("unmerged generator activity"));
                }
                if !retain {
                    list.clear();
                }
                list.push((begin, end));
                previous = end;
            }
            for col in cols {
                col.done()?;
            }
        }
        Ok(index)
    }
    #[must_use]
    pub fn identity(&self) -> Identity {
        self.header.identity
    }
    #[must_use]
    pub fn t_min(&self) -> u64 {
        self.header.t_min
    }
    #[must_use]
    pub fn signal_count(&self) -> u32 {
        self.header.signals
    }
    #[must_use]
    pub fn blocks(&self) -> &[IndexBlock] {
        &self.blocks
    }
    #[must_use]
    pub fn stretch_count(&self) -> u64 {
        self.signals.iter().map(|list| list.len() as u64).sum()
    }
    #[must_use]
    pub fn generator_count(&self) -> usize {
        self.generators.len()
    }

    #[must_use]
    pub fn classify_generators(&self, first: u64, last: u64) -> Vec<u32> {
        if first > last {
            return Vec::new();
        }
        self.generators
            .iter()
            .filter_map(|(id, list)| {
                let next = list.partition_point(|&(_, end)| end < first);
                list.get(next)
                    .is_some_and(|&(begin, _)| begin <= last)
                    .then_some(*id)
            })
            .collect()
    }

    #[must_use]
    pub fn memory_bytes(&self) -> u64 {
        (self.generators.capacity() * std::mem::size_of::<(u32, Vec<(u64, u64)>)>()
            + self
                .generators
                .iter()
                .map(|(_, list)| list.capacity() * 16)
                .sum::<usize>()
            + self.signals.capacity() * std::mem::size_of::<Vec<Stretch>>()
            + self.blocks.capacity() * std::mem::size_of::<IndexBlock>()
            + self
                .signals
                .iter()
                .map(|list| list.capacity() * std::mem::size_of::<Stretch>())
                .sum::<usize>()) as u64
    }
    #[must_use]
    pub fn classify(&self, first: u64, last: u64) -> Vec<SignalId> {
        let mut classification = Vec::new();
        self.classify_range(0..self.signal_count(), first, last, &mut classification);
        classification
    }
    pub fn classify_range(
        &self,
        signals: std::ops::Range<u32>,
        first: u64,
        last: u64,
        output: &mut Vec<SignalId>,
    ) {
        if first > last {
            return;
        }
        for signal in signals.start..signals.end.min(self.signal_count()) {
            let list = &self.signals[signal as usize];
            let next = list.partition_point(|stretch| stretch.end < first);
            if list.get(next).is_some_and(|stretch| stretch.start <= last) {
                output.push(SignalId(signal));
            }
        }
    }
    pub fn stretches(&self, signal: SignalId) -> impl ExactSizeIterator<Item = Stretch> + '_ {
        self.signals
            .get(signal.0 as usize)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .copied()
    }
}

fn admit_blob(
    blob: &[u8],
    raw: &mut Vec<u8>,
    used: u64,
    admit: &mut impl FnMut(u64) -> Result<()>,
) -> Result<()> {
    let length = crate::codec::raw_len(blob)?;
    if length >= crate::wire::MAX_BLOCK_BYTES {
        return Err(Error::Corrupt("activity page exceeds format limit"));
    }
    admit(used.saturating_add(raw.capacity().max(length) as u64))?;
    raw.clear();
    raw.try_reserve_exact(length)
        .map_err(|_| Error::Corrupt("activity workspace allocation failed"))?;
    Ok(())
}
