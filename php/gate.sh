#!/usr/bin/env bash
# Gate of the PHP package: generated files, syntax, tests and the examples of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the extension ffi is not loaded" >&2; exit 1; }

python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-helmholtz-capi
LIB="$PWD/target/release/libricemath_helmholtz_capi.so"
[ -f "$LIB" ] || { echo "PHP: $LIB was not built" >&2; exit 1; }
mkdir -p target/php
cargo run --offline --locked --release --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/php/fixture_results.tsv

while IFS= read -r file; do php -l "$file" >/dev/null; done < <(find php/src php/tests -name '*.php' | sort)

export RICEMATH_HELMHOLTZ_LIB="$LIB"
run() { php -d ffi.enable=1 -d error_reporting=-1 "$@"; }
run php/tests/coverage.php
run php/tests/errors.php
run php/tests/loader.php
run php/tests/replay.php target/php/fixture_results.tsv tests/data/uncertain_reference.tsv
run php/tests/page.php target/php
echo "PHP package tests passed"
