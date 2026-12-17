#!/usr/bin/env bash
# Build and test fortran/ against the release C library. Called by tools/gate.sh and usable alone:
#   RICEMATH_HELMHOLTZ_RESULTS=<stream> tools/fortran_test.sh
# Needs gfortran and fpm on PATH (or in $HOME/.local/rlang/bin) and target/release/libricemath_helmholtz_capi.a.
set -euo pipefail
export PATH="$PATH:$HOME/.local/rlang/bin"
root="$(cd "$(dirname "$0")/.." && pwd)"
lib="$root/target/release/libricemath_helmholtz_capi.a"
[ -f "$lib" ] || { echo "fortran_test: build the C library first: $lib is missing" >&2; exit 1; }
: "${RICEMATH_HELMHOLTZ_RESULTS:?fortran_test: RICEMATH_HELMHOLTZ_RESULTS must name the Rust result stream}"
cd "$root/fortran"
fpm test --flag "-std=f2008 -Wall -Wextra -Werror -fcheck=all" --link-flag "$lib -ldl -lpthread -lm"
