#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, compile with -Werror, tests, example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
test -f "$STDLIB" || { echo "Kotlin: kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL" >&2; exit 1; }
STDLIB=$(readlink -f "$STDLIB")

python3 tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-unitary-capi
LIB="$PWD/target/release/libricemath_unitary_capi.so"
test -f "$LIB"

# The replay data is in tests/fixtures: the Java step of tools/gate.sh reads the same files and writes none.
OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/main" "$OUT/test" "$OUT/example"
javac --release 22 -d "$OUT/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/main" $(find kotlin/src/main/kotlin -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/test" $(find kotlin/src/test/kotlin -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/example" kotlin/examples/Example.kt

CP="$OUT/java:$OUT/main:$STDLIB"
RUN=(java --enable-native-access=ALL-UNNAMED "-Dricemath.unitary.lib=$LIB")
for t in coverage replay errors page; do
  "${RUN[@]}" -cp "$CP:$OUT/test" TestMainKt "$t"
done

"${RUN[@]}" -cp "$CP:$OUT/example" ExampleKt > "$OUT/example.actual"
awk '
  $0 == "<!-- expected output of kotlin/examples/Example.kt -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' kotlin/README.md > "$OUT/example.expected"
test -s "$OUT/example.expected"
diff -u "$OUT/example.expected" "$OUT/example.actual"
echo "Kotlin: all checks passed"
