#!/usr/bin/env bash
# Build and run the COBOL tests. Usage: cobol/tests/run.sh <dir of libricemath_helmholtz_capi> <results.tsv>
# cobc must be GnuCOBOL 3 or later; there is no skip when it is missing.
set -euo pipefail
LIBDIR=$(cd "$1" && pwd)
STREAM=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
HERE=$(cd "$(dirname "$0")/.." && pwd)
ROOT=$(cd "$HERE/.." && pwd)
command -v cobc >/dev/null 2>&1 || { echo "cobol: cobc is not installed" >&2; exit 1; }
case "$(cobc --version | head -n 1)" in
  *"GnuCOBOL) 3."* | *"GnuCOBOL) 4."* | *"GnuCOBOL) 5."*) ;;
  *) echo "cobol: cobc is not GnuCOBOL 3 or later" >&2; exit 1 ;;
esac
[ -f /usr/include/x86_64-linux-gnu/gmp.h ] && export CPATH="/usr/include/x86_64-linux-gnu${CPATH:+:$CPATH}"
OUT=$ROOT/target/cobol
mkdir -p "$OUT"
python3 -I "$ROOT/tools/cobol/gen_copybooks.py" --check
python3 -I "$ROOT/tools/cobol/make_cases.py" "$STREAM" "$OUT/cases.txt"
cobc -x -free -fstatic-call -I "$HERE/copybooks" -o "$OUT/replay" "$HERE/tests/replay.cob" -L "$LIBDIR" -lricemath_helmholtz_capi
LD_LIBRARY_PATH="$LIBDIR" COB_PRELOAD="$LIBDIR/libricemath_helmholtz_capi.so" "$OUT/replay" "$OUT/cases.txt" | tee "$OUT/replay.out"
grep -q '^COBOL REPLAY OK$' "$OUT/replay.out"
cobc -x -free -fstatic-call -I "$HERE/copybooks" -o "$OUT/water" "$HERE/tests/water.cob" -L "$LIBDIR" -lricemath_helmholtz_capi
LD_LIBRARY_PATH="$LIBDIR" COB_PRELOAD="$LIBDIR/libricemath_helmholtz_capi.so" RICEMATH_FIXTURES="$ROOT/tests/data" "$OUT/water" | tee "$OUT/water.out"
grep -q '^COBOL water: .* 0 failures$' "$OUT/water.out"
cobc -x -free -fstatic-call -I "$HERE/copybooks" -o "$OUT/mixture" "$HERE/tests/mixture.cob" -L "$LIBDIR" -lricemath_helmholtz_capi
LD_LIBRARY_PATH="$LIBDIR" COB_PRELOAD="$LIBDIR/libricemath_helmholtz_capi.so" RICEMATH_FIXTURES="$ROOT/tests/data" "$OUT/mixture" | tee "$OUT/mixture.out"
grep -q '^COBOL mixture: .* 0 failures$' "$OUT/mixture.out"
