#!/usr/bin/env bash
set -euo pipefail

repo="$PWD"
bin="$repo/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

red=0
for entry in 'kotlin/gate.sh kotlinc' 'php/gate.sh php' 'swift/gate.sh swift' 'vb/gate.sh dotnet'; do
  read -r script tool <<< "$entry"
  set +e
  output=$(PATH="$bin" bash "$repo/$script" 2>&1)
  status=$?
  set -e
  if [ "$status" -ne 1 ] || ! printf '%s\n' "$output" | grep -Fx "MISSING TOOL: $tool" >/dev/null; then
    printf 'language gate tool check failed: %s (status %s)\n%s\n' "$script" "$status" "$output" >&2
    red=1
  fi
  if grep -nE 'S[K]IPPED' "$repo/$script"; then
    printf 'language gate still contains a skipped check: %s\n' "$script" >&2
    red=1
  fi
done
[ "$red" -eq 0 ] || exit 1
printf 'language gate missing-tool checks passed\n'
