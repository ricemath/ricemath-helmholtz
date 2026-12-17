#!/usr/bin/env bash
# Run the python tests the way tools/gate.sh does.
cd "$(dirname "$0")/.."
export PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1
export RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so"
export RICEMATH_HELMHOLTZ_RESULTS="$PWD/target/python/fixture_results.tsv"
exec python3 -m pytest -q -p no:cacheprovider python/tests "$@"
