#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: build_sdist.sh OUT_FOLDER" >&2
  exit 2
fi

out_folder=$1
case "$out_folder" in
  /*) ;;
  *) out_folder="$PWD/$out_folder" ;;
esac
python_dir=$(cd "$(dirname "$0")/../../python" && pwd)
saved_dir=$(mktemp -d)
names=(LICENSE-MIT LICENSE-APACHE NOTICE)

restore_licences() {
  local name
  for name in "${names[@]}"; do
    if [ -f "$saved_dir/$name" ]; then
      mv "$saved_dir/$name" "$python_dir/$name"
    fi
  done
  rmdir "$saved_dir"
}
trap restore_licences EXIT

for name in "${names[@]}"; do
  if [ -f "$python_dir/$name" ]; then
    mv "$python_dir/$name" "$saved_dir/$name"
  fi
done

cd "$python_dir"
"${MATURIN:-maturin}" sdist --out "$out_folder"
