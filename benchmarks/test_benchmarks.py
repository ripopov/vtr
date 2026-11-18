"""Behavioral checks for the benchmark adapters and suite failure reporting."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
BINARY = HERE / ".build" / "benchmark"


@unittest.skipUnless(BINARY.exists(), "run build.py first")
class BenchmarkTests(unittest.TestCase):
    def test_all_formats_round_trip_and_answer_queries(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "suite"
            report = Path(directory) / "report.md"
            result = subprocess.run([sys.executable, str(HERE / "run.py"), "--scale-divisor", "1000",
                                     "--repeats", "1", "--output", str(out), "--report", str(report)],
                                    capture_output=True, text=True, timeout=30)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            data = json.loads((out / "raw.json").read_text())
            self.assertEqual(data["status"], "complete; all checks passed")
            self.assertEqual(report.read_text(), (out / "report.md").read_text())
            self.assertEqual(list((out / "traces").iterdir()), [])
            for profile in ("requests", "many-generators", "mixed"):
                matches = [d["count"] for d in data["oracles"][profile]["search-transaction"]]
                self.assertTrue(any(matches), profile)
                self.assertIn(0, matches, profile)

    def test_gpu_report_measures_capture_and_selected_track_loading(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "suite"
            report = Path(directory) / "report.md"
            subprocess.run([sys.executable, str(HERE / "run.py"), "--profiles", "gpu-trace",
                            "--scale-divisor", "1000", "--repeats", "1", "--keep-traces",
                            "--output", str(out), "--report", str(report)], check=True, timeout=30)
            trace, = (out / "traces").glob("*.vtr")
            write, index, read = json.loads((out / "raw.json").read_text())["measurements"]
            self.assertEqual([row["operation"] for row in (write, index, read)], ["write", "index", "read"])
            disk_size = Path(f"{trace}.index").stat().st_size
            self.assertGreater(disk_size, 0)
            self.assertEqual(index["index_disk_bytes"], disk_size)
            self.assertGreater(index["index_memory_bytes"], 0)
            size = trace.stat().st_size
            self.assertEqual(write["file_bytes"], size)
            rendered = report.read_text()
            self.assertIn(f"| Trace size (MiB) | {size / 2**20:.2f} |", rendered)
            self.assertIn(f"| Index size on disk (MiB) | {disk_size / 2**20:.3f} |", rendered)
            self.assertIn(f"| Decoded index in memory (MiB) | {index['index_memory_bytes'] / 2**20:.3f} |", rendered)
            for row, label in ((write, "Generator"), (index, "Index build"), (read, "Selected-track load")):
                self.assertGreater(row["seconds"], 0)
                self.assertGreater(row["peak_rss_kib"], 0)
                self.assertIn(f"| {label} time (ms) | {row['seconds'] * 1000:.2f} |", rendered)
                self.assertIn(f"| {label} peak RSS (MiB) | {row['peak_rss_kib'] / 1024:.2f} |", rendered)

    def test_resident_gpu_waves_keep_dispatch_slots_busy(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "suite"
            report = Path(directory) / "report.md"
            subprocess.run([sys.executable, str(HERE / "run.py"), "--profiles", "gpu-trace",
                            "--scale-divisor", "42", "--repeats", "1", "--output", str(out),
                            "--report", str(report)], check=True, capture_output=True, timeout=30)
            capture = json.loads((out / "raw.json").read_text())["measurements"][0]
            utilization = capture["dispatch_utilization_pct"]
            self.assertGreaterEqual(utilization, 98)
            self.assertLessEqual(utilization, 100)
            self.assertIn(f"| Dispatch utilization (%) | {utilization:.2f} |", report.read_text())

    def test_gpu_index_rejects_a_trace_missing_the_wave_track_before_publishing(self):
        with tempfile.TemporaryDirectory() as directory:
            trace = Path(directory) / "requests.vtr"
            subprocess.run([BINARY, "write", "vtr", "requests", trace, "1000"], check=True,
                           capture_output=True, timeout=10)
            result = subprocess.run([BINARY.with_name("gpu_activity_index"), trace],
                                    capture_output=True, text=True, timeout=10)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("missing GPU wave track", result.stderr)
            self.assertFalse(Path(f"{trace}.index").exists())

    def test_deadline_preserves_an_incomplete_report(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "suite"
            report = Path(directory) / "report.md"
            report.write_text("Previous successful report\n")
            result = subprocess.run([sys.executable, str(HERE / "run.py"), "--budget-seconds", "0.001",
                                     "--output", str(out), "--report", str(report)],
                                    capture_output=True, text=True, timeout=10)
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertEqual(json.loads((out / "raw.json").read_text())["status"], "INCOMPLETE")
            self.assertIn("**INCOMPLETE**", (out / "report.md").read_text())
            self.assertEqual(report.read_text(), "Previous successful report\n")

    def test_ftr_reader_rejects_truncated_chunks_and_missing_terminator(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "requests.ftr"
            command = [str(BINARY), "write", "ftr", "requests", str(path), "100"]
            subprocess.run(command, check=True, capture_output=True, text=True, timeout=10)
            data = path.read_bytes()
            for length in (1, len(data) // 2, len(data) - 1):
                with self.subTest(length=length):
                    path.write_bytes(data[:length])
                    command[1] = "read"
                    result = subprocess.run(command, capture_output=True, text=True, timeout=10)
                    self.assertEqual(result.returncode, 1, result.stderr)
                    self.assertIn("benchmark:", result.stderr)


if __name__ == "__main__":
    unittest.main()
