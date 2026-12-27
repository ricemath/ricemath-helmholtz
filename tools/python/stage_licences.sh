#!/bin/sh
# Copies the licence files of the repository root (LICENSE-MIT, LICENSE-APACHE, NOTICE) into python/,
# so that maturin puts them under <name>.dist-info/licenses/ in each wheel it builds.
# Run it from the repository root, before each `maturin build`. It stops when a root file is missing,
# because maturin gives no error for a licence file that is not there.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    echo "stage_licences: ERROR: $name is missing in the repository root" >&2
    exit 1
  fi
done
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$name" "python/$name"
done
echo "stage_licences: copied LICENSE-MIT, LICENSE-APACHE and NOTICE into python/"
