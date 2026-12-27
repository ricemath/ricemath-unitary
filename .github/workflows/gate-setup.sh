#!/usr/bin/env bash
# Fetch what the offline gate needs from the repository. The tools come from the shared gate image.
set -euo pipefail
cd "$(dirname "$0")/../.."
# Each lockfile defines an independent dependency graph, including non-workspace crates.
git ls-files -z -- 'Cargo.lock' '**/Cargo.lock' | while IFS= read -r -d '' lock; do
  cargo fetch --locked --manifest-path "${lock%Cargo.lock}Cargo.toml"
done
