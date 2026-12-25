"""Check that every named bench, test and example of Cargo.toml is in the crates.io package.

Standard library only. Run as `python3 -I tools/check_package_files.py`. The packed list comes from
`cargo package --list --allow-dirty --offline`. The self-test takes the `benches/` lines out of a copy of
that list and requires the check to fail, so a missing `/benches/**` include line is caught.
"""

import subprocess
import sys
import tomllib
from pathlib import Path

KINDS = {"bench": "benches", "test": "tests", "example": "examples"}


def wanted_files(manifest):
    """Return (kind, name, path) for each named [[bench]], [[test]] and [[example]] entry."""
    table = tomllib.loads(manifest)
    found = []
    for kind, folder in KINDS.items():
        for entry in table.get(kind, []):
            name = entry.get("name")
            if not name:
                continue
            path = entry.get("path") or f"{folder}/{name}.rs"
            found.append((kind, name, path))
    return found


def missing_files(manifest, packed):
    """Return the entries whose file is not in the packed list."""
    packed_set = set(packed)
    return [(kind, name, path) for kind, name, path in wanted_files(manifest) if path not in packed_set]


def packed_list():
    result = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
    if result.returncode != 0:
        raise SystemExit(f"check_package_files: cargo package --list failed: {result.stderr.strip()}")
    return [line.strip() for line in result.stdout.splitlines() if line.strip()]


def self_test(manifest, packed):
    benches = [item for item in wanted_files(manifest) if item[0] == "bench"]
    if not benches:
        raise SystemExit("check_package_files: self-test needs a [[bench]] entry in Cargo.toml")
    without_benches = [path for path in packed if not path.startswith("benches/")]
    if not missing_files(manifest, without_benches):
        raise SystemExit("check_package_files: self-test failed: a list without benches/ passed the check")
    if missing_files(manifest, packed):
        raise SystemExit("check_package_files: self-test failed: the real package list is not complete")


def main():
    manifest = Path("Cargo.toml").read_text(encoding="utf-8")
    packed = packed_list()
    self_test(manifest, packed)
    missing = missing_files(manifest, packed)
    if missing:
        for kind, name, path in missing:
            print(f"check_package_files: {kind} '{name}' file {path} is not in the package", file=sys.stderr)
        raise SystemExit(1)
    print(f"check_package_files: {len(wanted_files(manifest))} named bench, test and example files are packed")


if __name__ == "__main__":
    main()
