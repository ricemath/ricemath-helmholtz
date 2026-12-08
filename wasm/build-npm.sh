#!/usr/bin/env bash
# Build the wasm32-unknown-unknown module and stage the npm package @ricemath/helmholtz in wasm/js/.
# Copies helmholtz.wasm, LICENSE-MIT, LICENSE-APACHE and NOTICE into wasm/js/ (all git-ignored).
# Extra arguments go to cargo build, for example --offline.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml" "$@"
cp "$root/target/wasm32-unknown-unknown/release/ricemath_helmholtz_wasm.wasm" "$root/wasm/js/helmholtz.wasm"
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$file" "$root/wasm/js/$file"
done
echo "wasm/js: helmholtz.wasm $(wc -c < "$root/wasm/js/helmholtz.wasm") bytes, LICENSE-MIT, LICENSE-APACHE, NOTICE"
