#!/usr/bin/env bash
# Kotlin package gate: strict build, generator check, header coverage, replay, page and example.
# A missing kotlinc is the only reason for SKIPPED. Every other fault is an error.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { printf 'kotlin gate: ERROR: %s\n' "$*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlin_home=$(dirname "$(dirname "$(readlink -f "$(command -v kotlinc)")")")
stdlib="$kotlin_home/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_home/lib"

out=target/kotlin
lib="$PWD/target/release/libricemath_helmholtz_capi.so"
mkdir -p "$out/java" "$out/classes" "$out/test" "$out/example"

echo "== Kotlin: generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: C library and replay data"
cargo build --release --offline --locked -p ricemath-helmholtz-capi
[ -f "$lib" ] || fail "the C library was not built: $lib"
cargo run --offline --locked -j 2 --quiet -p ricemath-helmholtz-wasm --example fixture_results > "$out/fixture_results.tsv"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/mixture_reference.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o "$out/mixture-reference"
cc -std=c99 -Wall -Wextra -Werror -pedantic -DF32 -I capi/include java/src/test/c/mixture_reference.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o "$out/mixture-reference-f32"
"$out/mixture-reference" > "$out/mixture.tsv"
"$out/mixture-reference-f32" > "$out/mixture-f32.tsv"

echo "== Kotlin: strict compilation"
javac --release 22 -Xlint:all -Werror -d "$out/java" java/src/main/java/com/ricemath/helmholtz/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" kotlin/src/main/kotlin/com/ricemath/helmholtz/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/test" kotlin/src/test/kotlin/*.kt

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$lib" \
    -cp "$out/java:$out/classes:$stdlib:$out/test:${EXTRA_CP:-}" "$@"
}

echo "== Kotlin: tests"
run TestMainKt coverage
run TestMainKt errors
run TestMainKt replay "$out/fixture_results.tsv" tests/data/uncertain_reference.tsv "$out/mixture.tsv" "$out/mixture-f32.tsv"
run TestMainKt page

echo "== Kotlin: the examples of the page"
python3 -I - "$out/example" <<'PYDOC'
import re
import sys
from pathlib import Path

page = Path("kotlin/README.md").read_text(encoding="utf-8")
codes = re.findall(r"```kotlin\n(.*?)```", page, re.DOTALL)
texts = re.findall(r"```text\n(.*?)```", page, re.DOTALL)
assert len(codes) == 2 and len(texts) == 2, "the page needs two Kotlin examples with output"
folder = Path(sys.argv[1])
for index, (code, text) in enumerate(zip(codes, texts, strict=True)):
    (folder / f"Example{index}.kt").write_text(code, encoding="utf-8")
    (folder / f"Example{index}.expected").write_text(text, encoding="utf-8")
PYDOC
for index in 0 1; do
  rm -rf "$out/example/classes$index"
  kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes$index" "$out/example/Example$index.kt"
  EXTRA_CP="$out/example/classes$index" run Example${index}Kt > "$out/example/Example$index.actual"
  cmp "$out/example/Example$index.expected" "$out/example/Example$index.actual" || fail "the output of example $index differs from the page"
done
echo "Kotlin gate: all checks passed"
