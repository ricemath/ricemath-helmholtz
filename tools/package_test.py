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

CRATE = "ricemath-helmholtz"
LINKS = ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar")
BLOCKED = ("python3", "node", "git")


def fail(message):
    raise SystemExit(f"gate: ERROR: package test: {message}")


def main():
    root = os.getcwd()
    run = subprocess.run(
        ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"], capture_output=True, text=True, check=False
    )
    if run.returncode != 0:
        fail(f"cargo package failed: {run.stderr.strip()}")
    crates = glob.glob(os.path.join(root, "target", "package", f"{CRATE}-*.crate"))
    if len(crates) != 1:
        fail(f"expected exactly one .crate file, found {len(crates)}")
    scratch = tempfile.mkdtemp(prefix="helmholtz-package-test-")
    try:
        unpacked = os.path.join(scratch, "unpacked")
        os.mkdir(unpacked)
        with tarfile.open(crates[0], "r:gz") as tar:
            tar.extractall(unpacked, filter="data")
        folders = [os.path.join(unpacked, name) for name in os.listdir(unpacked)]
        if len(folders) != 1:
            fail("the package must unpack to one folder")
        # Cargo compares file times with its last build: new times make it rebuild, so a test never
        # keeps the folder path of an earlier run (env!("CARGO_MANIFEST_DIR")) in target/package-test.
        for here, _, names in os.walk(unpacked):
            for name in names:
                os.utime(os.path.join(here, name))
        thin = os.path.join(scratch, "bin")
        os.mkdir(thin)
        for name in LINKS:
            found = shutil.which(name)
            if found:
                os.symlink(found, os.path.join(thin, name))
        for name in BLOCKED:
            path = os.path.join(thin, name)
            with open(path, "w", encoding="utf-8") as handle:
                handle.write(f'#!/bin/sh\necho "{name}: not available in the package test" >&2\nexit 127\n')
            os.chmod(path, 0o755)
        env = dict(os.environ)
        env["PATH"] = thin
        env["CARGO_TARGET_DIR"] = os.path.join(root, "target", "package-test")
        env.setdefault("HOME", os.environ.get("HOME", scratch))
        test = subprocess.run(
            [shutil.which("cargo") or "cargo", "test", "--offline"],
            cwd=folders[0], env=env, capture_output=True, text=True, check=False,
        )
        output = test.stdout + test.stderr
        if test.returncode != 0:
            print(output)
            fail(f"cargo test failed with exit {test.returncode}")
        total = sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", output, re.M))
        print(f"package test: {total} tests passed in the unpacked package")
        if total == 0:
            fail("no test ran in the unpacked package")
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
