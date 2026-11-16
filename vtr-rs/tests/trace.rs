use vtr::{
    attributes::Value,
    records::{RecordKind, RecordQuery},
    schema::{Field, Payload, PayloadReader, Primitive, TypeId, Types},
    trace::{ReadOptions, Reader},
    transactions::TransactionQuery,
};

#[test]
fn interleaved_tracks_and_batched_children_survive_repeated_queries_and_reader_close() {
    use vtr::{ExecutionMode, Recorder, SourceOptions, Status, Writer, WriterOptions};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("interleaved.vtr");
    let mut options = WriterOptions {
        mode: ExecutionMode::Inline,
        ..Default::default()
    };
    options.encoding.page_bytes = 256;
    let mut writer = Writer::create_with(&path, options).unwrap();
    let sources = ["left", "right"].map(|name| {
        writer
            .transactions::<String>(SourceOptions::new(name, None), "OWNER")
            .unwrap()
    });
    let stages = writer
        .stages::<String>(SourceOptions::new("execute", None))
        .unwrap();
    let events = writer
        .events::<String>(SourceOptions::new("retired", None))
        .unwrap();
    struct Expected {
        owner: u64,
        stage: u64,
        first: u64,
        repeated: u64,
        source: u32,
        payload: String,
    }
    let mut expected = Vec::new();
    for index in 0..48u64 {
        let payload = format!("instruction {index}");
        let owner = writer
            .begin_at(sources[index as usize / 8 % 2], index * 10, &payload, None)
            .unwrap();
        let stage = writer
            .begin_stage_at(stages, owner.owner(), index * 10 + 1, &payload)
            .unwrap();
        writer.end_stage_at(stage, index * 10 + 4).unwrap();
        let event = writer
            .event_at(events, owner.owner(), index * 10 + 7, &payload)
            .unwrap();
        let repeated = writer
            .event_at(events, owner.owner(), index * 10 + 7, &payload)
            .unwrap();
        writer.end_at(owner, index * 10 + 8, Status::Ok).unwrap();
        expected.push(Expected {
            owner: owner.id(),
            stage: stage.id(),
            first: event,
            repeated,
            source: sources[index as usize / 8 % 2].id(),
            payload,
        });
        if index % 16 == 15 {
            writer.flush().unwrap();
        }
    }
    writer.close().unwrap();
    for index_limit in [0, 512, 1 << 20] {
        let reader = Reader::open_with(
            &path,
            ReadOptions {
                owner_cache_entries: 0,
                located_page_cache_bytes: 0,
                selection_index_bytes: index_limit,
                ..Default::default()
            },
        )
        .unwrap();
        let mut retained = Vec::new();
        for source in [sources[1], sources[0], sources[1]] {
            let mut owners = Vec::new();
            reader
                .transactions(
                    TransactionQuery {
                        generator: Some(source.id()),
                        ..Default::default()
                    },
                    |record| {
                        owners.push(record);
                        true
                    },
                )
                .unwrap();
            let selected: Vec<_> = expected
                .iter()
                .filter(|entry| entry.source == source.id())
                .collect();
            assert_eq!(
                owners.iter().map(vtr::Record::id).collect::<Vec<_>>(),
                selected.iter().map(|row| row.owner).collect::<Vec<_>>()
            );
            owners.reverse();
            owners.push(owners[0].clone());
            retained = reader.expand_many(&owners).unwrap();
            for (owner, expansion) in owners.iter().zip(&retained) {
                let row = expected.iter().find(|row| row.owner == owner.id()).unwrap();
                assert!(expansion.complete);
                assert!(expansion.missing_blocks.is_empty());
                assert_eq!(expansion.owner.id(), row.owner);
                assert_eq!(expansion.owner.decode::<String>().unwrap(), row.payload);
                assert_eq!(
                    expansion
                        .located
                        .iter()
                        .map(vtr::Record::id)
                        .collect::<Vec<_>>(),
                    [row.stage, row.first, row.repeated]
                );
                for child in &expansion.located {
                    assert_eq!(child.parent(), Some(row.owner));
                    assert_eq!(child.decode::<String>().unwrap(), row.payload);
                }
            }
            assert!(reader.cache_stats().selection_bytes <= index_limit);
            let mut stopped = Vec::new();
            reader
                .transactions(
                    TransactionQuery {
                        generator: Some(source.id()),
                        ..Default::default()
                    },
                    |record| {
                        stopped.push(record.id());
                        if stopped.len() == 1 {
                            assert_eq!(
                                reader.lookup(record.id()).unwrap().unwrap().id(),
                                record.id()
                            );
                            reader.clear_cache();
                        }
                        stopped.len() < 3
                    },
                )
                .unwrap();
            assert_eq!(
                stopped,
                selected
                    .iter()
                    .take(3)
                    .map(|row| row.owner)
                    .collect::<Vec<_>>()
            );
        }
        assert!(reader.expand_many(&[]).unwrap().is_empty());
        reader.validate().unwrap();
        reader.clear_cache();
        assert_eq!(reader.cache_stats().selection_bytes, 0);
        drop(reader);
        assert_eq!(
            retained[0].located[0].decode::<String>().unwrap(),
            retained[0].owner.decode::<String>().unwrap()
        );
    }
}

#[test]
fn batched_expansion_reports_missing_blocks_and_rejects_foreign_records() {
    use vtr::framing::{Container, FramedWriter};
    let bytes = include_bytes!("fixtures/typed.vtr");
    let container = Container::from_bytes(bytes.to_vec(), true).unwrap();
    let mut truncated = FramedWriter::with_identity(Vec::new(), container.identity).unwrap();
    for section in container
        .sections()
        .iter()
        .filter(|section| section.kind != 9)
    {
        truncated
            .section(
                section.kind,
                section.flags,
                container.payload(section, true).unwrap(),
                section.aux0,
                section.aux1,
                section.block_number,
            )
            .unwrap();
    }
    truncated.finish(true, 0).unwrap();
    let reader = Reader::from_bytes(truncated.into_inner()).unwrap();
    let owner = reader.lookup(1).unwrap().unwrap();
    assert!(!owner.child_blocks().is_empty());
    let expansions = reader.expand_many(&[owner.clone(), owner.clone()]).unwrap();
    assert_eq!(expansions.len(), 2);
    for expansion in expansions {
        assert_eq!(expansion.owner.id(), owner.id());
        assert!(!expansion.complete);
        assert!(expansion.located.is_empty());
        assert_eq!(expansion.missing_blocks, owner.child_blocks());
    }
    assert!(!reader.validate().unwrap().missing.is_empty());
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("other.vtr");
    vtr::Writer::create(&path).unwrap().close().unwrap();
    let foreign = Reader::open(path).unwrap();
    assert!(foreign.expand_many(&[owner]).is_err());
    let complete = Reader::from_bytes(bytes.to_vec()).unwrap();
    let mut child = None;
    complete
        .records(RecordQuery::default(), |record| {
            child = Some(record);
            false
        })
        .unwrap();
    assert!(complete.expand_many(&[child.unwrap()]).is_err());
}

#[test]
fn numeric_track_selection_delivers_complete_payloads_after_skipping_other_tracks() {
    use vtr::{ExecutionMode, Recorder, SourceOptions, Status, Writer, WriterOptions};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("numeric.vtr");
    let mut options = WriterOptions {
        mode: ExecutionMode::Inline,
        ..Default::default()
    };
    options.encoding.page_bytes = 512;
    let mut writer = Writer::create_with(&path, options).unwrap();
    let sources = ["left", "right"].map(|name| {
        writer
            .transactions::<[u64; 3]>(SourceOptions::new(name, None), "OWNER")
            .unwrap()
    });
    let mut ids = Vec::new();
    for index in 0..16u64 {
        let owner = writer
            .begin_at(
                sources[index as usize / 4 % 2],
                index * 10,
                &[u64::MAX - index, index, 1 << index],
                None,
            )
            .unwrap();
        writer.end_at(owner, index * 10 + 5, Status::Ok).unwrap();
        ids.push(owner.id());
    }
    writer.close().unwrap();
    let reader = Reader::open(path).unwrap();
    for (source, expected) in [
        (sources[0], vec![1, 2, 3, 8, 9]),
        (sources[1], vec![4, 5, 6, 7]),
        (sources[0], vec![1, 2, 3, 8, 9]),
    ] {
        let mut seen = Vec::new();
        reader
            .transactions(
                TransactionQuery {
                    generator: Some(source.id()),
                    begin: 15,
                    end: 95,
                    ..Default::default()
                },
                |record| {
                    seen.push((
                        record.id(),
                        record.begin(),
                        record.end(),
                        record.decode::<[u64; 3]>().unwrap(),
                    ));
                    true
                },
            )
            .unwrap();
        assert_eq!(
            seen,
            expected
                .into_iter()
                .map(|index| (
                    ids[index],
                    index as u64 * 10,
                    index as u64 * 10 + 5,
                    [u64::MAX - index as u64, index as u64, 1 << index]
                ))
                .collect::<Vec<_>>()
        );
    }
    reader.validate().unwrap();
}

#[test]
fn nested_expansion_survives_cache_eviction_clearing_and_disabled_caches() {
    use vtr::{ExecutionMode, Recorder, SourceOptions, Status, Writer, WriterOptions};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("nested.vtr");
    let mut options = WriterOptions {
        mode: ExecutionMode::Inline,
        ..Default::default()
    };
    options.encoding.page_bytes = 256;
    let mut writer = Writer::create_with(&path, options).unwrap();
    let source = writer
        .transactions::<u64>(SourceOptions::new("owners", None), "OWNER")
        .unwrap();
    let stages = writer
        .stages::<String>(SourceOptions::new("stages", None))
        .unwrap();
    let mut expected = Vec::new();
    for i in 0..12u64 {
        let owner = writer.begin_at(source, i * 10, &i, None).unwrap();
        let payload = format!("stage {i}: {}", "x".repeat(80));
        let stage = writer
            .begin_stage_at(stages, owner.owner(), i * 10 + 1, &payload)
            .unwrap();
        writer.end_stage_at(stage, i * 10 + 5).unwrap();
        writer.end_at(owner, i * 10 + 9, Status::Ok).unwrap();
        writer.flush().unwrap();
        expected.push((owner.id(), stage.id(), payload));
    }
    writer.close().unwrap();
    for owner_limit in [0, 1, 2] {
        for page_limit in [0, 1, 256, 1 << 20] {
            let reader = Reader::open_with(
                &path,
                ReadOptions {
                    owner_cache_entries: owner_limit,
                    located_page_cache_bytes: page_limit,
                    ..Default::default()
                },
            )
            .unwrap();
            let mut count = 0;
            let mut retained = None;
            reader
                .transactions(
                    TransactionQuery {
                        generator: Some(source.id()),
                        ..Default::default()
                    },
                    |owner| {
                        if owner_limit != 0 {
                            assert!(reader.cache_stats().owner_entries > 0);
                        }
                        let (id, stage, payload) = &expected[count];
                        assert_eq!(owner.id(), *id);
                        let expansion = reader.expand(*id).unwrap();
                        assert!(expansion.complete);
                        assert_eq!(expansion.located.len(), 1);
                        assert_eq!(expansion.located[0].id(), *stage);
                        assert_eq!(expansion.located[0].decode::<String>().unwrap(), *payload);
                        retained = Some(expansion.located[0].clone());
                        if count % 3 == 0 {
                            reader.clear_cache();
                        }
                        let stats = reader.cache_stats();
                        assert!(stats.owner_entries <= owner_limit);
                        assert!(stats.located_page_bytes <= page_limit);
                        count += 1;
                        true
                    },
                )
                .unwrap();
            assert_eq!(count, expected.len());
            let stats = reader.cache_stats();
            if page_limit <= 1 {
                assert_eq!(stats.located_pages, 0);
            } else {
                assert!(stats.located_pages > 0);
            }
            reader.clear_cache();
            assert_eq!(reader.cache_stats().located_page_bytes, 0);
            drop(reader);
            assert_eq!(
                retained.unwrap().decode::<String>().unwrap(),
                expected.last().unwrap().2
            );
        }
    }
}

#[test]
fn relation_scan_preserves_duplicates_outside_endpoints_and_cancellation_across_blocks() {
    use vtr::{ExecutionMode, Recorder, SourceOptions, Status, Writer, WriterOptions};
    for (mode, workers) in [
        (ExecutionMode::Inline, 0),
        (ExecutionMode::Threaded, 0),
        (ExecutionMode::Threaded, 2),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("relations.vtr");
        let mut options = WriterOptions {
            mode,
            ..WriterOptions::default()
        };
        options.encoding.block_records = 2;
        options.encoding.workers = workers;
        let mut writer = Writer::create_with(&path, options).unwrap();
        let source = writer
            .transactions::<()>(SourceOptions::new("owners", None), "OWNER")
            .unwrap();
        let first = writer.begin(source, &(), None).unwrap();
        let second = writer.begin(source, &(), None).unwrap();
        let kind = writer.intern("depends").unwrap();
        let endpoints = [
            (first.id(), second.id()),
            (first.id(), second.id()),
            (0, first.id()),
            (second.id(), 0),
            (second.id(), first.id()),
        ];
        for (index, &(from, to)) in endpoints.iter().enumerate() {
            writer.relate(kind, from, to, vec![]).unwrap();
            if index == 1 {
                writer.flush().unwrap();
            }
        }
        writer.end(first, Status::Ok).unwrap();
        writer.end(second, Status::Ok).unwrap();
        writer.close().unwrap();
        let reader = Reader::open(&path).unwrap();
        reader.validate().unwrap();
        let mut seen = Vec::new();
        reader
            .scan_relations(|edge| {
                seen.push((edge.source, edge.destination));
                true
            })
            .unwrap();
        assert_eq!(seen, endpoints);
        for stop in [1, 3, endpoints.len()] {
            let mut count = 0;
            reader
                .scan_relations(|_| {
                    count += 1;
                    count < stop
                })
                .unwrap();
            assert_eq!(count, stop);
        }
        let mut outgoing = Vec::new();
        reader
            .relations(first.id(), false, |edge| {
                outgoing.push((edge.source, edge.destination));
                true
            })
            .unwrap();
        assert_eq!(outgoing, endpoints[..2]);
    }
}

#[derive(Debug, PartialEq)]
struct Instruction {
    pc: u64,
    opcode: u64,
}

impl Payload for Instruction {
    fn bind(types: &mut Types) -> vtr::Result<TypeId> {
        types.structure(
            "Instruction",
            vec![
                Field::new("pc", Primitive::U64.id()),
                Field::new("opcode", Primitive::U64.id()),
            ],
        )
    }
    fn encode(&self, out: &mut Vec<u8>) -> vtr::Result<()> {
        self.pc.encode(out)?;
        self.opcode.encode(out)
    }
    fn decode(reader: &mut PayloadReader<'_>) -> vtr::Result<Self> {
        Ok(Self {
            pc: u64::decode(reader)?,
            opcode: u64::decode(reader)?,
        })
    }
}

#[test]
fn cpp_typed_trace_retains_schema_and_records_after_reader_and_cache_destruction() {
    let reader = Reader::from_bytes_with(
        include_bytes!("fixtures/typed.vtr").to_vec(),
        ReadOptions {
            owner_cache_entries: 1,
            owner_cache_bytes: 4096,
            ..ReadOptions::default()
        },
    )
    .unwrap();
    let generator = reader.find_generator("core0.instructions").unwrap();
    let execute = reader.find_generator("core0.execute").unwrap();
    let mut owners = Vec::new();
    reader
        .transactions(TransactionQuery::default(), |record| {
            owners.push(record);
            true
        })
        .unwrap();
    assert_eq!(owners.len(), 1);
    let owner = owners.pop().unwrap();
    assert_eq!(owner.generator(), Some(generator));
    assert_eq!((owner.begin(), owner.end()), (10, 15));
    assert_eq!(
        owner.payload().decode::<Instruction>().unwrap(),
        Instruction {
            pc: 0x8000,
            opcode: 0x13
        }
    );
    assert!(owner.payload().decode::<[u64; 2]>().is_err());
    assert_eq!(
        owner.payload().field("pc").unwrap().scalar().unwrap(),
        Value::U64(0x8000)
    );
    let expansion = reader.expand(owner.id()).unwrap();
    assert!(expansion.complete);
    assert_eq!(expansion.located.len(), 2);
    assert_eq!(expansion.located[0].kind(), RecordKind::Stage);
    assert_eq!(expansion.located[0].generator(), Some(execute));
    assert_eq!(
        (expansion.located[0].begin(), expansion.located[0].end()),
        (11, 14)
    );
    assert_eq!(expansion.located[1].kind(), RecordKind::Event);
    let mut at_end = 0;
    reader
        .records(
            RecordQuery {
                generator: Some(execute),
                begin: 14,
                end: 14,
                ..RecordQuery::default()
            },
            |_| {
                at_end += 1;
                true
            },
        )
        .unwrap();
    assert_eq!(at_end, 0);
    let mut at_begin = 0;
    reader
        .records(
            RecordQuery {
                begin: 11,
                end: 11,
                ..RecordQuery::default()
            },
            |_| {
                at_begin += 1;
                true
            },
        )
        .unwrap();
    assert_eq!(at_begin, 1);
    let retained = reader.lookup(owner.id()).unwrap().unwrap();
    let payload = retained.payload().field("opcode").unwrap();
    reader.clear_cache();
    assert_eq!(reader.cache_stats().owner_entries, 0);
    let report = reader.validate().unwrap();
    assert_eq!(report.records, 3);
    assert_eq!(report.relations, 0);
    assert!(report.missing.is_empty());
    drop(reader);
    assert_eq!(payload.decode::<u64>().unwrap(), 0x13);
    assert_eq!(
        retained.payload().decode::<Instruction>().unwrap().pc,
        0x8000
    );
}
