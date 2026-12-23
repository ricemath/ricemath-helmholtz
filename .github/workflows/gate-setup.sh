#!/usr/bin/env bash
# Networked prerequisite installation is separate from the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y dotnet-sdk-10.0 openjdk-25-jdk-headless gnat gprbuild r-base r-cran-testthat libaunit22-dev alire build-essential clang-tidy cppcheck gcc-mingw-w64-x86-64 libffi-platypus-perl liboctave-dev libperl-critic-perl libtest2-suite-perl octave perltidy wine wine64 qemu-user gcc-aarch64-linux-gnu libc6-dev-arm64-cross
alr install gnatformat gnatcheck spark
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.9.6 setuptools==80.9.0 wheel==0.45.1
export PATH="$HOME/.local/bin:$HOME/go/bin:$PATH"
export GOMAXPROCS=2 GOFLAGS='-p=2'
nice -n 10 go install mvdan.cc/gofumpt@v0.8.0
nice -n 10 go install golang.org/x/tools/cmd/goimports@v0.31.0
nice -n 10 go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
nice -n 10 go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
mkdir -p "$JS_TOOLS"
npm install --prefix "$JS_TOOLS" --no-save --package-lock=false typescript@5.9.3 eslint@9.39.1 prettier@3.7.4 typescript-eslint@8.48.1 @types/node@22.19.1
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
