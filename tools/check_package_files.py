"""Check that every named bench, test and example of Cargo.toml is in the crates.io package.

Standard library only. The packed list is the output of `cargo package --list --allow-dirty
--offline`, read from standard input. The self-test takes the `benches/` lines out of a copy of
that list and requires the check to fail, so a missing `/benches/**` include line is caught.
"""

import sys
import tomllib
from pathlib import Path

KINDS = {"bench": "benches", "test": "tests", "example": "examples"}


class PackageCheckError(Exception):
    """A named manifest target is missing from the package, or the check itself failed."""


def wanted_files(manifest: str) -> list[tuple[str, str, str]]:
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


def missing_files(manifest: str, packed: list[str]) -> list[tuple[str, str, str]]:
    """Return the entries whose file is not in the packed list."""
    packed_set = set(packed)
    return [
        (kind, name, path) for kind, name, path in wanted_files(manifest) if path not in packed_set
    ]


def self_test(manifest: str, packed: list[str]) -> None:
    """Require that removing the benches/ files makes the check fail, and the real list pass."""
    benches = [item for item in wanted_files(manifest) if item[0] == "bench"]
    if not benches:
        msg = "check_package_files: self-test needs a [[bench]] entry in Cargo.toml"
        raise PackageCheckError(msg)
    without_benches = [path for path in packed if not path.startswith("benches/")]
    if not missing_files(manifest, without_benches):
        msg = "check_package_files: self-test failed: a list without benches/ passed the check"
        raise PackageCheckError(msg)
    if missing_files(manifest, packed):
        msg = "check_package_files: self-test failed: the real package list is not complete"
        raise PackageCheckError(msg)


def main() -> None:
    """Run the self-test and then the check on the real package list."""
    manifest = Path("Cargo.toml").read_text(encoding="utf-8")
    packed = [line.strip() for line in sys.stdin if line.strip()]
    if not packed:
        msg = "check_package_files: no packed list on standard input"
        raise PackageCheckError(msg)
    self_test(manifest, packed)
    missing = missing_files(manifest, packed)
    if missing:
        for kind, name, path in missing:
            print(
                f"check_package_files: {kind} '{name}' file {path} is not in the package",
                file=sys.stderr,
            )
        raise SystemExit(1)
    count = len(wanted_files(manifest))
    print(f"check_package_files: {count} named bench, test and example files are packed")


if __name__ == "__main__":
    try:
        main()
    except PackageCheckError as error:
        print(error, file=sys.stderr)
        raise SystemExit(1) from error
