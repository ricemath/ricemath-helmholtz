"""Run `cargo test` in the unpacked crate package, as a user gets it (standard library only).

Steps: package the crate, unpack the one .crate file in a new temporary folder outside the repository,
make a thin PATH (links to cargo, rustc, cc, gcc, ld, as and ar; python3, node and git are scripts that
print a message and end with 127), run `cargo test --offline` there with CARGO_TARGET_DIR set to
target/package-test, print the failed output, add the `test result: ok. N passed` numbers, and fail
when the sum is 0. The temporary folder is removed at the end.
"""

import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

CRATE = "ricemath-helmholtz"
LINKS = ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar")
BLOCKED = ("python3", "node", "git")


def fail(message):
    raise SystemExit(f"gate: ERROR: package test: {message}")


def find_crate(root):
    run = subprocess.run(
        ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"], capture_output=True, text=True, check=False
    )
    if run.returncode != 0:
        fail(f"cargo package failed: {run.stderr.strip()}")
    crates = glob.glob(str(root / "target" / "package" / f"{CRATE}-*.crate"))
    if len(crates) != 1:
        fail(f"expected exactly one .crate file, found {len(crates)}")
    return crates[0]


def unpack(crate, scratch):
    unpacked = scratch / "unpacked"
    unpacked.mkdir()
    with tarfile.open(crate, "r:gz") as tar:
        tar.extractall(unpacked, filter="data")
    folders = list(unpacked.iterdir())
    if len(folders) != 1:
        fail("the package must unpack to one folder")
    # Cargo compares file times with its last build: new times make it rebuild, so a test never
    # keeps the folder path of an earlier run (env!("CARGO_MANIFEST_DIR")) in target/package-test.
    for path in unpacked.rglob("*"):
        if path.is_file():
            os.utime(path)
    return folders[0]


def thin_path(scratch):
    thin = scratch / "bin"
    thin.mkdir()
    for name in LINKS:
        found = shutil.which(name)
        if found:
            (thin / name).symlink_to(found)
    for name in BLOCKED:
        path = thin / name
        path.write_text(f'#!/bin/sh\necho "{name}: not available in the package test" >&2\nexit 127\n', encoding="utf-8")
        path.chmod(0o755)
    return thin


def main():
    root = Path.cwd()
    crate = find_crate(root)
    scratch = Path(tempfile.mkdtemp(prefix="helmholtz-package-test-"))
    try:
        folder = unpack(crate, scratch)
        env = os.environ.copy()
        env["PATH"] = str(thin_path(scratch))
        env["CARGO_TARGET_DIR"] = str(root / "target" / "package-test")
        env.setdefault("HOME", str(scratch))
        test = subprocess.run(
            [shutil.which("cargo") or "cargo", "test", "--offline"],
            cwd=folder, env=env, capture_output=True, text=True, check=False,
        )
        output = test.stdout + test.stderr
        if test.returncode != 0:
            print(output)
            fail(f"cargo test failed with exit {test.returncode}")
        total = sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", output, re.MULTILINE))
        print(f"package test: {total} tests passed in the unpacked package")
        if total == 0:
            fail("no test ran in the unpacked package")
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
