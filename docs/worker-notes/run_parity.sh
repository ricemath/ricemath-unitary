#!/bin/sh
# Worker helper: run the pyo3 parity tests with the environment of tools/gate.sh.
cd "$(dirname "$0")/../.." || exit 1
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
RICEMATH_UNITARY_PYO3="$PWD/target/pyo3/release/lib_native_pyo3.so" \
RICEMATH_UNITARY_METADATA="$PWD/target/pyo3/metadata.json" \
RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so" \
RICEMATH_UNITARY_RESULTS="$PWD/target/python/fixture_results.tsv" \
python3 -m pytest -q -p no:cacheprovider python/tests/test_bdd_pyo3_parity.py "$@" 2>&1 | grep -E "^E |^>|\.py:[0-9]+|passed|failed" | head -40
