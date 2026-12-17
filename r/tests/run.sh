#!/usr/bin/env bash
# Builds and tests the R package against the C library in $1 (a folder holding libricemath_helmholtz_capi.so).
set -euo pipefail
PATH="$HOME/.local/rlang/bin:$PATH"
libdir=$(cd "$1" && pwd)
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/lib" "$work/src"
cp -r "$here" "$work/src/r"
mkdir -p "$work/src/capi"
cp -r "$here/../capi/include" "$work/src/capi/include"
rm -rf "$work/src/r/src/"*.o "$work/src/r/src/"*.so
export RICEMATH_HELMHOLTZ_LIBDIR="$libdir"
R CMD INSTALL --no-docs --library="$work/lib" "$work/src/r" >"$work/install.log" 2>&1 || { cat "$work/install.log"; exit 1; }
export R_LIBS="$work/lib"
(cd "$here/tests" && Rscript -e 'library(testthat); library(ricemathhelmholtz); r <- as.data.frame(test_dir("testthat", reporter = "summary", stop_on_failure = FALSE)); if (any(r$failed > 0 | r$error)) quit(status = 1)')
