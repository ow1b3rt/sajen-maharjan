"""Compile each kernel as a native unit-test executable."""
from pathlib import Path
import os
import subprocess

target = Path("target/kernel-tests")
target.mkdir(parents=True, exist_ok=True)
for source in sorted(Path("kernels").glob("*.rs")):
    subprocess.run(["rustfmt", "--edition", "2024", "--check", str(source)], check=True)
    binary = target / (source.stem + (".exe" if os.name == "nt" else ""))
    subprocess.run(["rustc", "--edition=2024", "--test", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary.resolve())], check=True)
