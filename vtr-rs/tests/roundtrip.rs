use rand::{Rng, SeedableRng, rngs::StdRng};
use vtr::*;

#[test]
fn late_signals_in_a_clean_group_keep_defaults_until_their_first_change() {
    let cases = [
        (
            SignalKind::Bits {
                width: 4,
                states: 2,
            },
            VarType::Wire,
            "0000",
            "0001",
        ),
        (
            SignalKind::Bits {
                width: 4,
                states: 4,
            },
            VarType::Wire,
            "xxxx",
            "0001",
        ),
        (
            SignalKind::Bits {
                width: 4,
                states: 9,
            },
            VarType::Wire,
            "xxxx",
            "0001",
        ),
        (SignalKind::Real, VarType::Real, "0", "1"),
        (SignalKind::VarLen, VarType::String, "", "ready"),
    ];
    for mode in [ExecutionMode::Inline, ExecutionMode::Threaded] {
        for compression in [Compression::NONE, Compression::LZ4, Compression::ZSTD_FAST] {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("late-signals.vtr");
            let mut options = WriterOptions {
                mode,
                ..WriterOptions::default()
            };
            options.metadata.group_size = 8;
            options.encoding.compression = compression;
            let mut writer = Writer::create_with(&path, options).unwrap();
            let old = writer
                .signal(
                    SourceOptions::new("old", None),
                    SignalKind::Bits {
                        width: 1,
                        states: 2,
                    },
                    VarType::Wire,
                    Direction::Implicit,
                )
                .unwrap();
            writer.emit_u64(old, 1).unwrap();
            writer.advance_time(5).unwrap();
            writer.flush().unwrap();

            let signals: Vec<_> = cases
                .iter()
                .enumerate()
                .map(|(index, &(kind, var_type, _, _))| {
                    writer
                        .signal(
                            SourceOptions::new(format!("late{index}"), None),
                            kind,
                            var_type,
                            Direction::Implicit,
                        )
                        .unwrap()
                })
                .collect();
            for time in [10, 15] {
                writer.advance_time(time).unwrap();
                writer.flush().unwrap();
            }
            writer.advance_time(20).unwrap();
            for (&signal, &(kind, _, _, _)) in signals.iter().zip(&cases) {
                match kind {
                    SignalKind::Bits { .. } => writer.emit_u64(signal, 1),
                    SignalKind::Real => writer.emit_real(signal, 1.0),
                    SignalKind::VarLen => writer.emit_bytes(signal, b"ready"),
                }
                .unwrap();
            }
            writer.advance_time(25).unwrap();
            writer.flush().unwrap();
            writer.advance_time(30).unwrap();
            writer.close().unwrap();

            let reader = Reader::open(path).unwrap();
            reader.validate().unwrap();
            for time in 0..=35 {
                assert_eq!(
                    reader.value_at(old, time).unwrap().borrow().as_u64(),
                    Some(1)
                );
                for (&signal, &(_, _, initial, changed)) in signals.iter().zip(&cases) {
                    assert_eq!(
                        reader.value_at(signal, time).unwrap().to_ascii(),
                        if time < 20 { initial } else { changed },
                        "{mode:?}, {compression:?}, {signal:?}, time {time}"
                    );
                }
            }
        }
    }
}

#[test]
fn random_waveforms_preserve_every_sample_and_window_across_blocks() {
    for mode in [ExecutionMode::Inline, ExecutionMode::Threaded] {
        for codec in [Compression::NONE, Compression::LZ4, Compression::ZSTD_FAST] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("waves.vtr");
            let mut options = WriterOptions {
                mode,
                ..WriterOptions::default()
            };
            options.metadata.group_size = 4;
            options.encoding.compression = codec;
            options.encoding.waveform_records = 37;
            options.encoding.waveform_deduplicate = false;
            let mut writer = Writer::create_with(&path, options).unwrap();
            let mut rng = StdRng::seed_from_u64(71);
            let mut signals = Vec::new();
            let mut expected = Vec::<Vec<(u64, String)>>::new();
            for time in 0..180 {
                writer.advance_time(time / 2).unwrap();
                if time % 9 == 0 {
                    let index = signals.len();
                    let kind = match index % 5 {
                        0 => SignalKind::Bits {
                            width: [1, 7, 64, 129][index % 4],
                            states: 2,
                        },
                        1 => SignalKind::Bits {
                            width: 37,
                            states: 4,
                        },
                        2 => SignalKind::Bits {
                            width: 17,
                            states: 9,
                        },
                        3 => SignalKind::Real,
                        _ => SignalKind::VarLen,
                    };
                    let var = match kind {
                        SignalKind::Real => VarType::Real,
                        SignalKind::VarLen => VarType::String,
                        SignalKind::Bits { .. } => VarType::Wire,
                    };
                    let signal = writer
                        .signal(
                            SourceOptions::new(format!("s{index}"), None),
                            kind,
                            var,
                            Direction::Implicit,
                        )
                        .unwrap();
                    writer
                        .alias(
                            signal,
                            SourceOptions::new(format!("alias{index}"), None),
                            var,
                            Direction::Implicit,
                        )
                        .unwrap();
                    signals.push((signal, kind));
                    expected.push(Vec::new());
                }
                for (index, &(signal, kind)) in signals.iter().enumerate() {
                    if rng.gen_ratio(1, 3) {
                        continue;
                    }
                    let ascii = match kind {
                        SignalKind::Bits { width, states } => {
                            let stride = match states {
                                2 => 1,
                                4 => 2,
                                _ => 4,
                            };
                            let mut bytes = vec![0; vtr::signal::packed_len(width, states)];
                            let mut chars = Vec::new();
                            for bit in 0..width as usize {
                                let value = rng.gen_range(0..states);
                                bytes[bit * stride / 8] |= value << (bit * stride % 8);
                                chars.push(if states == 9 {
                                    b"01xzuwlh-"[value as usize]
                                } else {
                                    b"01xz"[value as usize]
                                });
                            }
                            writer.emit_packed(signal, states, &bytes).unwrap();
                            chars.reverse();
                            String::from_utf8(chars).unwrap()
                        }
                        SignalKind::Real => {
                            let value = f64::from_bits(rng.r#gen());
                            writer.emit_real(signal, value).unwrap();
                            OwnedSignalValue::Real(value).to_ascii()
                        }
                        SignalKind::VarLen => {
                            let bytes = format!("{index}:{}", rng.r#gen::<u32>());
                            writer.emit_bytes(signal, bytes.as_bytes()).unwrap();
                            bytes
                        }
                    };
                    expected[index].push((time / 2, ascii));
                }
            }
            writer.close().unwrap();
            let reader = Reader::open(&path).unwrap();
            assert!(reader.block_count() > 10);
            for (index, &(signal, _)) in signals.iter().enumerate() {
                assert_eq!(reader.find_signal(&format!("alias{index}")), Some(signal));
                let history = reader.load_signal(signal).unwrap();
                let actual = history
                    .times()
                    .iter()
                    .enumerate()
                    .map(|(i, &time)| (time, history.get(i).to_ascii()))
                    .collect::<Vec<_>>();
                assert_eq!(
                    actual, expected[index],
                    "{mode:?}, {codec:?}, signal {index}"
                );
                for query in [
                    TimeWindow { first: 5, last: 17 },
                    TimeWindow {
                        first: 30,
                        last: 30,
                    },
                    TimeWindow {
                        first: 81,
                        last: 105,
                    },
                ] {
                    let mut actual = Vec::new();
                    reader
                        .changes(Some(signal), query, |time, _, value| {
                            actual.push((time, value.to_ascii()));
                            true
                        })
                        .unwrap();
                    assert_eq!(
                        actual,
                        expected[index]
                            .iter()
                            .filter(|(time, _)| *time >= query.first && *time <= query.last)
                            .cloned()
                            .collect::<Vec<_>>()
                    );
                    for time in query.first..=query.last {
                        if let Some((_, value)) =
                            expected[index].iter().rev().find(|(at, _)| *at <= time)
                        {
                            assert_eq!(&reader.value_at(signal, time).unwrap().to_ascii(), value);
                        }
                    }
                }
            }
            let retained = reader.load_signal(signals[0].0).unwrap();
            drop(reader);
            assert_eq!(retained.times().len(), expected[0].len());
        }
    }
}

#[test]
fn events_keep_identical_repetitions_while_wires_deduplicate() {
    for mode in [ExecutionMode::Inline, ExecutionMode::Threaded] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("events.vtr");
        let mut options = WriterOptions {
            mode,
            ..WriterOptions::default()
        };
        options.encoding.waveform_records = 3;
        let mut writer = Writer::create_with(&path, options).unwrap();
        let kind = SignalKind::Bits {
            width: 1,
            states: 2,
        };
        let event = writer
            .signal(
                SourceOptions::new("event", None),
                kind,
                VarType::Event,
                Direction::Implicit,
            )
            .unwrap();
        let wire = writer
            .signal(
                SourceOptions::new("wire", None),
                kind,
                VarType::Wire,
                Direction::Implicit,
            )
            .unwrap();
        writer
            .alias(
                event,
                SourceOptions::new("alias", None),
                VarType::Event,
                Direction::Implicit,
            )
            .unwrap();
        for time in 0..20 {
            writer.advance_time(time / 3).unwrap();
            writer.emit_u64(event, 1).unwrap();
            writer.emit_u64(wire, 1).unwrap();
        }
        writer.close().unwrap();
        let reader = Reader::open(path).unwrap();
        assert_eq!(reader.load_signal(event).unwrap().len(), 20);
        assert_eq!(reader.load_signal(wire).unwrap().len(), 1);
        assert_eq!(reader.find_signal("alias"), Some(event));
    }
}

#[test]
fn dynamic_aliases_cross_groups_and_runs_without_reusing_sample_hash_collisions() {
    for mode in [ExecutionMode::Inline, ExecutionMode::Threaded] {
        for compression in [Compression::NONE, Compression::LZ4, Compression::ZSTD_FAST] {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("aliases.vtr");
            let mut options = WriterOptions {
                mode,
                ..WriterOptions::default()
            };
            options.metadata.group_size = 128;
            options.encoding.compression = compression;
            let mut writer = Writer::create_with(&path, options).unwrap();
            let signals: Vec<_> = (0..130)
                .map(|signal| {
                    writer
                        .signal(
                            SourceOptions::new(format!("s{signal}"), None),
                            SignalKind::Bits {
                                width: 16,
                                states: 2,
                            },
                            VarType::Wire,
                            Direction::Implicit,
                        )
                        .unwrap()
                })
                .collect();
            for time in 0..128 {
                writer.advance_time(time).unwrap();
                for (index, &signal) in signals.iter().enumerate() {
                    let value = if index == 129 && time == 64 {
                        5
                    } else {
                        time % 2
                    };
                    writer.emit_u64(signal, value).unwrap();
                }
            }
            writer.close().unwrap();
            let reader = Reader::open(path).unwrap();
            reader.validate().unwrap();
            for (index, signal) in signals.into_iter().enumerate() {
                let history = reader.load_signal(signal).unwrap();
                assert_eq!(history.len(), 128);
                for time in 0..128 {
                    let expected = if index == 129 && time == 64 {
                        5
                    } else {
                        time % 2
                    };
                    assert_eq!(history.get(time as usize).as_u64(), Some(expected));
                    assert_eq!(
                        reader.value_at(signal, time).unwrap().borrow().as_u64(),
                        Some(expected)
                    );
                }
            }
        }
    }
}

#[test]
fn clock_window_and_point_queries_preserve_the_phase_across_an_idle_gap() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clock.vtr");
    let mut writer = Writer::create_with(&path, WriterOptions::default()).unwrap();
    let clock = writer
        .signal(
            SourceOptions::new("clk", None),
            SignalKind::Bits {
                width: 1,
                states: 2,
            },
            VarType::Wire,
            Direction::Implicit,
        )
        .unwrap();
    for cycle in 0..80 {
        let time = 100 + cycle * 3 + if cycle >= 40 { 50 } else { 0 };
        writer.advance_time(time).unwrap();
        writer.emit_u64(clock, cycle % 2).unwrap();
    }
    writer.close().unwrap();
    let reader = Reader::open(path).unwrap();
    reader.validate().unwrap();
    let mut edges = Vec::new();
    reader
        .changes(
            Some(clock),
            TimeWindow {
                first: 215,
                last: 275,
            },
            |time, _, value| {
                edges.push((time, value.as_u64().unwrap()));
                true
            },
        )
        .unwrap();
    assert_eq!(edges, [(217, 1), (270, 0), (273, 1)]);
    assert_eq!(
        reader.value_at(clock, 269).unwrap().borrow().as_u64(),
        Some(1)
    );
}

#[test]
fn regularly_sampled_wrapping_counters_stay_compact_and_read_back_exactly() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("counters.vtr");
    let mut writer = Writer::create(&path).unwrap();
    let counters = [(13, 8180u64, 3u64), (16, 17, 65535), (64, u64::MAX - 20, 7)];
    let signals: Vec<_> = counters
        .iter()
        .enumerate()
        .map(|(i, &(width, _, _))| {
            writer
                .signal(
                    SourceOptions::new(format!("counter{i}"), None),
                    SignalKind::Bits { width, states: 2 },
                    VarType::Wire,
                    Direction::Output,
                )
                .unwrap()
        })
        .collect();
    let value = |tick: u64, width, initial: u64, step: u64| {
        initial.wrapping_add(tick.wrapping_mul(step)) & (u64::MAX >> (64u32 - width))
    };
    for tick in 0..32_768 {
        writer.advance_time(tick).unwrap();
        for (&signal, &(width, initial, step)) in signals.iter().zip(&counters) {
            writer
                .emit_u64(signal, value(tick, width, initial, step))
                .unwrap();
        }
    }
    writer.close().unwrap();
    assert!(path.metadata().unwrap().len() < 8192);
    let reader = Reader::open(&path).unwrap();
    for (&signal, &(width, initial, step)) in signals.iter().zip(&counters) {
        let mut seen = 0;
        reader
            .changes(
                Some(signal),
                TimeWindow {
                    first: 0,
                    last: 32_767,
                },
                |time, _, observed| {
                    assert_eq!(time, seen);
                    assert_eq!(observed.as_u64(), Some(value(time, width, initial, step)));
                    seen += 1;
                    true
                },
            )
            .unwrap();
        assert_eq!(seen, 32_768);
    }
}
