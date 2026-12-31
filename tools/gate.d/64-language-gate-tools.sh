#!/usr/bin/env bash
set -euo pipefail

root="$PWD"
bin="$root/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

bad=0
while IFS=: read -r script tool; do
  output=''
  status=0
  output=$(PATH="$bin" bash "$root/$script" 2>&1) || status=$?
  if [ "$status" -ne 1 ] || ! printf '%s\n' "$output" | grep -Fxq "MISSING TOOL: $tool"; then
    echo "$script: expected status 1 and MISSING TOOL: $tool" >&2
    printf '%s\n' "$output" >&2
    bad=1
  fi
  if grep -n 'S[K]IPPED' "$root/$script" >/dev/null; then
    echo "$script: skipped-check text remains" >&2
    bad=1
  fi
done <<'EOF'
kotlin/gate.sh:kotlinc
php/gate.sh:php
swift/gate.sh:swift
vb/gate.sh:dotnet
EOF

if [ "$bad" -ne 0 ]; then
  exit 1
fi
echo "Language gate tools: all missing-tool checks passed"
