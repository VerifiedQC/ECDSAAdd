#!/usr/bin/env python3
"""Run synthetic audit witnesses against the unmodified pinned Rust tracker.

These are NOT counterexamples to the full Almond point-addition circuit.
No full circuit is generated and no benchmark submission is performed.
"""
import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess
import tempfile

PIN = "3fde85575cd48d46347f3e5fec7beab8943a4513"
SOURCE_SHA256 = "d924fc936fc231b0f24271ed67fefd2e65af969eef1280c335c60405a2dd581f"

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate_root", type=Path)
    parser.add_argument("--rustc", default=shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc"))
    args = parser.parse_args()
    source = args.candidate_root / "src/point_add/layer629p.rs"
    content = source.read_bytes()
    if hashlib.sha256(content).hexdigest() != SOURCE_SHA256:
        raise SystemExit("Candidate tracker differs from the audited source at " + PIN)
    tests = Path(__file__).with_name("tracker_tests.rs").read_bytes()
    with tempfile.TemporaryDirectory(prefix="almond-tracker-") as directory:
        tmp = Path(directory)
        (tmp / "layer629p.rs").write_bytes(content + tests)
        # Stubs link the unused full-stream path. Neither is exercised by these tests.
        (tmp / "main.rs").write_text('const TAIL: usize = 96;\n'
            'fn nonce_row(_: usize, _: u64) -> [u16; 4] { panic!("full stream excluded") }\n'
            'mod layer629p;\n')
        subprocess.run([args.rustc, "--test", str(tmp / "main.rs"), "-o", str(tmp / "probe")], check=True)
        subprocess.run([str(tmp / "probe"), "--nocapture"], check=True)

if __name__ == "__main__":
    main()
