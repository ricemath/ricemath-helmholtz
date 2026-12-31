#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin" "$HOME/.local/go/bin" "$HOME/go/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
if [ -d /usr/share/gpr ]; then
    export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
fi
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath GOMAXPROCS=2
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: include tracked and untracked source files
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

lint_capi() {
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
}

step() { printf '%s\n' "$*"; }

type_check() { # each TypeScript project below the folder
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -f tools/lint/tsconfig.lint.json ]; then tsc -p tools/lint/tsconfig.lint.json || return 1; fi
    type_check wasm
}

lint_go() {
    (cd go && go vet ./...) || return 1
    for tool in gofumpt goimports; do
        out=$("$tool" -l go) || return 1
        if [ -n "$out" ]; then printf '%s\n' "$out"; return 1; fi
    done
}

lint_ada() {
    export RICEMATH_ADA_OBJ="$OUT/ada"
    gnatformat --check -P ada/ricemath_helmholtz.gpr || return 1
    gnatformat --check -P ada/tests/ricemath_helmholtz_tests.gpr || return 1
    gnatcheck -q -P ada/ricemath_helmholtz.gpr -rules -from=gnatcheck.rules
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    javac --release 22 -proc:none -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    javac --release 22 -proc:none -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java')
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() {
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostics" || wait="$wait $f"
        done
        [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostics" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort; }

lint_perl() {
for f in $(perl_files); do
  perl -Iperl/lib -c "$f" || { echo "FAIL: perl -c $f"; return 1; }
done
for f in $(find perl -type f -name '*.pm' | sort); do
  pod_status=0
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || pod_status=$?
  if [ "$pod_status" -ne 0 ] || printf '%s\n' "$pod_out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then
    printf '%s\n' "$pod_out"
    echo "FAIL: podchecker $f"
    return 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if [ -n "$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print -quit)" ]; then
  bad_nocritic=$(grep -rnE '##[[:space:]]*no[[:space:]]+critic' perl | grep -vE '## no critic \([A-Za-z0-9_:]+\) -- .+' || true)
  if [ -n "$bad_nocritic" ]; then
    printf '%s\n' "$bad_nocritic"
    echo "FAIL: a no critic line needs a named policy and a reason"
    return 1
  fi
fi
perlcritic --profile perl/.perlcriticrc $(perl_files)

step "Perl: perltidy -st shows no change"
for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" - || { echo "FAIL: perltidy $f"; return 1; }
done


}

lint_matlab() {
matlab_start=$(date +%s)
bad_matlab=$(
  grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^[:space:]].*' || true
  grep -rn 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);' || true
)
if [ -n "$bad_matlab" ]; then printf '%s\n' "$bad_matlab"; return 1; fi
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab/
  else "$tool" matlab/; fi
done
printf 'MATLAB miss_hit: %s seconds\n' "$(($(date +%s) - matlab_start))"

step "MATLAB: MEX gateway C lint"
matlab_start=$(date +%s)
matlab_inc=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$matlab_inc" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$matlab_inc"
# cppcheck supports -I, not -isystem; pass the Octave include search path only.
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$matlab_inc" matlab/src/mex_core.c
printf 'MATLAB C lint: %s seconds\n' "$(($(date +%s) - matlab_start))"


}

lint_excel() {
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --moduleResolution NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts


step "Excel: eslint (typescript-eslint strict) and prettier --check"
bad_excel=$(grep -rn 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@a-zA-Z0-9_/-]+(, *[@a-zA-Z0-9_/-]+)* -- [^[:space:]].*' || true)
if [ -n "$bad_excel" ]; then
  printf '%s\n' "$bad_excel"
  echo "FAIL: an eslint-disable needs a rule and -- <reason>"
  return 1
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests

prettier --config excel/package.json --check excel


}

lint_excel_xll() {
    XLL_CC=${XLL_CC:-x86_64-w64-mingw32-gcc}
XLL_INCLUDE=$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c

}

lint_kotlin() {
    javac --release 22 -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/kotlin" $(files kotlin 'src/main/*.kt') || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/kotlin" -d "$OUT/kotlin-test" $(files kotlin 'src/test/*.kt')
}

lint_php() {
    for f in $(files php '*.php'); do php -l "$f" >/dev/null || return 1; done
}

lint_swift() {
    for f in $(files swift '*.swift'); do swiftc -frontend -parse -warnings-as-errors "$f" || return 1; done
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
pending=
jobs=0
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    (
    function=$(printf '%s' "$language" | tr '-' '_')
    (set -e; lint_"$function") >"$OUT/$language.txt" 2>&1
    status=$?
    if [ "$status" -ne 0 ]; then
        cat "$OUT/$language.txt"
        echo "lint: $language has findings"
        touch "$OUT/red"
    fi
    echo "lint: $language is done"
    ) &
    pending="$pending $!"
    jobs=$((jobs + 1))
    # At most two language checks run together; keep the full check fast and CPU limited.
    if [ "$jobs" -eq 2 ]; then
        for job in $pending; do wait "$job"; done
        pending=
        jobs=0
    fi
done
for job in $pending; do wait "$job"; done
test ! -e "$OUT/red"
