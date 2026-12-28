#!/usr/bin/env bash
# Gate of the Visual Basic package: strict build, replay of the C# test data, and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
lib="$PWD/target/release/libricemath_helmholtz_capi.so"
mkdir -p target/vb target/vb/nosrc

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-helmholtz-capi

echo "Visual Basic: write the replay data of the C# tests"
cargo run --offline --locked --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/vb/fixture_results.tsv

echo "Visual Basic: restore without a package source and build with warnings as errors"
for project in vb/example/Example.vbproj vb/tests/RiceMath.Helmholtz.Vb.Tests.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$project" --no-restore -c Release -warnaserror
done

echo "Visual Basic: tests"
RICEMATH_HELMHOLTZ_LIB="$lib" dotnet target/vb/bin/RiceMath.Helmholtz.Vb.Tests/Release/net10.0/RiceMath.Helmholtz.Vb.Tests.dll target/vb/fixture_results.tsv

echo "Visual Basic: example of the page, run and compared with the page"
RICEMATH_HELMHOLTZ_LIB="$lib" dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example_output.txt
python3 -I - target/vb/example_output.txt <<'PY'
import sys
from pathlib import Path

page = Path("vb/README.md").read_text(encoding="utf-8")
code = Path("vb/example/Program.vb").read_text(encoding="utf-8")
output = Path(sys.argv[1]).read_text(encoding="utf-8")
assert "```vbnet\n" + code + "```" in page, "the page lacks the text of vb/example/Program.vb"
assert "```text\n" + output + "```" in page, "the page output differs from the output of the example:\n" + output
assert "<!-- package: in preparation -->" not in page.splitlines(), "the page is still marked in preparation"
print("page example and output: ok")
PY
echo "Visual Basic: gate passed"
