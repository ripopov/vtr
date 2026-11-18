//! Build and measure the GPU benchmark's activity sidecar on Linux.

use std::{
    env, fs,
    future::ready,
    io::{BufWriter, Write},
    path::PathBuf,
    pin::pin,
    task::{Context, Poll, Waker},
    time::Instant,
};

use vtr::{
    Reader,
    activity::{self, BuildOptions, Identity, Index},
};

// Use the same index budget for full captures and scaled runs.
const MEMORY: u64 = 4 << 30;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os().nth(1).ok_or("expected a trace path")?;
    let sidecar = PathBuf::from(&path).with_added_extension("index");
    let start = Instant::now();
    let reader = Reader::open(path)?;
    let pending =
        tempfile::NamedTempFile::new_in(sidecar.parent().ok_or("missing output directory")?)?;
    let mut output = BufWriter::new(pending.as_file());
    activity::build(
        &reader,
        &mut output,
        &BuildOptions {
            threads: 1,
            memory: MEMORY,
            ..Default::default()
        },
    )?;
    output.flush()?;
    drop(output);
    let seconds = start.elapsed().as_secs_f64();
    let status = fs::read_to_string("/proc/self/status")?;
    let peak_rss_kib: u64 = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))
        .and_then(|value| value.split_whitespace().next())
        .ok_or("missing process peak RSS")?
        .parse()?;

    let bytes = fs::read(pending.path())?;
    let identity = Identity::of(&reader)?;
    let mut decode = pin!(Index::decode_with(
        &bytes,
        &identity,
        |used| {
            if used > MEMORY {
                return Err(vtr::Error::Invalid(
                    "GPU index decode exceeds the memory budget".into(),
                ));
            }
            Ok(())
        },
        || ready(Ok(())),
    ));
    let Poll::Ready(index) = decode
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    else {
        return Err("unexpected asynchronous index checkpoint".into());
    };
    let index = index?;
    index.verify_source(&reader)?;
    let wave = reader
        .find_generator("gpu.cu0.simd0.wave0")
        .ok_or("missing GPU wave track")?;
    let younger = reader
        .find_generator("gpu.cu0.simd0.wave1")
        .ok_or("missing GPU wave track")?;
    if !index.classify_generators(0, 0).contains(&wave)
        || index.classify_generators(0, 0).contains(&younger)
        || !index.classify_generators(1, 1).contains(&younger)
    {
        return Err("incorrect GPU wave activity".into());
    }
    pending.persist_noclobber(sidecar)?;
    println!(
        "{}",
        serde_json::json!({
            "seconds": seconds, "peak_rss_kib": peak_rss_kib,
            "index_disk_bytes": bytes.len(), "index_memory_bytes": index.memory_bytes()
        })
    );
    Ok(())
}
