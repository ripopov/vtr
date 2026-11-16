//! Shared-block expansion of caller-retained owners.

use std::{collections::BTreeMap, sync::Arc};

use super::{Expansion, Reader, Record};
use crate::{Completion, Error, RecordKind, RecordQuery, Result};

impl Reader {
    /// Expands retained ordinary owners in input order, including repeated owners.
    /// Each referenced block is scanned once. Results and workspace scale with the
    /// caller's batch; the reader retains only its configured page cache.
    pub fn expand_many(&self, owners: &[Record]) -> Result<Vec<Expansion>> {
        let mut requests = BTreeMap::<u64, BTreeMap<u64, Vec<usize>>>::new();
        let mut results = Vec::with_capacity(owners.len());
        for (index, owner) in owners.iter().enumerate() {
            if owner.data.types.origin != self.identity() {
                return Err(Error::invalid(
                    "expansion owner belongs to another recording",
                ));
            }
            if owner.kind() != RecordKind::Transaction {
                return Err(Error::invalid("expansion requires an ordinary owner"));
            }
            for &block in owner.child_blocks() {
                requests
                    .entry(block)
                    .or_default()
                    .entry(owner.id())
                    .or_default()
                    .push(index);
            }
            results.push(Expansion {
                owner: owner.clone(),
                located: Vec::new(),
                missing_blocks: Vec::new(),
                complete: self.completion() == Completion::Complete,
            });
        }
        for (block, parents) in requests {
            let Some(&section_index) = self.blocks.get(&block) else {
                for index in parents.values().flatten() {
                    results[*index].missing_blocks.push(block);
                    results[*index].complete = false;
                }
                continue;
            };
            let section = &self.sections()[section_index];
            if section.kind != 9 {
                return Err(Error::Corrupt("child locator references wrong block kind"));
            }
            let view = self.record_block(section)?;
            let ids: Vec<_> = parents.keys().copied().collect();
            view.query_parents(
                RecordQuery {
                    include_logs: false,
                    ..Default::default()
                },
                Some(&ids),
                |page| {
                    let key = (block, page);
                    if let Some(raw) = self.located_pages.lock().unwrap().get(key) {
                        return Ok(raw);
                    }
                    let raw = Arc::new(view.read_page(page)?);
                    self.located_pages
                        .lock()
                        .unwrap()
                        .insert(key, raw.clone(), raw.capacity());
                    Ok(raw)
                },
                |raw| {
                    let indexes = &parents[&raw.parent];
                    let record = self.retain_located(raw);
                    for &index in indexes {
                        results[index].located.push(record.clone());
                    }
                    true
                },
            )?;
        }
        for result in &mut results {
            result.located.sort_unstable_by_key(Record::id);
        }
        Ok(results)
    }
}
