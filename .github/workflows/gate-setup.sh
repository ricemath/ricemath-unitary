#!/usr/bin/env bash
# Network provisioning is confined to CI setup; the gate stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/go/bin"
export CARGO_BUILD_JOBS=2 GOMAXPROCS=2 GOFLAGS=-p=2
# Fix the Ubuntu package set at this snapshot. Keep package selection in this script.
APT_SNAPSHOT=20261201T000000Z
sudo apt-get --snapshot "$APT_SNAPSHOT" -o Acquire::Check-Valid-Until=false update
sudo apt-get --snapshot "$APT_SNAPSHOT" -o Acquire::Check-Valid-Until=false install -y build-essential gfortran gnucobol3 clang-tidy cppcheck gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl \
  octave perltidy python3-venv wine wine64 r-base r-cran-testthat openjdk-25-jdk dotnet-sdk-10.0
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0 fpm==0.12.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-save --package-lock=false \
  eslint@9.39.5 @eslint/js@9.39.5 typescript-eslint@8.74.0 prettier@3.10.1 @types/node@22.20.7 typescript@5.9.3
# Each lockfile defines an independent dependency graph, including non-workspace crates.
git ls-files -z -- 'Cargo.lock' '**/Cargo.lock' | while IFS= read -r -d '' lock; do
  cargo fetch --locked --manifest-path "${lock%Cargo.lock}Cargo.toml"
done
