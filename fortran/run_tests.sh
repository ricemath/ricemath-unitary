#!/usr/bin/env bash
# Build and test the Fortran binding with fpm against the C library built in target/release.
# Needs gfortran and fpm (PATH, or $HOME/.local/rlang/bin). Set RICEMATH_UNITARY_RESULTS to the
# result stream of the C library for the replay test.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
lib="${RICEMATH_UNITARY_LIBDIR:-$here/../target/release}"
lib="$(cd "$lib" && pwd)"
export PATH="$PATH:$HOME/.local/rlang/bin"
cd "$here"
fpm test --link-flag "-L$lib -lricemath_unitary_capi -Wl,-rpath,$lib"
