#!/usr/bin/env bash
# Copyright 2026 Kevin J. Rice
# Install the Python source package in a new virtual environment with no built C library, then run
# the replay test on it. Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

folder="${1:?folder with the .tar.gz}"
results="${2:?results file}"
repo="$(cd "$(dirname "$0")/../.." && pwd)"
folder="$(cd "$folder" && pwd)"
results="$(cd "$(dirname "$results")" && pwd)/$(basename "$results")"
fresh="${RICEMATH_UNITARY_FRESH_RESULTS:?RICEMATH_UNITARY_FRESH_RESULTS must name the fresh replay stream}"
[ -f "$results" ] || { echo "sdist check: no results file $results" >&2; exit 1; }

archives=("$folder"/*.tar.gz)
[ "${#archives[@]}" = 1 ] || { echo "sdist check: expected one .tar.gz in $folder" >&2; exit 1; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
unset RICEMATH_UNITARY_FRESH_LIB RICEMATH_UNITARY_LIB PYTHONPATH
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --disable-pip-version-check --no-deps --no-build-isolation "${archives[0]}"
else
  mkdir "$work/unpacked" "$work/wheels"
  tar -xzf "${archives[0]}" -C "$work/unpacked"
  (cd "$work/unpacked"/*/ && maturin build --release --offline -i "$py" --out "$work/wheels")
  "$py" -m pip install --quiet --disable-pip-version-check --no-deps --no-index "$work"/wheels/*.whl
fi

site="$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
if [ -e "$site/pyrmathunitary/_lib" ]; then
  echo "sdist check: _lib/ exists in the install" >&2
  exit 1
fi

mkdir "$work/run"
cd "$work/run"
PYTHONDONTWRITEBYTECODE=1 "$py" - <<'PY'
import importlib.util, pathlib, sys
import pyrmathunitary
from pyrmathunitary import _native
module = pathlib.Path(importlib.util.find_spec("pyrmathunitary._native_pyo3").origin).resolve()
loaded = pathlib.Path(_native.LIB._name).resolve()
if loaded != module:
    sys.exit(f"sdist check: the ctypes layer loaded {loaded}, not the module file {module}")
if pyrmathunitary.BACKEND != "pyo3":
    sys.exit("sdist check: the backend is not pyo3")
PY
PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITARY_BACKEND=pyo3 RICEMATH_UNITARY_RESULTS="$results" \
  RICEMATH_UNITARY_FRESH_RESULTS="$fresh" \
  "$py" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_replay.py"
