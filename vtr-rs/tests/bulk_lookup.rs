use vtr::{
    ExecutionMode, ReadOptions, Reader, Recorder, SourceOptions, Status, Writer, WriterOptions,
};

#[test]
fn selected_records_and_parent_summaries_survive_mixed_requests_and_reader_close() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("selected.vtr");
    let mut options = WriterOptions {
        mode: ExecutionMode::Inline,
        ..Default::default()
    };
    options.encoding.page_bytes = 256;
    let mut writer = Writer::create_with(&path, options).unwrap();
    let source = writer
        .transactions::<String>(SourceOptions::new("instructions", None), "WORK")
        .unwrap();
    let scalar = writer
        .transactions::<u64>(SourceOptions::new("counter", None), "COUNT")
        .unwrap();
    let stages = writer
        .stages::<String>(SourceOptions::new("execute", None))
        .unwrap();
    let events = writer
        .events::<String>(SourceOptions::new("retired", None))
        .unwrap();
    let logger = writer
        .logger(SourceOptions::new("diagnostics", None))
        .unwrap();
    let message =
        vtr::logging::declare::<u64>(&mut writer, vtr::logging::CallsiteOptions::new("value {}"))
            .unwrap();
    let clock = writer.clock(SourceOptions::new("clock", None)).unwrap();
    let stretch = writer.clock_run(clock, 0, 2).unwrap();
    let name = writer.intern("internal").unwrap();
    let key = writer.intern("vtr.label").unwrap();
    let long = writer
        .begin_at(source, 0, &"long operation".into(), None)
        .unwrap();
    let mut expected = Vec::new();
    for i in 0..48 {
        let payload = format!("instruction {i}");
        let owner = writer.begin_at(source, i * 10, &payload, None).unwrap();
        let event = writer
            .embedded_event(
                owner.owner(),
                i * 10 + 1,
                name,
                vec![vtr::Attribute {
                    key,
                    value: vtr::Value::Text(payload.clone()),
                }],
            )
            .unwrap();
        let embedded = writer
            .embedded_stage(
                owner.owner(),
                i * 10 + 2,
                name,
                name,
                Some(i * 10 + 4),
                vec![],
            )
            .unwrap();
        let stage = writer
            .begin_stage_at(stages, owner.owner(), i * 10 + 3, &payload)
            .unwrap();
        writer.end_stage_at(stage, i * 10 + 5).unwrap();
        let located = writer
            .event_at(events, owner.owner(), i * 10 + 6, &payload)
            .unwrap();
        writer.end_at(owner, i * 10 + 8, Status::Ok).unwrap();
        expected.push((owner.id(), event, embedded, stage.id(), located, payload));
        if i % 8 == 7 {
            writer.flush().unwrap();
        }
    }
    let number = writer.begin_at(scalar, 500, &u64::MAX, None).unwrap();
    writer.end_at(number, 501, Status::Ok).unwrap();
    let log = writer
        .log_at(logger, message, 501, &7, Some(long.owner()))
        .unwrap();
    writer.end_at(long, 502, Status::Ok).unwrap();
    writer.clock_stop(clock, 504).unwrap();
    writer.close().unwrap();
    let row = &expected[17];
    let ids = [
        row.3,
        long.id(),
        row.1,
        u64::MAX,
        0,
        row.0,
        row.0,
        row.2,
        number.id(),
        row.4,
        stretch,
        log,
    ];
    for budget in [0, 512, 1 << 20] {
        let reader = Reader::open_with(
            &path,
            ReadOptions {
                owner_cache_entries: 0,
                located_page_cache_bytes: 0,
                selection_index_bytes: budget,
                ..Default::default()
            },
        )
        .unwrap();
        let mut records = vec![None; ids.len()];
        reader
            .lookup_many(&ids, |index, record| {
                assert_eq!(record.id(), ids[index]);
                assert!(records[index].replace(record).is_none());
                true
            })
            .unwrap();
        assert!(records[3].is_none() && records[4].is_none());
        for index in [0, 5, 6, 9] {
            assert_eq!(
                records[index].as_ref().unwrap().decode::<String>().unwrap(),
                row.5
            );
        }
        assert_eq!(
            records[1].as_ref().unwrap().decode::<String>().unwrap(),
            "long operation"
        );
        assert_eq!(
            records[8].as_ref().unwrap().decode::<u64>().unwrap(),
            u64::MAX
        );
        assert_eq!(
            records[2].as_ref().unwrap().kind(),
            vtr::RecordKind::EmbeddedEvent
        );
        assert_eq!(
            records[7].as_ref().unwrap().kind(),
            vtr::RecordKind::EmbeddedStage
        );
        assert_eq!(records[2].as_ref().unwrap().parent(), Some(row.0));
        assert_eq!(
            (
                records[7].as_ref().unwrap().begin(),
                records[7].as_ref().unwrap().end()
            ),
            (172, 174)
        );
        assert_eq!(records[7].as_ref().unwrap().name(), Some(name));
        assert_eq!(records[7].as_ref().unwrap().lane(), Some(name));
        assert_eq!(records[10].as_ref().unwrap().kind(), vtr::RecordKind::Clock);
        assert_eq!(
            (
                records[10].as_ref().unwrap().begin(),
                records[10].as_ref().unwrap().end()
            ),
            (0, 504)
        );
        assert_eq!(records[11].as_ref().unwrap().kind(), vtr::RecordKind::Log);
        assert_eq!(
            records[11]
                .as_ref()
                .unwrap()
                .payload()
                .field("value")
                .unwrap()
                .decode::<u64>()
                .unwrap(),
            7
        );

        assert_eq!(
            records[2].as_ref().unwrap().attributes()[0].value,
            vtr::Value::Text(row.5.clone())
        );
        assert_eq!(records[5].as_ref().unwrap().events()[0].id, row.1);
        assert_eq!(records[5].as_ref().unwrap().stages()[0].id, row.2);
        assert!(!records[5].as_ref().unwrap().child_blocks().is_empty());
        let mut summaries = vec![None; ids.len()];
        reader
            .summaries(&ids, |index, summary| {
                let record = records[index].as_ref().unwrap();
                assert_eq!(summary.id(), record.id());
                assert_eq!(summary.kind(), record.kind());
                assert_eq!(summary.parent(), record.parent());
                assert_eq!(summary.generator(), record.generator());
                assert_eq!(summary.attributes(), record.attributes());
                assert_eq!(summary.payload().bytes(), record.payload().bytes());
                summaries[index] = Some(summary);
                true
            })
            .unwrap();
        assert!(summaries[3].is_none() && summaries[4].is_none());
        assert_eq!(
            summaries[11]
                .as_ref()
                .unwrap()
                .payload()
                .field("value")
                .unwrap()
                .decode::<u64>()
                .unwrap(),
            7
        );
        let mut count = 0;
        reader
            .lookup_many(&ids, |index, record| {
                count += 1;
                reader.clear_cache();
                assert_eq!(
                    reader.lookup(ids[index]).unwrap().unwrap().id(),
                    record.id()
                );
                false
            })
            .unwrap();
        assert_eq!(count, 1);
        reader
            .summaries(&[], |_, _| panic!("empty request returned a record"))
            .unwrap();
        reader.validate().unwrap();
        drop(reader);
        assert_eq!(
            records[5].as_ref().unwrap().decode::<String>().unwrap(),
            row.5
        );
        assert_eq!(
            summaries[5]
                .as_ref()
                .unwrap()
                .payload()
                .decode::<String>()
                .unwrap(),
            row.5
        );
    }
}

#[test]
fn generator_blocks_return_only_matching_owners_with_optional_activity() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("blocks.vtr");
    let mut writer = Writer::create(&path).unwrap();
    let source = writer
        .transactions::<u64>(SourceOptions::new("work", None), "WORK")
        .unwrap();
    let other = writer
        .transactions::<u64>(SourceOptions::new("other", None), "WORK")
        .unwrap();
    let name = writer.intern("dispatch").unwrap();
    let mut expected = Vec::new();
    for i in 0..96 {
        let start = i * 10;
        let tx = writer.begin_at(source, start, &i, None).unwrap();
        let noise = writer.begin_at(other, start, &0, None).unwrap();
        writer.end_at(noise, start + 1, Status::Ok).unwrap();
        if i >= 32 {
            writer
                .embedded_event(tx.owner(), start + 2, name, vec![])
                .unwrap();
        }
        writer.end_at(tx, start + 3, Status::Ok).unwrap();
        expected.push((tx.id(), start, start + 3, i, Status::Ok));
        if i % 32 == 31 {
            writer.flush().unwrap();
        }
    }
    writer.close().unwrap();
    let reader = Reader::open(path).unwrap();
    let mut summaries = Vec::new();
    let mut events = Vec::new();
    for block in reader.transaction_blocks(source.id()) {
        block
            .summaries(|row| {
                summaries.push((
                    row.id(),
                    row.begin(),
                    row.end(),
                    row.payload().decode::<u64>().unwrap(),
                    row.status(),
                ));
                true
            })
            .unwrap();
        block
            .visit(|row| {
                events.extend(row.events().iter().map(|event| event.time));
                true
            })
            .unwrap();
    }
    assert_eq!(summaries, expected);
    assert_eq!(events, (32..96).map(|i| i * 10 + 2).collect::<Vec<_>>());
}

#[test]
fn shared_blocks_return_each_selected_owner_once_with_its_activity() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("merged.vtr");
    let mut writer = Writer::create(&path).unwrap();
    let [first, skipped, last] = ["first", "skipped", "last"].map(|name| {
        writer
            .transactions::<u64>(SourceOptions::new(name, None), "WORK")
            .unwrap()
    });
    let event = writer.intern("dispatch").unwrap();
    let mut expected = Vec::new();
    for i in 0..64 {
        let start = i * 10;
        for source in [first, skipped, last] {
            let tx = writer.begin_at(source, start, &i, None).unwrap();
            let activity = (i >= 32).then_some(start + 1);
            if let Some(time) = activity {
                writer
                    .embedded_event(tx.owner(), time, event, vec![])
                    .unwrap();
            }
            writer.end_at(tx, start + 2, Status::Ok).unwrap();
            if source.id() != skipped.id() {
                expected.push((source.id(), tx.id(), i, activity));
            }
        }
        if i == 31 {
            writer.flush().unwrap();
        }
    }
    writer.close().unwrap();
    let reader = Reader::open(path).unwrap();
    let mut rows = Vec::new();
    for block in reader.transaction_blocks_for([last.id(), first.id(), last.id()]) {
        block
            .visit(|row| {
                rows.push((
                    row.generator().unwrap(),
                    row.id(),
                    row.decode::<u64>().unwrap(),
                    row.events().first().map(|e| e.time),
                ));
                true
            })
            .unwrap();
    }
    assert_eq!(rows, expected);
}
