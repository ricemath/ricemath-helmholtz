#!/usr/bin/env bash
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# Installs the source package in a new virtual environment outside the repository, with no built C
# library, and runs the replay test on it.
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
sdist_dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$results" ] || { echo "sdist check: no results file $results" >&2; exit 1; }
archives=("$sdist_dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] && [ -f "${archives[0]}" ] || {
  echo "sdist check: need exactly one .tar.gz in $sdist_dir" >&2
  exit 1
}
archive=${archives[0]}

work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
# The folder was made by mktemp above; Python removes it on exit.
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_HELMHOLTZ_LIB PYTHONPATH

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install -q --no-deps --no-build-isolation "$archive"
else
  # maturin is a program only: build the wheel from the unpacked archive and install that.
  mkdir "$work/unpacked" "$work/wheelhouse"
  tar -xzf "$archive" -C "$work/unpacked"
  (cd "$work/unpacked"/*/ && maturin build --release --offline --out "$work/wheelhouse")
  "$py" -m pip install -q --no-deps --no-index "$work"/wheelhouse/*.whl
fi

# Run from outside the repository, so that the installed package is the one that is imported.
mkdir "$work/run"
cd "$work/run"
"$py" - <<'PY'
import importlib.util
import pathlib

import pyrmathhelmholtz
from pyrmathhelmholtz import _native

package = pathlib.Path(pyrmathhelmholtz.__file__).resolve().parent
assert not (package / "_lib").exists(), f"the install holds {package / '_lib'}"
origin = pathlib.Path(importlib.util.find_spec("pyrmathhelmholtz._native_pyo3").origin).resolve()
loaded = pathlib.Path(_native.LIB._name).resolve()
assert loaded == origin, (loaded, origin)
print("sdist check: the C functions load from", origin.name)
PY

RICEMATH_HELMHOLTZ_RESULTS="$results" RICEMATH_HELMHOLTZ_REQUIRE_PYO3=1 \
  "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
echo "sdist check: ok"
