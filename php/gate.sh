#!/usr/bin/env bash
# The PHP step of the gate: generated files are fresh, the C library builds, the tests run.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "the PHP extension ffi is not loaded" >&2; exit 1; }
python3 -I tools/gen_php.py --check
nice -n 10 cargo build --release --offline --locked -p ricemath-unitary-capi
lib="$PWD/target/release/libricemath_unitary_capi.so"
test -f "$lib"
mkdir -p target/php
# The replay reads the same value tables as the Java step: tests/fixtures/values.tsv and values_f32.tsv.
test -s tests/fixtures/values.tsv
test -s tests/fixtures/values_f32.tsv
find php -name '*.php' | sort | while read -r f; do php -l "$f" >/dev/null; done
for t in coverage replay errors loader page; do
  RICEMATH_UNITARY_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$t.php"
done
echo "PHP: ok"
