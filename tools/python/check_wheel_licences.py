"""Checks that each wheel in a folder holds the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

A wheel holds its licence files under <name>.dist-info/licenses/.
Each of LICENSE-MIT, LICENSE-APACHE and NOTICE must be there, once,
and equal to the root file. Line ends are compared as LF, because
Windows can change them. The script uses the standard library only.
It exits 1 at the end when a wheel lacks a file or holds a different
copy, and it exits 1 when the folder has no wheel.
"""

import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def as_lf(data: bytes) -> bytes:
    """Return the bytes with Windows line ends (CR LF) made into LF."""
    return data.replace(b"\r\n", b"\n")


def licence_members(names: list[str], name: str) -> list[str]:
    """Return the members that are the file `name` under <x>.dist-info/licenses/."""
    found = []
    for member in names:
        parts = member.split("/")
        if len(parts) < 3:
            continue
        if parts[-1] == name and parts[-2] == "licenses" and parts[-3].endswith(".dist-info"):
            found.append(member)
    return found


def wheel_errors(wheel_path: Path) -> list[str]:
    """Return the problems of one wheel; an empty list means it holds the root licence files."""
    errors = []
    with zipfile.ZipFile(wheel_path) as wheel:
        names = wheel.namelist()
        for name in LICENCE_FILES:
            members = licence_members(names, name)
            if len(members) != 1:
                errors.append(
                    f"{wheel_path.name}: holds {len(members)} copies of {name} "
                    "under .dist-info/licenses/, expected one"
                )
                continue
            if as_lf(wheel.read(members[0])) != as_lf((ROOT / name).read_bytes()):
                errors.append(f"{wheel_path.name}: {members[0]} differs from the root {name}")
    return errors


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]; return the exit status."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: ERROR: no .whl file in {folder}", file=sys.stderr)
        return 1
    errors = []
    for wheel_path in wheels:
        errors.extend(wheel_errors(wheel_path))
    if errors:
        for error in errors:
            print(f"check_wheel_licences: ERROR: {error}", file=sys.stderr)
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) hold the root licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
