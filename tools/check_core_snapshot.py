"""Verify the immutable shared-number snapshot using only the standard library."""

import argparse
import hashlib
import shutil
import tempfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor/generated/num-core"


def manifest(folder: Path) -> dict[str, str]:
    """Read safe, unique SHA256 file entries from a regular SNAPSHOT file."""
    snapshot = folder / "SNAPSHOT"
    if snapshot.is_symlink() or not snapshot.is_file():
        msg = "SNAPSHOT: missing or linked file"
        raise ValueError(msg)
    entries = {}
    for line in snapshot.read_text(encoding="utf-8").splitlines():
        if not line.startswith("file "):
            continue
        fields = line.split()
        if len(fields) != 3:
            msg = f"SNAPSHOT: malformed entry {line}"
            raise ValueError(msg)
        _, digest, name = fields
        path = PurePosixPath(name)
        if (
            len(digest) != 64
            or any(c not in "0123456789abcdef" for c in digest)
            or path.is_absolute()
            or "\\" in name
            or ":" in name
            or ".." in path.parts
            or name != path.as_posix()
            or name in entries
            or name == "SNAPSHOT"
        ):
            msg = f"SNAPSHOT: invalid entry {name}"
            raise ValueError(msg)
        entries[name] = digest
    if not entries:
        msg = "SNAPSHOT: no file entries"
        raise ValueError(msg)
    return entries


def check(folder: Path) -> None:
    """Reject missing, extra, changed or linked snapshot files and directories."""
    if folder.is_symlink():
        msg = f"{folder}: linked folder"
        raise ValueError(msg)
    entries = manifest(folder)
    directories = {parent.as_posix() for name in entries for parent in PurePosixPath(name).parents}
    for path in folder.rglob("*"):
        name = path.relative_to(folder).as_posix()
        if path.is_symlink():
            msg = f"{name}: linked file or directory"
            raise ValueError(msg)
        if path.is_dir() and name in directories:
            continue
        if name != "SNAPSHOT" and name not in entries:
            msg = f"{name}: extra file or directory"
            raise ValueError(msg)
    for name, digest in entries.items():
        path = folder / name
        if not path.is_file():
            msg = f"{name}: missing file"
            raise ValueError(msg)
        if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            msg = f"{name}: changed file"
            raise ValueError(msg)


def self_test() -> None:
    """Exercise rejection cases on independent copies below target/."""
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="core-snapshot-", dir=target) as scratch:
        for case in ("changed", "missing", "extra", "linked", "linked-directory"):
            folder = Path(scratch) / case
            shutil.copytree(DEFAULT, folder)
            check(folder)
            path = folder / "src/measured.rs"
            if case == "changed":
                path.write_bytes(path.read_bytes() + b"\n")
            elif case == "missing":
                path.unlink()
            elif case == "extra":
                path = folder / "extra.txt"
                path.write_text("extra", encoding="utf-8")
            elif case == "linked":
                path.unlink()
                path.symlink_to(DEFAULT / "src/measured.rs")
            else:
                path = folder / "linked-src"
                path.symlink_to(DEFAULT / "src", target_is_directory=True)
            try:
                check(folder)
            except ValueError as error:
                if path.relative_to(folder).as_posix() not in str(error):
                    raise AssertionError(str(error)) from error
                print(f"self-test {case}: {error}")
            else:
                msg = f"self-test accepted {case} file"
                raise AssertionError(msg)


def main() -> int:
    """Run the snapshot check or its isolated self-test."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, nargs="?", default=DEFAULT)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    try:
        if args.self_test:
            self_test()
        else:
            check(args.folder)
    except (OSError, ValueError) as error:
        print(f"core snapshot: {error}")
        return 1
    print("core snapshot: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
