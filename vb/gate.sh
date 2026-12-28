#!/usr/bin/env bash
# Gate of the Visual Basic package: restore with no package source, build with warnings as errors,
# replay of the fixtures, page names, example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

cargo build --release --offline --locked -p ricemath-unitary-capi
LIB="$PWD/target/release/libricemath_unitary_capi.so"
test -f "$LIB"

# The replay data is in tests/fixtures: the C# step of tools/gate.sh reads the same files and writes none.
OUT=target/vb
rm -rf "$OUT"
mkdir -p "$OUT/nosrc"
NOSRC="$PWD/$OUT/nosrc"
for proj in vb/tests/RiceMath.Unitary.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$NOSRC"
  dotnet build "$proj" -c Release --no-restore -warnaserror
done

export RICEMATH_UNITARY_LIB="$LIB"
dotnet "$OUT/bin/RiceMath.Unitary.Vb.Tests/Release/net10.0/RiceMath.Unitary.Vb.Tests.dll"
dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example.actual"

# The page holds the program and its output; both must equal the files.
awk '
  $0 == "<!-- example program: vb/example/Program.vb -->" { marker = 1; next }
  marker && $0 == "```vb" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' vb/README.md > "$OUT/program.expected"
test -s "$OUT/program.expected"
diff -u "$OUT/program.expected" vb/example/Program.vb
awk '
  $0 == "<!-- expected output of vb/example/Program.vb -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' vb/README.md > "$OUT/example.expected"
test -s "$OUT/example.expected"
diff -u "$OUT/example.expected" "$OUT/example.actual"
echo "Visual Basic: all checks passed"
