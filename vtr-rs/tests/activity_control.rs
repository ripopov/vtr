//! Progress, cancellation and concurrent publication of activity sidecars.

use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};
use vtr::activity::{
    self, Block, BlockScan, BuildControl, BuildOptions, Identity, Sidecar, Source, SourceFormat,
};
use vtr::{Error, Result};

#[test]
fn empty_signal_tables_yield_and_cancel_during_initialization() {
    use std::{
        cell::Cell,
        future::Future,
        task::{Context, Poll, Waker},
    };
    let identity = Identity {
        format: SourceFormat::Vtr,
        length: 32,
        toc_crc: 7,
        recording: vtr::RecordingId([17; 16]),
    };
    let mut bytes = Vec::new();
    activity::Builder::new(&mut bytes, identity, 4096, 0)
        .unwrap()
        .finish()
        .unwrap();
    for cancel_at in [None, Some(32)] {
        let checkpoints = Cell::new(0);
        let mut decode = std::pin::pin!(activity::Index::decode_with(
            &bytes,
            &identity,
            |_| Ok(()),
            || {
                let count = checkpoints.get() + 1;
                checkpoints.set(count);
                let mut waiting = true;
                std::future::poll_fn(move |_| {
                    if waiting {
                        waiting = false;
                        Poll::Pending
                    } else {
                        Poll::Ready(if cancel_at == Some(count) {
                            Err(Error::State("cancelled"))
                        } else {
                            Ok(())
                        })
                    }
                })
            }
        ));
        let mut pending = 0;
        let result = loop {
            match decode
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
            {
                Poll::Pending => pending += 1,
                Poll::Ready(result) => break result,
            }
        };
        if let Some(limit) = cancel_at {
            assert!(matches!(result, Err(Error::State("cancelled"))));
            assert_eq!(checkpoints.get(), limit);
            assert_eq!(pending, limit);
        } else {
            let index = result.unwrap();
            assert_eq!(index.signal_count(), 4096);
            assert_eq!(index.stretch_count(), 0);
            assert!(pending >= 4096);
            assert_eq!(
                index.memory_bytes(),
                activity::Index::decode(&bytes, &identity)
                    .unwrap()
                    .memory_bytes()
            );
        }
    }
}

struct Trace {
    blocks: Vec<Block>,
    pause: Option<(mpsc::SyncSender<()>, Mutex<mpsc::Receiver<()>>)>,
    costs: Vec<u64>,
    cancel_after_estimate: Option<(usize, Arc<BuildControl>)>,
    output: Option<Arc<OutputProgress>>,
}

struct OutputProgress {
    writing: Mutex<bool>,
    changed: Condvar,
    admitted: mpsc::SyncSender<()>,
}

impl Trace {
    fn new() -> Self {
        Self {
            blocks: (0..6)
                .map(|i| Block {
                    start: i * 100,
                    end: (i + 1) * 100 - 1,
                    bytes: 4096,
                })
                .collect(),
            pause: None,
            costs: vec![1024; 6],
            cancel_after_estimate: None,
            output: None,
        }
    }
}

impl Source for Trace {
    type Worker = ();
    fn identity(&self) -> Identity {
        Identity {
            format: SourceFormat::Vtr,
            length: 100_000,
            toc_crc: 5,
            recording: vtr::framing::RecordingId([42; 16]),
        }
    }
    fn signal_count(&self) -> u32 {
        1
    }
    fn t_min(&self) -> u64 {
        0
    }
    fn blocks(&self) -> &[Block] {
        &self.blocks
    }
    fn cost(&self, i: usize) -> Result<u64> {
        let cost = *self
            .costs
            .get(i)
            .ok_or(Error::State("source block unavailable"))?;
        if let Some((block, control)) = &self.cancel_after_estimate
            && i == *block
        {
            control.cancel();
        }
        Ok(cost)
    }
    fn worker(&self) {}
    fn scan(&self, (): &mut (), i: usize, scan: &mut BlockScan) -> Result<()> {
        if let Some(output) = &self.output {
            if matches!(i, 1 | 2) {
                let (writing, _) = output
                    .changed
                    .wait_timeout_while(
                        output.writing.lock().unwrap(),
                        Duration::from_secs(5),
                        |writing| !*writing,
                    )
                    .unwrap();
                assert!(*writing, "the first block must reach the output");
            } else if i == 3 {
                output.admitted.send(()).unwrap();
            }
        }
        if i == 1
            && let Some((entered, resume)) = &self.pause
        {
            entered.send(()).unwrap();
            resume
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(5))
                .expect("resume the scan");
        }
        for t in (self.blocks[i].start + 1..self.blocks[i].end).step_by(3) {
            scan.push(0, t)?;
        }
        Ok(())
    }
}

#[test]
fn worker_completion_and_admission_continue_while_output_is_blocked() {
    struct Output {
        progress: Arc<OutputProgress>,
        admitted: mpsc::Receiver<()>,
        bytes: Vec<u8>,
        blocked: bool,
    }
    impl std::io::Write for Output {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if !self.blocked && bytes.len() == 24 && bytes.starts_with(&2u32.to_le_bytes()) {
                self.blocked = true;
                *self.progress.writing.lock().unwrap() = true;
                self.progress.changed.notify_all();
                self.admitted
                    .recv_timeout(Duration::from_secs(5))
                    .map_err(std::io::Error::other)?;
            }
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let (admitted, waiting) = mpsc::sync_channel(1);
    let progress = Arc::new(OutputProgress {
        writing: Mutex::new(false),
        changed: Condvar::new(),
        admitted,
    });
    let trace = Trace {
        output: Some(progress.clone()),
        ..Trace::new()
    };
    let mut output = Output {
        progress,
        admitted: waiting,
        bytes: Vec::new(),
        blocked: false,
    };
    activity::build_from(
        &trace,
        &mut output,
        &BuildOptions {
            threads: 2,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(output.blocked);
    let mut expected = Vec::new();
    activity::build_from(&Trace::new(), &mut expected, &BuildOptions::default()).unwrap();
    assert_eq!(output.bytes, expected);
}

#[test]
fn oversized_estimates_scan_exclusively_between_parallel_blocks() {
    let trace = Trace::new();
    let mut expected = Vec::new();
    activity::build_from(&trace, &mut expected, &BuildOptions::default()).unwrap();
    for costs in [
        vec![u64::MAX; 6],
        vec![1024, u64::MAX, 1024, 1024, u64::MAX, 1024],
    ] {
        let trace = Trace {
            costs,
            ..Trace::new()
        };
        let control = Arc::new(BuildControl::default());
        let (tx, rx) = mpsc::channel();
        let progress = control.clone();
        let worker = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let result = activity::build_from(
                &trace,
                &mut bytes,
                &BuildOptions {
                    threads: 4,
                    memory: 32 << 10,
                    control: Some(control),
                },
            );
            tx.send(result.map(|_| bytes)).unwrap();
        });
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(5))
                .expect("exclusive scans must make progress")
                .unwrap(),
            expected
        );
        worker.join().unwrap();
        assert_eq!(progress.progress().completed, 6);
    }
}

#[test]
fn exclusive_scans_reject_actual_growth_that_exceeds_the_budget() {
    let trace = Trace {
        blocks: vec![Block {
            start: 0,
            end: 100_000,
            bytes: 4096,
        }],
        costs: vec![u64::MAX],
        ..Trace::new()
    };
    let control = Arc::new(BuildControl::default());
    let error = activity::build_from(
        &trace,
        std::io::sink(),
        &BuildOptions {
            memory: 4096,
            threads: 4,
            control: Some(control.clone()),
        },
    )
    .unwrap_err();
    assert!(error.to_string().contains("block 0"), "{error}");
    assert!(error.to_string().contains("memory limit"), "{error}");
    assert_eq!(control.progress().completed, 0);
}

#[test]
fn controlled_builds_have_identical_bytes_and_complete_progress() {
    let trace = Trace::new();
    let mut plain = Vec::new();
    activity::build_from(&trace, &mut plain, &BuildOptions::default()).unwrap();
    for threads in [1, 2, 7] {
        let control = Arc::new(BuildControl::default());
        let options = BuildOptions {
            threads,
            control: Some(control.clone()),
            ..Default::default()
        };
        let mut controlled = Vec::new();
        activity::build_from(&trace, &mut controlled, &options).unwrap();
        assert_eq!(plain, controlled);
        assert_eq!(control.progress().completed, trace.blocks.len());
        assert_eq!(control.progress().total, trace.blocks.len());
    }
}

#[test]
fn cancelling_during_planning_stops_source_reads_and_leaves_output_empty() {
    for available in [1, 6] {
        let control = Arc::new(BuildControl::default());
        let trace = Trace {
            costs: vec![1024; available],
            cancel_after_estimate: Some((available - 1, control.clone())),
            ..Trace::new()
        };
        let options = BuildOptions {
            control: Some(control),
            ..Default::default()
        };
        let mut output = Vec::new();
        let result = activity::build_from(&trace, &mut output, &options);
        assert!(matches!(
            result,
            Err(Error::State("activity index build cancelled"))
        ));
        assert!(output.is_empty());
    }
}

#[test]
fn cancellation_during_a_scan_stops_and_removes_temporary_output() {
    let dir = tempfile::tempdir().unwrap();
    let (entered, waiting) = mpsc::sync_channel(1);
    let (resume, paused) = mpsc::sync_channel(1);
    let mut trace = Trace::new();
    trace.pause = Some((entered, Mutex::new(paused)));
    let control = Arc::new(BuildControl::default());
    let options = BuildOptions {
        threads: 1,
        control: Some(control.clone()),
        ..Default::default()
    };
    let sidecar = Sidecar::new(&dir.path().join("run.vtr"), &trace.identity(), None);
    std::thread::scope(|scope| {
        let build = scope.spawn(|| {
            sidecar.write_with_control(&control, |w| activity::build_from(&trace, w, &options))
        });
        waiting
            .recv_timeout(Duration::from_secs(5))
            .expect("second block started");
        let deadline = Instant::now() + Duration::from_secs(5);
        while control.progress().completed == 0 {
            assert!(Instant::now() < deadline, "first block must be stitched");
            std::thread::yield_now();
        }
        assert_eq!(control.progress().total, 6);
        assert!(control.cancel());
        resume.send(()).unwrap();
        assert!(matches!(
            build.join().unwrap(),
            Err(Error::State("activity index build cancelled"))
        ));
    });
    assert!(std::fs::read_dir(dir.path()).unwrap().next().is_none());
    assert!(control.progress().completed < control.progress().total);
}

#[test]
fn cancellation_at_publication_preserves_an_existing_index() {
    let dir = tempfile::tempdir().unwrap();
    let trace = Trace::new();
    let sidecar = Sidecar::new(&dir.path().join("run.vtr"), &trace.identity(), None);
    sidecar
        .write(|w| activity::build_from(&trace, w, &BuildOptions::default()))
        .unwrap();
    let bytes = std::fs::read(&sidecar.beside).unwrap();
    let control = Arc::new(BuildControl::default());
    let options = BuildOptions {
        control: Some(control.clone()),
        ..Default::default()
    };
    let result = sidecar.write_with_control(&control, |w| {
        let summary = activity::build_from(&trace, w, &options)?;
        assert!(control.cancel());
        Ok(summary)
    });
    assert!(result.is_err());
    assert_eq!(std::fs::read(&sidecar.beside).unwrap(), bytes);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn concurrent_builds_do_not_share_temporary_files() {
    let dir = tempfile::tempdir().unwrap();
    let trace = Trace::new();
    let sidecar = Sidecar::new(&dir.path().join("run.vtr"), &trace.identity(), None);
    let cancelled = BuildControl::default();
    sidecar
        .write(|w| {
            let summary = activity::build_from(&trace, w, &BuildOptions::default())?;
            let second = sidecar.write_with_control(&cancelled, |second| {
                let result = activity::build_from(&trace, second, &BuildOptions::default())?;
                assert_eq!(
                    std::fs::read_dir(dir.path()).unwrap().count(),
                    2,
                    "each build owns its temporary output"
                );
                cancelled.cancel();
                Ok(result)
            });
            assert!(second.is_err());
            Ok(summary)
        })
        .unwrap();
    assert!(sidecar.load(&trace.identity()).is_some());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn signal_tables_are_admitted_before_allocating_even_without_waveform_blocks() {
    struct Empty;
    impl Source for Empty {
        type Worker = ();
        fn identity(&self) -> Identity {
            Trace::new().identity()
        }
        fn signal_count(&self) -> u32 {
            u32::MAX
        }
        fn t_min(&self) -> u64 {
            0
        }
        fn blocks(&self) -> &[Block] {
            &[]
        }
        fn cost(&self, _: usize) -> Result<u64> {
            unreachable!()
        }
        fn worker(&self) {}
        fn scan(&self, (): &mut (), _: usize, _: &mut BlockScan) -> Result<()> {
            unreachable!()
        }
    }
    let mut output = Vec::new();
    let options = BuildOptions {
        memory: 4096,
        ..BuildOptions::default()
    };
    let error = activity::build_from(&Empty, &mut output, &options).unwrap_err();
    assert!(error.to_string().contains("signal tables exceed"));
    assert!(output.is_empty());
}

struct GeneratorTrace {
    count: u64,
    dense: bool,
    cancel: Option<Arc<BuildControl>>,
}
impl Source for GeneratorTrace {
    type Worker = ();
    fn identity(&self) -> Identity {
        Trace::new().identity()
    }
    fn signal_count(&self) -> u32 {
        0
    }
    fn t_min(&self) -> u64 {
        0
    }
    fn blocks(&self) -> &[Block] {
        &[]
    }
    fn cost(&self, _: usize) -> Result<u64> {
        unreachable!()
    }
    fn worker(&self) {}
    fn scan(&self, (): &mut (), _: usize, _: &mut BlockScan) -> Result<()> {
        unreachable!()
    }
    fn generator_activity(
        &self,
        admit: &mut dyn FnMut(usize) -> Result<()>,
        visit: &mut dyn FnMut(u32, u64, u64) -> Result<()>,
    ) -> Result<()> {
        admit(128)?;
        for i in 0..self.count {
            if i == 50
                && let Some(control) = &self.cancel
            {
                control.cancel();
            }
            visit(7, i * 3, if self.dense { self.count * 3 } else { i * 3 })?;
        }
        Ok(())
    }
}

#[test]
fn generator_union_is_bounded_and_sparse_ranges_decode_across_chunks() {
    let dense = GeneratorTrace {
        count: 100_000,
        dense: true,
        cancel: None,
    };
    let mut bytes = Vec::new();
    activity::build_from(
        &dense,
        &mut bytes,
        &BuildOptions {
            memory: 4096,
            ..Default::default()
        },
    )
    .unwrap();
    let index = activity::Index::decode(&bytes, &dense.identity()).unwrap();
    assert!(bytes.len() < 1024);
    assert_eq!(index.classify_generators(299_999, 300_000), [7]);
    assert!(index.classify_generators(300_001, u64::MAX).is_empty());
    let sparse = GeneratorTrace {
        count: 50_000,
        dense: false,
        cancel: None,
    };
    bytes.clear();
    activity::build_from(&sparse, &mut bytes, &Default::default()).unwrap();
    let index = activity::Index::decode(&bytes, &sparse.identity()).unwrap();
    assert!(index.memory_bytes() < 2 << 20);
    for deny_memory in [true, false] {
        use std::{
            cell::Cell,
            future::Future,
            task::{Context, Poll, Waker},
        };
        let checkpoints = Cell::new(0);
        let identity = sparse.identity();
        let mut decode = std::pin::pin!(activity::Index::decode_with(
            &bytes,
            &identity,
            |used| if deny_memory && used > bytes.len() as u64 + 4096 {
                Err(Error::State("generator memory denied"))
            } else {
                Ok(())
            },
            || {
                checkpoints.set(checkpoints.get() + 1);
                std::future::ready(if !deny_memory && checkpoints.get() > 100 {
                    Err(Error::State("generator decode cancelled"))
                } else {
                    Ok(())
                })
            },
        ));
        assert!(matches!(
            decode
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(Err(_))
        ));
    }

    for time in 0..=sparse.count * 3 {
        assert_eq!(
            index.classify_generators(time, time),
            if time % 3 == 0 && time < sparse.count * 3 {
                vec![7]
            } else {
                vec![]
            }
        );
    }
    assert!(
        activity::build_from(
            &sparse,
            std::io::sink(),
            &BuildOptions {
                memory: 4096,
                ..Default::default()
            }
        )
        .is_err()
    );
    let control = Arc::new(BuildControl::default());
    let cancelled = GeneratorTrace {
        count: 100,
        dense: true,
        cancel: Some(control.clone()),
    };
    assert!(
        activity::build_from(
            &cancelled,
            std::io::sink(),
            &BuildOptions {
                control: Some(control),
                ..Default::default()
            }
        )
        .is_err()
    );
}
