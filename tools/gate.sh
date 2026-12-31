#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
if [ -d /usr/share/gpr ]; then
  export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
fi
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export XDG_CACHE_HOME="$PWD/target/gate-cache"
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed active_rustc toolchain_root other other_rustc name
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) return 0 ;;
  esac
  # The channel named in rust-toolchain.toml can be a second copy of the same
  # rustc whose lib/rustlib lacks a target that the versioned toolchain has.
  if [ -z "${RUSTUP_TOOLCHAIN:-}" ]; then
    active_rustc=$(rustc --version 2>/dev/null || true)
    toolchain_root="${HOME}/.rustup/toolchains"
    if [ -n "$active_rustc" ] && [ -d "$toolchain_root" ]; then
      for other in "$toolchain_root"/*; do
        [ -d "$other/lib/rustlib/$1" ] || continue
        [ -x "$other/bin/rustc" ] || continue
        other_rustc=$("$other/bin/rustc" --version 2>/dev/null || true)
        [ "$other_rustc" = "$active_rustc" ] || continue
        name=${other##*/}
        RUSTUP_TOOLCHAIN=$name
        export RUSTUP_TOOLCHAIN
        installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
        case $'\n'"$installed"$'\n' in
          *$'\n'"$1"$'\n'*) return 0 ;;
        esac
        unset RUSTUP_TOOLCHAIN
      done
    fi
  fi
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in R Rscript c++ cargo dotnet java javac javadoc jar cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style maturin mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc qemu-aarch64 aarch64-linux-gnu-gcc gnat gprbuild gnatformat gnatcheck gnatprove gprls; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
  require_target "$target"
done
gprls -s -P aunit >/dev/null 2>&1 || fail "required Ada library AUnit is missing"
perl -MFFI::Platypus -e1 2>/dev/null || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 2>/dev/null || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is missing"
Rscript -e "library(testthat)" >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import setuptools, wheel' 2>/dev/null || fail "required Python modules setuptools and wheel are missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
for tool in eslint prettier; do require_tool "$tool"; done
for module in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$module" ] || fail "required JavaScript module $module is missing"
done

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "no scratch, build or object file is tracked"
# Scratch and build leftovers must not enter the repository. In a git checkout the file
# list is git ls-files; in a copy without git it is the files on disk, without target/.
SCRATCH_PATTERN='(^|/)[^/]*\.orig$|(^|/)[^/]*\.tmp$|(^|/)\.grok-write-|(^|/)\.scratch[^/]*/|^perl/blib/|^perl/pm_to_blib|^perl/MYMETA\.|^python/build/|(^|/)obj/|\.(o|so|a|dll|exe|class|pyc)$'
if [ -e .git ] && command -v git >/dev/null 2>&1; then
  tracked_list=$(git ls-files)
else
  tracked_list=$(find . -type f -not -path './target/*' -not -path './.git/*' | sed 's|^\./||')
fi
scratch_hits=$(printf '%s\n' "$tracked_list" | grep -E "$SCRATCH_PATTERN" || true)
if [ -n "$scratch_hits" ]; then
  printf '%s\n' "$scratch_hits" >&2
  fail "scratch, build or object files are tracked; git rm them and keep the pattern in .gitignore"
fi

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "NOTICE holds the licence texts of the compiled-in crates; npm and C packages carry it"
python3 -I tools/third_party_notices.py --check || fail "NOTICE is old"
python3 -I tools/third_party_notices.py --check-packages || fail "a package lacks NOTICE"

step "workflow actions are pinned by full commit hash"
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses: ]]; then
      [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40}[[:space:]]+[#][[:space:]][^[:space:]].*$ ]] || fail "workflow action must be pinned by full commit hash: $workflow: $line"
    fi
  done < "$workflow"
done

step "workflows name no retired macOS runner (macos-13, macos-14)"
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  if grep -n -E 'macos-1[34]' "$workflow"; then
    fail "retired macOS runner in $workflow: use macos-15-intel (x86_64) or macos-15 (arm64)"
  fi
done

step "wheels workflow: py-v* trigger, publish job, pinned trusted publishing"
python3 -I - .github/workflows/wheels.yml <<'PY_WORKFLOW'
import re
import sys
from pathlib import Path


def fail(message):
    raise SystemExit(f"gate: ERROR: wheels workflow: {message}")


path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
lines = text.splitlines()
if not re.search(r'^\s*tags:\s*\[\s*"py-v\*"\s*\]\s*$', text, re.MULTILINE):
    fail("the push trigger must be the tag pattern py-v*")
if re.search(r'''["']?v\*["']?''', text.replace("py-v*", "")):
    fail("a v* tag trigger must not be present")
if not re.search(r"^  workflow_dispatch:\s*$", text, re.MULTILINE):
    fail("workflow_dispatch trigger is missing")
jobs = {}
current = None
in_jobs = False
for line in lines:
    if re.match(r"^[A-Za-z_][A-Za-z0-9_-]*:", line):
        in_jobs = line.strip() == "jobs:"
        current = None
        continue
    if not in_jobs:
        continue
    match = re.fullmatch(r"  ([A-Za-z0-9_-]+):\s*", line)
    if match:
        current = match.group(1)
        jobs[current] = []
    elif current is not None:
        jobs[current].append(line)
if "publish" not in jobs:
    fail("job publish is missing")
publish = "\n".join(jobs["publish"])
# A job whose artifacts are all named extra- feeds no file to publish, so publish need not wait for it.
build_jobs = [
    name
    for name in jobs
    if name != "publish"
    and not (
        re.search(r"^\s+name: extra-", "\n".join(jobs[name]), re.MULTILINE)
        and not re.search(r"^\s+name: wheels-", "\n".join(jobs[name]), re.MULTILINE)
    )
]
for name in ("sdist", "freethreaded"):
    body = "\n".join(jobs.get(name, []))
    if not re.search(r"^\s+name: extra-", body, re.MULTILINE):
        fail(f"job {name} is missing or its artifacts are not named extra-")
if not build_jobs:
    fail("no build job")
needs = re.search(r"^    needs:\s*(.+)$", publish, re.MULTILINE)
if not needs or any(name not in needs.group(1) for name in build_jobs):
    fail("job publish must need the build jobs")
if "startsWith(github.ref, 'refs/tags/py-v')" not in publish:
    fail("job publish must run only on a py-v tag")
if not re.search(r"^      name: pypi\s*$", publish, re.MULTILINE):
    fail("job publish must use environment pypi")
if "url: https://pypi.org/p/pyrmathhelmholtz" not in publish:
    fail("the environment url must name pyrmathhelmholtz")
if not re.search(r"^      id-token: write\s*$", publish, re.MULTILINE):
    fail("job publish must have id-token: write")
if len(re.findall(r"id-token:\s*write", text)) != 1:
    fail("only the publish job may have id-token: write")
for required in ("python/pyproject.toml", "pyproject.toml", "pyrmathhelmholtz-", "packages-dir: dist",
                 "pypa/gh-action-pypi-publish@", "pattern: wheels-*", "merge-multiple: true"):
    if required not in publish:
        fail(f"job publish lacks {required!r}")
if "does not match tag" not in publish:
    fail("job publish must check the version against the tag")
for line in lines:
    if re.match(r"^\s*(-\s*)?uses:", line) and "@" not in line:
        fail(f"unpinned action: {line}")
print("wheels workflow: trigger, publish job, pins and id-token scope are as required")
PY_WORKFLOW

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: release metadata: {message}")


citation = Path("CITATION.cff").read_text(encoding="utf-8")
# Read the seed's scalar fields without a third-party YAML dependency.
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r"(\s*(?:-\s+)?)([\w-]+):\s*(.*?)\s*", line)
    if match:
        indent, key, value = match.groups()
        if key in {"orcid", "doi", "date-released"}:
            require(value == '""', f"CITATION.cff {key} must be absent or an empty string")
        if not indent:
            require(key not in fields, f"duplicate CITATION.cff field {key}")
            fields[key] = value
require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff license must be MIT OR Apache-2.0")
title = fields.get("title", "")
if title.startswith('"'):
    title = json.loads(title)
elif title.startswith("'") and title.endswith("'"):
    title = title[1:-1].replace("''", "'")
require(isinstance(title, str) and bool(title), "CITATION.cff must have a title")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, "release titles must match")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f".zenodo.json {key} must be an empty string")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json must have creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", "each creator orcid must be an empty string")
PY_RELEASE

step "versions: python/pyproject.toml equals the root Cargo.toml"
python3 -I - <<'PY_VERSIONS'
import tomllib
from pathlib import Path

crate = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
python = tomllib.loads(Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
if python != crate:
    raise SystemExit(f"gate: ERROR: python/pyproject.toml version {python} differs from Cargo.toml version {crate}")
print(f"versions: python/pyproject.toml and Cargo.toml both state {crate}")
PY_VERSIONS

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

LIMIT = 5_000_000
TOP = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
    "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
}
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Extra paths of the Cargo.toml include list: files that tests/doc_examples.rs reads or links.
EXTRA = (
    "PLAN.md", "spec/", "docs/metadata.toml", "docs/validation-report.json", "docs/guide/",
    "docs/c-api.md", "docs/excel.md", "docs/excel-xll.md", "docs/go.md", "docs/matlab.md",
    "docs/perl.md", "docs/python.md", "docs/wasm.md",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def fail(message):
    raise SystemExit(f"gate: ERROR: crates.io package: {message}")


def allowed(path):
    if path in TOP or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"], capture_output=True, text=True, check=False
)
if result.returncode != 0:
    fail(f"cargo package --list failed with exit {result.returncode}: {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = Path(archive).stat().st_size
finally:
    Path(archive).unlink()
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY_PACKAGE

step "crates.io package: every named bench, test and example is packed (standard-library check)"
mkdir -p target
cargo package --list --allow-dirty --offline > target/package-list.txt || fail "cargo package --list failed"
python3 -I tools/check_package_files.py < target/package-list.txt

step "crates.io package: the unpacked package passes its own tests with no python3, node or git"
pt_repo="$PWD"
pt_scratch="$(mktemp -d "${TMPDIR:-/tmp}/helmholtz-package-test-XXXXXX")"
cargo package --no-verify --allow-dirty --offline --config "patch.crates-io.ricemath-core.path='$pt_repo/vendor/generated/num-core'" || { rm -rf "$pt_scratch"; fail "cargo package failed"; }
pt_crates=(target/package/ricemath-helmholtz-*.crate)
if [ "${#pt_crates[@]}" -ne 1 ] || [ ! -f "${pt_crates[0]}" ]; then rm -rf "$pt_scratch"; fail "expected exactly one .crate file"; fi
mkdir -p "$pt_scratch/unpacked" "$pt_scratch/bin"
tar -xzf "${pt_crates[0]}" -C "$pt_scratch/unpacked"
# New file times make cargo rebuild, so no test keeps a folder path of an earlier run.
find "$pt_scratch/unpacked" -type f -exec touch {} +
for pt_name in cargo rustc cc gcc ld as ar; do
    pt_found="$(command -v "$pt_name" || true)"
    if [ -n "$pt_found" ]; then ln -s "$pt_found" "$pt_scratch/bin/$pt_name"; fi
done
for pt_name in python3 node git; do
    printf '#!/bin/sh\necho "%s: not available in the package test" >&2\nexit 127\n' "$pt_name" > "$pt_scratch/bin/$pt_name"
    chmod 755 "$pt_scratch/bin/$pt_name"
done
pt_cargo="$(command -v cargo)"
pt_home="${HOME:-$pt_scratch}"
pt_status=0
(cd "$pt_scratch"/unpacked/ricemath-helmholtz-* && HOME="$pt_home" PATH="$pt_scratch/bin" CARGO_TARGET_DIR="$pt_repo/target/package-test" "$pt_cargo" test --offline --config "patch.crates-io.ricemath-core.path='$pt_repo/vendor/generated/num-core'") > "$pt_scratch/out.txt" 2>&1 || pt_status=$?
if [ "$pt_status" -ne 0 ]; then cat "$pt_scratch/out.txt"; rm -rf "$pt_scratch"; fail "cargo test failed in the unpacked package (exit $pt_status)"; fi
pt_total=0
while IFS= read -r pt_line; do
    pt_n="${pt_line#test result: ok. }"
    pt_n="${pt_n%% passed*}"
    pt_total=$((pt_total + pt_n))
done < <(grep -E '^test result: ok\. [0-9]+ passed' "$pt_scratch/out.txt" || true)
rm -rf "$pt_scratch"
echo "package test: $pt_total tests passed in the unpacked package"
if [ "$pt_total" -eq 0 ]; then fail "no test ran in the unpacked package"; fi

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register: each public function shows its sources and its method (standard-library check)"
python3 -I tools/bibliography.py --check

step "workflow action pins are 40-character shas, none is the known-bad pypi pin (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "workflow before-script-linux: cd only inside a subshell; mkdir folder has a chmod (standard-library check)"
python3 -I tools/check_linux_before_script.py --self-test
python3 -I tools/check_linux_before_script.py

step "npm workflow: publish only on tag npm-v* in environment npm; manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "user pages: shared words, public functions and language links"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -z "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then
  echo "SKIPPED: no wasm JavaScript files for TypeScript checking"
else
  tsc -p tools/lint/tsconfig.lint.json
fi
step "Python: package name prefix is pyrmath"
# The old prefix is written in two parts so this gate file does not name it; matching is case-sensitive.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed measurements"
cargo test --offline --locked $J --example validation_report
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "simd feature: clippy and tests (AVX2 kernels when the processor has AVX2)"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
cargo clippy --offline --locked $J --no-default-features --features simd -- -D warnings

step "simd feature: ARM64 (NEON) clippy and batch tests under qemu-aarch64"
cargo clippy --offline --locked $J --all-targets --features simd --target aarch64-unknown-linux-gnu -- -D warnings
cargo test --offline --locked $J --features simd --target aarch64-unknown-linux-gnu \
  --config 'target.aarch64-unknown-linux-gnu.linker="aarch64-linux-gnu-gcc"' \
  --config 'target.aarch64-unknown-linux-gnu.runner=["qemu-aarch64","-L","/usr/aarch64-linux-gnu"]' \
  --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-helmholtz-capi
mkdir -p target/capi

step "Water: C and Java documented examples"
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include capi/examples/water.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o target/water-example
python3 - <<'PYDOC'
from pathlib import Path
import subprocess
output = subprocess.check_output(["target/water-example"], text=True)
assert "```text\n" + output + "```" in Path("docs/c-api.md").read_text()
PYDOC

step "C uncertainty header: layouts, both include orders, C and C++ syntax, propagate call"
for lang in "c -std=c99" "c++ -std=c++11"; do
  echo '#include "ricemath_helmholtz_uncertain.h"
#include "../tests/other_measured.h"' | cc -x $lang -Wall -Wextra -Werror -pedantic -Icapi/include -fsyntax-only -
  echo '#include "../tests/other_measured.h"
#include "ricemath_helmholtz_uncertain.h"' | cc -x $lang -Wall -Wextra -Werror -pedantic -Icapi/include -fsyntax-only -
done
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include capi/tests/uncertain.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o target/uncertain-c
target/uncertain-c
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include capi/tests/uncertain_order.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o target/uncertain-order-c
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include capi/tests/uncertain_measured.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o target/uncertain-measured-c
target/uncertain-measured-c
target/uncertain-order-c

step "Java: strict compilation, header coverage and fixture replay"
mkdir -p target/java target/java-doc
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/helmholtz/*.java java/src/test/java/*.java
cargo run --offline --locked $J --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$PWD/target/release/libricemath_helmholtz_capi.so" -cp target/java BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$PWD/target/release/libricemath_helmholtz_capi.so" -cp target/java WaterTest
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$PWD/target/release/libricemath_helmholtz_capi.so" -cp target/java RecordsTest
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$PWD/target/release/libricemath_helmholtz_capi.so" -cp target/java PropagationTest
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$PWD/target/release/libricemath_helmholtz_capi.so" -cp target/java ReferenceReplayTest tests/data/uncertain_reference.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$PWD/target/release/libricemath_helmholtz_capi.so" -cp target/java UncertainExample > target/java/uncertain-example.txt
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$PWD/target/release/libricemath_helmholtz_capi.so" -cp target/java WaterExample > target/java/water-example.txt
python3 - <<'PYDOC'
from pathlib import Path
output = Path("target/java/water-example.txt").read_text()
assert "```text\n" + output + "```" in Path("java/README.md").read_text()
uncertain = Path("target/java/uncertain-example.txt").read_text()
assert "```text\n" + uncertain + "```" in Path("java/README.md").read_text()
assert Path("java/src/test/java/UncertainExample.java").read_text() in Path("java/README.md").read_text()
PYDOC
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$PWD/target/release/libricemath_helmholtz_capi.so" -cp target/java ReplayTest target/java/fixture_results.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/mixture_reference.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o target/java/mixture-reference
cc -std=c99 -Wall -Wextra -Werror -pedantic -DF32 -I capi/include java/src/test/c/mixture_reference.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o target/java/mixture-reference-f32
target/java/mixture-reference > target/java/mixture.tsv
target/java/mixture-reference-f32 > target/java/mixture-f32.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.helmholtz.lib="$PWD/target/release/libricemath_helmholtz_capi.so" -cp target/java MixtureTest target/java/mixture.tsv target/java/mixture-f32.tsv
java --enable-native-access=ALL-UNNAMED -cp target/java LoaderTest "$PWD/target/release/libricemath_helmholtz_capi.so"
java --enable-native-access=ALL-UNNAMED -cp target/java DocumentationTest "$PWD/target/release/libricemath_helmholtz_capi.so"
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java-doc java/src/main/java/com/ricemath/helmholtz/*.java

step "C#: strict build, format, header coverage and fixture replay"
mkdir -p target/csharp
dotnet restore csharp/tests/Tests.csproj
dotnet build csharp/tests/Tests.csproj --no-restore -c Release -warnaserror -o target/csharp/out
dotnet format csharp/tests/Tests.csproj --verify-no-changes --no-restore
cargo run --offline --locked $J --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/csharp/fixture_results.tsv
RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so" dotnet target/csharp/out/Tests.dll target/csharp/fixture_results.tsv

step "C#: NuGet package for this platform, metadata and replay from the local folder"
cs_version=$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["version"])')
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) cs_rid=linux-x64 ;;
  Linux-aarch64) cs_rid=linux-arm64 ;;
  *) fail "the C# package step has no runtime identifier for this system" ;;
esac
rm -rf target/csharp/native target/csharp/pack target/csharp/packages target/csharp/package-out
mkdir -p "target/csharp/native/$cs_rid/native" target/csharp/pack
cp target/release/libricemath_helmholtz_capi.so "target/csharp/native/$cs_rid/native/"
dotnet pack csharp/src/RiceMath.Helmholtz.csproj -c Release -warnaserror -o target/csharp/pack
python3 - "$cs_version" "$cs_rid" <<'PY'
import sys
import zipfile
import xml.etree.ElementTree as ET
version, rid = sys.argv[1:3]
package = zipfile.ZipFile(f"target/csharp/pack/RiceMath.Helmholtz.{version}.nupkg")
names = package.namelist()
nuspec = ET.fromstring(package.read("RiceMath.Helmholtz.nuspec"))
meta = {child.tag.split("}")[1]: child for child in nuspec.find("{*}metadata")}
assert meta["id"].text == "RiceMath.Helmholtz"
assert meta["version"].text == version, "package version differs from Cargo.toml"
assert meta["license"].text == "MIT OR Apache-2.0"
assert meta["readme"].text == "README.md" and "README.md" in names
assert meta["repository"].get("url"), "no repository url"
assert meta["projectUrl"].text.rstrip("/") == "https://ricemath.com"
assert "dependencies" not in meta or not [d for g in meta["dependencies"] for d in g], "package has a dependency"
assert f"runtimes/{rid}/native/libricemath_helmholtz_capi.so" in names, "no native library in the package"
PY
dotnet restore csharp/package-tests/PackageTests.csproj -p:PackageUnderTest="$cs_version"
dotnet build csharp/package-tests/PackageTests.csproj --no-restore -c Release -warnaserror -p:PackageUnderTest="$cs_version" -o target/csharp/package-out
env -u RICEMATH_HELMHOLTZ_LIB dotnet target/csharp/package-out/PackageTests.dll target/csharp/fixture_results.tsv

step "Java: Maven metadata and bundled jar replay without library overrides"
java -cp target/java PackagingTest
java_arch=$(uname -m)
case "$java_arch" in amd64) java_arch=x86_64 ;; arm64) java_arch=aarch64 ;; esac
mkdir -p "target/java-native/native/linux-$java_arch" target/java-jar-tests
cp target/release/libricemath_helmholtz_capi.so "target/java-native/native/linux-$java_arch/"
jar --create --file target/ricemath-helmholtz.jar -C target/java com -C target/java-native native
javac --release 22 -Xlint:all -Werror -cp target/ricemath-helmholtz.jar -d target/java-jar-tests java/src/test/java/*.java
java --enable-native-access=ALL-UNNAMED -cp target/java-jar-tests JarTest target/ricemath-helmholtz.jar target/java/fixture_results.tsv


step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-helmholtz-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_helmholtz_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_helmholtz_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-helmholtz-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_helmholtz_wasm.wasm target/wasm/helmholtz.wasm
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs
node --test wasm/tests/water_uncertain.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/helmholtz.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
(cd go && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  name=$(basename "$copy")
  cmp -s "$copy" "tests/fixtures/$name" || fail "fixture copy differs: $copy and tests/fixtures/$name"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

export RICEMATH_ADA_OBJ="$PWD/target/ada"
ada_before=$(git status --porcelain --untracked-files=all -- ada)

step "Ada: no 'Epsilon attribute (use Model_Epsilon, the machine epsilon)"
if grep -rnE "'Epsilon([^A-Za-z_0-9]|$)" ada/; then
  fail "Ada code uses the attribute 'Epsilon (its value is the declared digits, not the machine epsilon); use 'Model_Epsilon"
fi
step "Ada: build with warnings as errors (ada/)"
gprbuild -q -p -j2 -P ada/ricemath_helmholtz.gpr

step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_helmholtz.gpr
gnatformat --check -P ada/tests/ricemath_helmholtz_tests.gpr

step "Ada: gnatcheck"
gnatcheck -q -P ada/ricemath_helmholtz.gpr -rules -from=gnatcheck.rules

step "Ada: gnatprove level 2, silver (SPARK units)"
gnatprove -P ada/ricemath_helmholtz.gpr --level=2 --mode=silver --warnings=error -j2

step "Ada: AUnit tests for Float and Long_Float"
gprbuild -q -p -j2 -P ada/tests/ricemath_helmholtz_tests.gpr
"$RICEMATH_ADA_OBJ/tests/test_runner"
[ "$ada_before" = "$(git status --porcelain --untracked-files=all -- ada)" ] \
  || fail "the Ada steps left a change under ada/"
step "Fortran: build and run all tests of fortran/ against the C library (a missing tool is an error)"
GATE_PATH="$PATH"
export PATH="$HOME/.local/rlang/bin:$PATH"
command -v fpm >/dev/null 2>&1 || fail "fpm is not installed (looked in \$HOME/.local/rlang/bin and PATH)"
command -v gfortran >/dev/null 2>&1 || fail "gfortran is not installed"
mkdir -p target/fortran
cargo run --offline --locked $J --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/fortran/fixture_results.tsv
(
  cd fortran
  LIBRARY_PATH="$OLDPWD/target/release" LD_LIBRARY_PATH="$OLDPWD/target/release" \
    RICEMATH_FIXTURES="$OLDPWD/tests/data" RICEMATH_HELMHOLTZ_RESULTS="$OLDPWD/target/fortran/fixture_results.tsv" \
    fpm test --profile release
)
export PATH="$GATE_PATH"

step "COBOL: build and run all tests of cobol/ against the C library (a missing tool is an error)"
command -v cobc >/dev/null 2>&1 || fail "cobc (GnuCOBOL 3 or later) is not installed"
mkdir -p target/cobol
bash cobol/tests/run.sh target/release target/fortran/fixture_results.tsv

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
tar -cf - go | tar -xf - -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/helmholtz
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/python/fixture_results.tsv
command -v pyright >/dev/null 2>&1 || fail "required tool pyright is not installed"
PYTHONPATH=python pyright --verifytypes pyrmathhelmholtz --ignoreexternal
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so" RICEMATH_HELMHOLTZ_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: maturin wheel build (pyo3 module and ctypes layer), install and replay"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is not installed"
rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathhelmholtz/_lib
# The ctypes layer of the wheel loads the C library from pyrmathhelmholtz/_lib/ (git-ignored).
mkdir -p python/pyrmathhelmholtz/_lib
cp target/release/libricemath_helmholtz_capi.so python/pyrmathhelmholtz/_lib/
# The licence files are copied into python/ for the wheel only (tools/python/stage_licences.sh); NOTICE's copy is git-ignored.
sh tools/python/stage_licences.sh
(cd python && maturin build --quiet --release --offline --locked --compatibility linux \
  --interpreter python3 --out ../target/wheels)
rm -rf python/pyrmathhelmholtz/_lib python/NOTICE
wheels=$(find target/wheels -maxdepth 1 -name 'pyrmathhelmholtz-*.whl' | sort)
[ "$(printf '%s\n' "$wheels" | grep -c .)" -eq 1 ] || fail "expected exactly one pyrmathhelmholtz wheel, found: $wheels"
case "$(basename "$wheels")" in
  pyrmathhelmholtz-0.1.2-cp311-abi3-*.whl) ;;
  *) fail "unexpected wheel name $wheels (expected an abi3 wheel for CPython 3.11 and later)" ;;
esac
wheel_files=$(python3 -m zipfile -l "$wheels")
for member in pyrmathhelmholtz/_native_pyo3 pyrmathhelmholtz/_lib/libricemath_helmholtz_capi.so \
  pyrmathhelmholtz/_native.py pyrmathhelmholtz/_functions.py pyrmathhelmholtz/_errors.py pyrmathhelmholtz/__init__.py; do
  case "$wheel_files" in *"$member"*) ;; *) fail "the wheel holds no $member" ;; esac
done
python3 -I tools/python/check_wheel_licences.py target/wheels || fail "a wheel lacks its licence files"
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$wheels"
mkdir -p target/wheel-run
wheel_python="$PWD/target/wheel-venv/bin/python"
(cd target/wheel-run && env -u RICEMATH_HELMHOLTZ_LIB -u PYTHONPATH "$wheel_python" -c \
  'import pathlib, pyrmathhelmholtz, pyrmathhelmholtz._native_pyo3 as n; assert pyrmathhelmholtz._NATIVE is n; assert "wheel-venv" in pathlib.Path(n.__file__).as_posix(); assert "wheel-venv" in pathlib.Path(pyrmathhelmholtz.__file__).as_posix()')
(cd target/wheel-run && env -u RICEMATH_HELMHOLTZ_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_HELMHOLTZ_RESULTS="$OLDPWD/target/python/fixture_results.tsv" RICEMATH_HELMHOLTZ_REQUIRE_PYO3=1 \
  "$wheel_python" -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py")

step "Python: pyo3 package python/pyo3 builds outside the root workspace; fmt, clippy and tests"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo build --offline $J --manifest-path python/pyo3/Cargo.toml
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so" cargo test --offline --locked $J --manifest-path python/pyo3/Cargo.toml

step "Python: source package without a built C library; keep.rs; free-threaded feature"
python3 -I tools/gen_keep.py --check
rm -rf target/sdist-out
mkdir -p target/sdist-out
(cd python && maturin sdist --out ../target/sdist-out)
python3 -I - target/sdist-out <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"gate: ERROR: expected one source package, found {archives}")
with tarfile.open(archives[0]) as archive:
    names = [member.name.split("/", 1)[1] for member in archive.getmembers() if "/" in member.name]
for forbidden in (".so", ".dylib", ".dll", ".a", ".lib", ".pyd"):
    bad = [name for name in names if name.endswith(forbidden)]
    if bad:
        raise SystemExit(f"gate: ERROR: the source package holds {bad}")
for needed in ("src/lib.rs", "capi/src/lib.rs", "capi/Cargo.toml", "python/pyo3/src/lib.rs",
               "python/pyo3/src/keep.rs", "python/pyo3/Cargo.toml", "Cargo.toml", "Cargo.lock",
               "LICENSE-MIT", "LICENSE-APACHE"):
    if needed not in names:
        raise SystemExit(f"gate: ERROR: the source package lacks {needed}")
print(f"source package: {len(names)} files, no built library")
PY_SDIST
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f" || { echo "FAIL: perl -c $f"; exit 1; }
done
for f in $(find perl -type f -name '*.pm' | sort); do
  pod_status=0
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || pod_status=$?
  if [ "$pod_status" -ne 0 ] || printf '%s\n' "$pod_out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then
    printf '%s\n' "$pod_out"
    echo "FAIL: podchecker $f"
    exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if [ -n "$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print -quit)" ]; then
  bad_nocritic=$(grep -rnE '##[[:space:]]*no[[:space:]]+critic' perl | grep -vE '## no critic \([A-Za-z0-9_:]+\) -- .+' || true)
  if [ -n "$bad_nocritic" ]; then
    printf '%s\n' "$bad_nocritic"
    echo "FAIL: a no critic line needs a named policy and a reason"
    exit 1
  fi
fi
perlcritic --profile perl/.perlcriticrc $(perl_files)

step "Perl: perltidy -st shows no change"
for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" - || { echo "FAIL: perltidy $f"; exit 1; }
done

step "Perl: tests and standalone CPAN tarball under prove"
cargo build --offline --locked $J --release -p ricemath-helmholtz-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so" RICEMATH_HELMHOLTZ_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
# The replay must run against the native results here, not skip: a skip would hide a broken stream.
RICEMATH_HELMHOLTZ_RESULTS="$PWD/target/perl/fixture_results.tsv" perl -Iperl/lib perl/t/10-replay.t > target/perl/replay.out 2>&1 || { cat target/perl/replay.out; fail "Perl replay test failed"; }
if grep -qi '# skip' target/perl/replay.out; then cat target/perl/replay.out; fail "Perl replay test was skipped in the gate"; fi

step "R: package r/ builds against the C library and testthat passes"
cargo build --offline --locked $J --release -p ricemath-helmholtz-capi
bash r/tests/run.sh target/release

step "MATLAB: generated files match the C header"
matlab_start=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
printf 'MATLAB generated check: %s seconds\n' "$((SECONDS - matlab_start))"

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
matlab_start=$SECONDS
bad_matlab=$(
  grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^[:space:]].*' || true
  grep -rn 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);' || true
)
if [ -n "$bad_matlab" ]; then printf '%s\n' "$bad_matlab"; exit 1; fi
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab/
  else "$tool" matlab/; fi
done
printf 'MATLAB miss_hit: %s seconds\n' "$((SECONDS - matlab_start))"

step "MATLAB: MEX gateway C lint"
matlab_start=$SECONDS
matlab_inc=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$matlab_inc" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$matlab_inc"
# cppcheck supports -I, not -isystem; pass the Octave include search path only.
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$matlab_inc" matlab/src/mex_core.c
printf 'MATLAB C lint: %s seconds\n' "$((SECONDS - matlab_start))"

step "MATLAB: mkoctfile --mex build and Octave tests"
matlab_start=$SECONDS
cargo build --offline --locked $J --release -p ricemath-helmholtz-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_helmholtz_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_HELMHOLTZ_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB build and tests: %s seconds\n' "$((SECONDS - matlab_start))"

excel_start=$SECONDS

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --moduleResolution NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts


step "Excel: eslint (typescript-eslint strict) and prettier --check"
bad_excel=$(grep -rn 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@a-zA-Z0-9_/-]+(, *[@a-zA-Z0-9_/-]+)* -- [^[:space:]].*' || true)
if [ -n "$bad_excel" ]; then
  printf '%s\n' "$bad_excel"
  echo "FAIL: an eslint-disable needs a rule and -- <reason>"
  exit 1
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests

prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_HELMHOLTZ_WASM="$PWD/target/wasm/helmholtz.wasm" RICEMATH_HELMHOLTZ_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_start))"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
xll_start=$SECONDS
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-helmholtz-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-helmholtz-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_helmholtz_capi.a"
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_helmholtz.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-helmholtz-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_helmholtz.xll target/xll/fixture_results.tsv tests/fixtures
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_start))"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
