//! Streaming resolution of caller-selected IDs across owner, located, and embedded records.

use std::collections::BTreeMap;

use super::{Embedded, Reader, Record};
use crate::{RecordId, Result, records::id_range};

/// One independent unit of a generator scan, in recording order.
pub struct TransactionBlock<'a> {
    reader: &'a Reader,
    section: &'a super::Section,
    generator: crate::GeneratorId,
}

impl TransactionBlock<'_> {
    /// Visits complete owners with embedded activity and child locators.
    /// Returning false stops this block only. The reader's caches are unchanged.
    pub fn visit(&self, visit: impl FnMut(Record) -> bool) -> Result<()> {
        self.scan::<true>(visit)
    }

    /// Visits owners without decoding embedded activity or retaining child locators.
    /// Returning false stops this block only.
    pub fn summaries(&self, mut visit: impl FnMut(RecordSummary) -> bool) -> Result<()> {
        self.scan::<false>(|record| visit(RecordSummary(record)))
    }

    fn scan<const DETAIL: bool>(&self, mut visit: impl FnMut(Record) -> bool) -> Result<()> {
        let kind = self
            .reader
            .declarations
            .generators
            .get(self.generator)?
            .kind;
        self.reader
            .transaction_block(self.section)?
            .scan_generator::<DETAIL>(self.generator, |raw| visit(self.reader.retain(raw, kind)))
    }
}

impl Reader {
    /// Blocks containing transactions or clocks from this generator. Blocks can
    /// be visited concurrently. As with summaries, use validate for a full check.
    pub fn transaction_blocks(
        &self,
        generator: crate::GeneratorId,
    ) -> impl Iterator<Item = TransactionBlock<'_>> {
        let query = crate::TransactionQuery {
            generator: Some(generator),
            ..Default::default()
        };
        self.sections()
            .iter()
            .filter(move |s| {
                s.kind == 5 && self.transaction_directories[&s.block_number].matches(query)
            })
            .map(move |section| TransactionBlock {
                reader: self,
                section,
                generator,
            })
    }

    /// Resolves IDs by page, visiting each found input occurrence with its input index.
    /// Visits scan owners, located records, then embedded records in block/page order
    /// within each pass. Missing and zero IDs are not visited.
    /// Returning false stops the entire batch. Records remain valid after this call.
    pub fn lookup_many(
        &self,
        ids: &[RecordId],
        mut visit: impl FnMut(usize, Record) -> bool,
    ) -> Result<()> {
        self.lookup_selected::<true>(ids, &mut visit)
    }

    /// Resolves record payloads and attributes without materializing activity or child locators.
    /// Reads and validates owner, attribute, and argument columns; embedded activity
    /// columns are outside this projection. `validate` checks the entire recording.
    /// The input-index and cancellation rules are the same as `lookup_many`.
    pub fn summaries(
        &self,
        ids: &[RecordId],
        mut visit: impl FnMut(usize, RecordSummary) -> bool,
    ) -> Result<()> {
        self.lookup_selected::<false>(ids, |index, record| visit(index, RecordSummary(record)))
    }

    fn lookup_selected<const DETAIL: bool>(
        &self,
        ids: &[RecordId],
        mut visit: impl FnMut(usize, Record) -> bool,
    ) -> Result<()> {
        let mut requests = BTreeMap::<RecordId, Vec<usize>>::new();
        for (index, &id) in ids.iter().enumerate().filter(|(_, id)| **id != 0) {
            requests.entry(id).or_default().push(index);
        }
        let mut running = true;
        for embedded in [false, true] {
            let selected: Vec<_> = requests.keys().copied().collect();
            if selected.is_empty() {
                break;
            }
            for section in self.sections().iter().filter(|section| section.kind == 5) {
                let view = self.transaction_block(section)?;
                let bounds = view.bounds();
                let (first, last) = if embedded {
                    (bounds.min_embedded, bounds.max_embedded)
                } else {
                    (bounds.min_id, bounds.max_id)
                };
                let selected = id_range(&selected, first, last);
                if selected.is_empty() {
                    continue;
                }
                let mut accept = |raw: crate::transactions::Transaction| {
                    let generator = &self.declarations.nodes[raw.generator as usize];
                    let crate::NodeData::Generator { kind, .. } = generator.data else {
                        unreachable!("validated generator");
                    };
                    let kind = if self.declarations.strings[kind as usize] == "CLOCK" {
                        crate::RecordKind::Clock
                    } else {
                        crate::RecordKind::Transaction
                    };
                    let owner = self.retain(raw, kind);
                    if !embedded {
                        running = visit_requested(&mut requests, owner, &mut visit);
                        return running;
                    }
                    for (id, embedded) in owner
                        .events()
                        .iter()
                        .enumerate()
                        .map(|(index, event)| (event.id, Embedded::Event(index)))
                        .chain(
                            owner
                                .stages()
                                .iter()
                                .enumerate()
                                .map(|(index, stage)| (stage.id, Embedded::Stage(index))),
                        )
                    {
                        if requests.contains_key(&id) {
                            let record = Record {
                                embedded: Some(embedded),
                                ..owner.clone()
                            };
                            running = visit_requested(&mut requests, record, &mut visit);
                            if !running {
                                return false;
                            }
                        }
                    }
                    true
                };
                if embedded {
                    view.lookup_ids::<true>(selected, true, &mut accept)?;
                } else {
                    view.lookup_ids::<DETAIL>(selected, false, &mut accept)?;
                }
                if !running || requests.is_empty() {
                    return Ok(());
                }
            }
            if !embedded {
                let selected: Vec<_> = requests.keys().copied().collect();
                for section in self.sections().iter().filter(|section| section.kind == 9) {
                    let view = self.record_block(section)?;
                    let selected = id_range(&selected, view.min_id(), view.max_id());
                    if selected.is_empty() {
                        continue;
                    }
                    view.query_ids(selected, |raw| {
                        running =
                            visit_requested(&mut requests, self.retain_located(raw), &mut visit);
                        running
                    })?;
                    if !running || requests.is_empty() {
                        return Ok(());
                    }
                }
            }
        }
        Ok(())
    }
}

fn visit_requested(
    requests: &mut BTreeMap<RecordId, Vec<usize>>,
    record: Record,
    visit: &mut impl FnMut(usize, Record) -> bool,
) -> bool {
    if let Some(indexes) = requests.remove(&record.id()) {
        for index in indexes {
            if !visit(index, record.clone()) {
                return false;
            }
        }
    }
    true
}

/// Retained record metadata and payload, excluding events, stages, and child locators.
#[derive(Clone, Debug)]
pub struct RecordSummary(Record);

impl From<Record> for RecordSummary {
    fn from(record: Record) -> Self {
        Self(record)
    }
}

impl RecordSummary {
    #[must_use]
    pub fn begin(&self) -> u64 {
        self.0.begin()
    }
    #[must_use]
    pub fn end(&self) -> u64 {
        self.0.end()
    }
    #[must_use]
    pub fn status(&self) -> crate::Status {
        self.0.status()
    }
    #[must_use]
    pub fn span_kind(&self) -> crate::SpanKind {
        self.0.span_kind()
    }

    #[must_use]
    pub fn id(&self) -> RecordId {
        self.0.id()
    }
    #[must_use]
    pub fn kind(&self) -> crate::RecordKind {
        self.0.kind()
    }
    #[must_use]
    pub fn parent(&self) -> Option<RecordId> {
        self.0.parent()
    }
    #[must_use]
    pub fn generator(&self) -> Option<crate::GeneratorId> {
        self.0.generator()
    }
    #[must_use]
    pub fn attributes(&self) -> &[crate::Attribute] {
        self.0.attributes()
    }
    #[must_use]
    pub fn payload(&self) -> super::PayloadView {
        self.0.payload()
    }
}
