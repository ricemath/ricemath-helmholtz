#!/usr/bin/env bash
# Gate of the Swift package: check the generator, build the C library, test, run the example.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "Swift gate failed: $*" >&2; exit 1; }

echo "== Swift: generator check"
python3 -I tools/gen_swift.py --check

echo "== Swift: C library"
cargo build --release --offline --locked -p ricemath-helmholtz-capi
lib="$PWD/target/release/libricemath_helmholtz_capi.so"
[ -f "$lib" ] || fail "the C library was not built"

echo "== Swift: replay data"
mkdir -p target/swift
cargo run --offline --locked --release --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/swift/fixture_results.tsv
[ -s target/swift/fixture_results.tsv ] || fail "the replay data is empty"

link=(-Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")
echo "== Swift: test"
set +e
RICEMATH_FIXTURE_RESULTS="$PWD/target/swift/fixture_results.tsv" \
  swift test --package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors \
  "${link[@]}" > target/swift/test.log 2>&1
status=$?
set -e
cat target/swift/test.log
[ "$status" -eq 0 ] || fail "swift test exited with $status"
if grep -E "(warning|error):" target/swift/test.log; then fail "the build has a warning or an error"; fi
executed=$(grep -E "Executed [0-9]+ tests?, with 0 failures" target/swift/test.log | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')
[ -n "$executed" ] && [ "$executed" -gt 0 ] || fail "no XCTest test was executed"
if grep -qi "skipped" target/swift/test.log; then fail "a test was skipped"; fi
echo "Swift tests executed: $executed"

echo "== Swift: example"
swift build --package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors \
  "${link[@]}" --product RiceMathHelmholtzExample
target/swift/debug/RiceMathHelmholtzExample > target/swift/example.txt
python3 -I - <<'PY'
from pathlib import Path

page = Path("swift/README.md").read_text()
out = Path("target/swift/example.txt").read_text()
source = Path("swift/Sources/RiceMathHelmholtzExample/main.swift").read_text()
assert "```swift\n" + source + "```" in page, "the example code is not on the page"
assert "```text\n" + out + "```" in page, "the example output is not on the page"
PY
echo "Swift gate: ok"
