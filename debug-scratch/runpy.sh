#!/bin/sh
export PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so" RICEMATH_HELMHOLTZ_RESULTS="$PWD/target/python/fixture_results.tsv"
exec python3 -m pytest -q -p no:cacheprovider "$@"
