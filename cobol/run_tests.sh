#!/usr/bin/env bash
# Build and run the COBOL tests with GnuCOBOL (cobc 3 or later) against the C library in target/release.
# Set RICEMATH_UNITARY_RESULTS to the result stream of the C library for the replay test.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
lib="${RICEMATH_UNITARY_LIBDIR:-$here/../target/release}"
lib="$(cd "$lib" && pwd)"
out="${RICEMATH_COBOL_OUT:-$here/../target/cobol}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
command -v cobc >/dev/null 2>&1 || { echo "cobol: required tool cobc is not installed" >&2; exit 1; }
cobc --version | head -1
build() {
  cobc -x -free -fstatic-call -Wall -I "$here/copybooks" -o "$out/$2" "$1" \
    -L"$lib" -lricemath_unitary_capi -Q "-Wl,-rpath,$lib"
}
build "$here/test/smoke.cob" smoke
build "$here/test/replay.cob" replay
build "$here/examples/example.cob" example
"$out/smoke"
"$out/replay"
"$out/example" > "$out/example.txt"
diff "$here/examples/example.out" "$out/example.txt"
echo "cobol: tests passed"
