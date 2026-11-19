//! Source waveform block scans for exact activity sidecars.

use super::{Block, BlockScan, BuildOptions, Identity, Source, Summary};
use crate::block::{self, GroupView};
use crate::codec::{self, Decompressor};
use crate::error::{Error, Result};
use crate::hierarchy::SignalKind;
use crate::trace::Reader;
use std::io::Write;

pub fn build(reader: &Reader, out: impl Write, opts: &BuildOptions) -> Result<Summary> {
    super::build_from(&VtrSource::new(reader, opts)?, out, opts)
}

struct VtrSource<'a> {
    reader: &'a Reader,
    identity: Identity,
    blocks: Vec<Block>,
    worker_share: u64,
}

impl<'a> VtrSource<'a> {
    fn new(reader: &'a Reader, opts: &BuildOptions) -> Result<Self> {
        let identity = Identity::of(reader)?;
        let blocks = (0..reader.block_count())
            .map(|i| {
                let (start, end) = reader.block_range(i);
                Block {
                    start,
                    end,
                    bytes: reader.signal_block_bytes(i) + 24,
                }
            })
            .collect();
        let threads = opts.worker_threads().min(reader.block_count()).max(1);
        Ok(VtrSource {
            reader,
            identity,
            blocks,
            worker_share: if threads == 1 {
                u64::MAX
            } else {
                opts.memory / threads as u64
            },
        })
    }
}

impl Source for VtrSource<'_> {
    type Worker = Decompressor;

    fn identity(&self) -> Identity {
        self.identity
    }

    fn signal_count(&self) -> u32 {
        self.reader.signal_count()
    }

    fn t_min(&self) -> u64 {
        self.blocks.first().map_or(0, |b| b.start)
    }

    fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    fn cost(&self, i: usize) -> Result<u64> {
        scan_cost(self.reader, i, self.worker_share)
    }

    fn generator_activity(
        &self,
        admit: &mut dyn FnMut(usize) -> Result<()>,
        visit: &mut dyn FnMut(u32, u64, u64) -> Result<()>,
    ) -> Result<()> {
        self.reader.activity_records(admit, visit)
    }

    fn worker(&self) -> Decompressor {
        Decompressor::new()
    }

    fn scan(&self, d: &mut Decompressor, i: usize, scan: &mut BlockScan) -> Result<()> {
        scan_block(self.reader, i, scan, d)
    }
}

fn metadata_bytes(signals: u32) -> u64 {
    let per_signal = std::mem::size_of::<block::Run<'_>>()
        + 3 * std::mem::size_of::<(u32, u32)>()
        + std::mem::size_of::<(u32, usize)>()
        + std::mem::size_of::<usize>();
    u64::from(signals).saturating_mul(per_signal as u64)
}

fn scan_cost(reader: &Reader, i: usize, worker_share: u64) -> Result<u64> {
    let (p, h, kinds) = reader.signal_block(i)?;
    let (mut rows, mut run, mut points) = (0u64, 0u64, 0u64);
    let times = u64::from(h.n_times);
    let mut scratch = Vec::new();
    let mut decoder = Decompressor::new();
    for (g, clen, off) in block::dirty_groups(p, &h) {
        let view = GroupView::parse(
            block::group_container(p, &h, clen, off)?,
            reader.group_first(g),
            kinds,
        )?;
        rows += view.n_sigs as u64;
        for (ri, r) in view.runs.iter().enumerate() {
            let length = codec::raw_len(r.blob)? as u64;
            let columns = u64::from(r.count);
            let workspace = length.saturating_mul(2).saturating_add(columns * 16);
            run = run.max(workspace);
            // Each length takes at least one byte, even for an empty column.
            let body = length.saturating_sub(columns);
            let mut bound = columns.min(body).saturating_mul(times);
            if BlockScan::estimate(rows, points.saturating_add(bound)) > worker_share
                && workspace.saturating_add(metadata_bytes(h.n_signals)) <= worker_share
            {
                // Inspect the lengths only when the cheap bound would restrict parallelism.
                let offsets = view.decode_run(ri, &mut decoder, &mut scratch)?;
                bound = 0;
                let first = (view.first_sig + r.first_local) as usize;
                for ((start, end), &kind) in offsets.into_iter().zip(&kinds[first..]) {
                    let column = &scratch[start as usize..end as usize];
                    bound += block::distinct_tick_bound(column, kind, h.n_times)?;
                }
            }
            points = points.saturating_add(bound);
        }
    }
    let times = u64::from(h.n_times) * 8 + time_scratch(p, &h)?;
    Ok(BlockScan::estimate(rows, points)
        .saturating_add(times)
        .saturating_add(run)
        .saturating_add(metadata_bytes(h.n_signals)))
}

fn time_scratch(payload: &[u8], header: &block::BlockHeader) -> Result<u64> {
    if header.tt_len == 0 {
        return Ok(0);
    }
    Ok(codec::raw_len(&payload[block::HEADER_LEN..header.index_off()])? as u64)
}

fn scan_block(reader: &Reader, i: usize, scan: &mut BlockScan, d: &mut Decompressor) -> Result<()> {
    let (p, h, kinds) = reader.signal_block(i)?;
    let metadata = metadata_bytes(h.n_signals);
    let table = u64::from(h.n_times) * 8;
    scan.workspace(
        metadata
            .saturating_add(table)
            .saturating_add(time_scratch(p, &h)?),
    )?;
    let times = block::decode_time_table(p, &h, d)?;
    let workspace = metadata.saturating_add((times.capacity() as u64) * 8);
    scan.workspace(workspace)?;
    let mut run = Vec::new();
    let mut aliases = Vec::with_capacity(h.n_signals as usize);
    for (g, clen, off) in block::dirty_groups(p, &h) {
        let view = GroupView::parse(
            block::group_container(p, &h, clen, off)?,
            reader.group_first(g),
            kinds,
        )?;
        aliases.extend_from_slice(&view.aliases);
        for ri in 0..view.runs.len() {
            let length = codec::raw_len(view.runs[ri].blob)?;
            scan.workspace(workspace.saturating_add(run.capacity().max(length) as u64))?;
            let needed = length.saturating_sub(run.len());
            run.try_reserve_exact(needed).map_err(|error| {
                Error::invalid(format!("cannot allocate activity run: {error}"))
            })?;
            let cols = view.decode_run(ri, d, &mut run)?;
            let first = view.first_sig + view.runs[ri].first_local;
            for (k, &(a, b)) in cols.iter().enumerate() {
                let sig = first + k as u32;
                feed(
                    scan,
                    sig,
                    &run[a as usize..b as usize],
                    kinds[sig as usize],
                    &times,
                )?;
            }
        }
    }
    aliases.sort_unstable();
    for &(alias, target) in &aliases {
        if alias == target
            || aliases
                .binary_search_by_key(&target, |&(signal, _)| signal)
                .is_ok()
        {
            return Err(Error::Corrupt("activity alias target is an alias"));
        }
        if kinds.get(alias as usize) != kinds.get(target as usize) {
            return Err(Error::Corrupt("activity alias kind mismatch"));
        }
        let group = target / h.group_size.max(1);
        if block::find_group(p, &h, group).is_none() {
            return Err(Error::Corrupt("alias target group missing"));
        }
    }
    drop(run);
    drop(times);
    scan.workspace(metadata)?;
    scan.aliases(&aliases)?;
    scan.workspace(0)?;
    Ok(())
}

fn feed(scan: &mut BlockScan, sig: u32, col: &[u8], kind: SignalKind, times: &[u64]) -> Result<()> {
    block::for_each_tidx(col, kind, |ti| match times.get(ti as usize) {
        Some(&t) => scan.push(sig, t),
        None => Err(Error::Corrupt(
            "column entry outside its block's time table",
        )),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Direction, Recorder, SourceOptions, VarType, Writer, WriterOptions};

    #[test]
    fn eight_sparse_blocks_can_share_the_parallel_index_budget() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("sparse.vtr");
        let mut options = WriterOptions::default();
        options.metadata.group_size = 256;
        options.encoding.waveform_records = 8192;
        options.encoding.waveform_deduplicate = false;
        let mut writer = Writer::create_with(&path, options).unwrap();
        let signals: Vec<_> = (0..256)
            .map(|i| {
                writer
                    .signal(
                        SourceOptions::new(format!("s{i}"), None),
                        SignalKind::Bits {
                            width: if i == 0 { 1 } else { 16 },
                            states: 2,
                        },
                        VarType::Wire,
                        Direction::Output,
                    )
                    .unwrap()
            })
            .collect();
        for tick in 0..8 * 8192 {
            writer.advance_time(3 * tick).unwrap();
            if tick / 8192 % 2 == 0 {
                writer.emit_u64(signals[0], tick % 2).unwrap();
            } else {
                writer.emit_u64(signals[1], (tick * tick) & 0xffff).unwrap();
            }
        }
        writer.close().unwrap();
        let reader = Reader::open(path).unwrap();
        let opts = BuildOptions {
            threads: 8,
            memory: 16 << 20,
            control: None,
        };
        let source = VtrSource::new(&reader, &opts).unwrap();
        assert_eq!(source.blocks().len(), 8);
        let reservation: u64 = (0..8).map(|i| source.cost(i).unwrap()).sum();
        assert!(reservation < opts.memory);
        let mut parallel = Vec::new();
        let summary = build(&reader, &mut parallel, &opts).unwrap();
        assert_eq!(summary.changes, 8 * 8192 - 1);
        let mut serial = Vec::new();
        build(&reader, &mut serial, &BuildOptions { threads: 1, ..opts }).unwrap();
        assert_eq!(parallel, serial);
    }
}
