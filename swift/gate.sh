#!/usr/bin/env bash
# Builds the C library, then builds and tests the Swift package, then runs the example of the page.
set -euo pipefail
here=${BASH_SOURCE[0]}
case "$here" in */*) dir=${here%/*} ;; *) dir=. ;; esac
cd "$dir/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "swift/gate.sh: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check
bash -n swift/gate.sh
cargo build --release --offline --locked -p ricemath-unitary-capi
test -f target/release/libricemath_unitary_capi.so || fail "the C library was not built"
mkdir -p target/swift
LIBDIR="$PWD/target/release"
FLAGS=(--package-path swift --scratch-path "$PWD/target/swift"
  -Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")

out=$(swift test "${FLAGS[@]}" 2>&1) || { echo "$out"; fail "swift test failed"; }
echo "$out"
if echo "$out" | grep -qi 'skipped'; then fail "a test was skipped"; fi
count=$(echo "$out" | sed -n 's/.*Executed \([0-9][0-9]*\) tests\?, with 0 failures.*/\1/p' | tail -n 1)
test -n "$count" || fail "no XCTest line 'Executed N tests' was found"
test "$count" -gt 0 || fail "no test was executed"

swift build "${FLAGS[@]}" --product RiceMathUnitaryExample
target/swift/debug/RiceMathUnitaryExample > target/swift/example.actual
awk '
  $0 == "<!-- expected output of swift/Sources/RiceMathUnitaryExample/main.swift -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' swift/README.md > target/swift/example.expected
awk '
  $0 == "<!-- example source of swift/Sources/RiceMathUnitaryExample/main.swift -->" { marker = 1; next }
  marker && $0 == "```swift" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' swift/README.md > target/swift/example.source
test -s target/swift/example.expected || fail "the page has no expected output"
diff -u target/swift/example.source swift/Sources/RiceMathUnitaryExample/main.swift
diff -u target/swift/example.expected target/swift/example.actual
echo "Swift: $count tests and the example of the page passed"
