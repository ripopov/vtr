//! Exact interval unions for generator activity.

use super::{BuildOptions, Source};
use crate::{Error, Result};
use std::collections::{BTreeMap, HashMap};
use std::ops::Bound::{Excluded, Unbounded};

pub(super) type Ranges = BTreeMap<(u32, u64), u64>;

fn insert(ranges: &mut Ranges, generator: u32, mut begin: u64, mut end: u64) {
    if let Some((&(id, first), &last)) = ranges.range(..=(generator, begin)).next_back()
        && id == generator
        && last >= begin.saturating_sub(1)
    {
        if end <= last {
            return;
        }
        begin = first;
    }
    while let Some((&(id, first), &last)) = ranges
        .range((Excluded((generator, begin)), Unbounded))
        .next()
        && id == generator
        && first <= end.saturating_add(1)
    {
        end = end.max(last);
        ranges.remove(&(id, first));
    }
    ranges.insert((generator, begin), end);
}

pub(super) fn collect(source: &impl Source, opts: &BuildOptions, base: u64) -> Result<Ranges> {
    let mut ranges = Ranges::new();
    let mut pending = HashMap::<u32, (u64, u64)>::new();
    let workspace = std::cell::Cell::new(0u64);
    let entries = std::cell::Cell::new(0usize);
    let check = |count: usize, raw: u64| -> Result<()> {
        if let Some(control) = &opts.control {
            control.check()?;
        }
        // Includes interval storage and the encoding workspace retained at publication.
        if base
            .saturating_add((count as u64).saturating_mul(128))
            .saturating_add(raw)
            > opts.memory
        {
            return Err(Error::invalid(
                "generator activity exceeds the memory limit",
            ));
        }
        Ok(())
    };
    source.generator_activity(
        &mut |raw| {
            workspace.set((raw as u64).saturating_mul(2));
            check(entries.get(), workspace.get())
        },
        &mut |generator, begin, end| {
            if begin > end {
                return Err(Error::Corrupt("reversed generator activity"));
            }
            if let Some((first, last)) = pending.get_mut(&generator) {
                if begin <= last.saturating_add(1) && end >= first.saturating_sub(1) {
                    *first = (*first).min(begin);
                    *last = (*last).max(end);
                    return check(entries.get(), workspace.get());
                }
                check(entries.get() + 1, workspace.get())?;
                insert(&mut ranges, generator, *first, *last);
                (*first, *last) = (begin, end);
            } else {
                check(entries.get() + 1, workspace.get())?;
                pending.insert(generator, (begin, end));
            }
            entries.set(ranges.len() + pending.len());
            Ok(())
        },
    )?;
    for (generator, (first, last)) in pending {
        insert(&mut ranges, generator, first, last);
    }
    Ok(ranges)
}
