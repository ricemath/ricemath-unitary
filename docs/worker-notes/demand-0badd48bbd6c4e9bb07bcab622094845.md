# Worker notes: UNITARY-PYTHON-WHEEL-PYRMUNITARY
Plan: rename python/ricemath_unitary to python/pyrmunitary, extend _native.load() with _lib/ lookup,
add python/pyproject.toml + setup.py (build_py runs cargo, copies C lib; platform wheel),
add gate step "Python: wheel build, install and replay", add .github/workflows/wheels.yml (pinned cibuildwheel),
update docs/python.md and README.md. Then run tools/gate.sh.
- renamed package, _native load order, pyproject/setup.py written; next: try wheel build
- workflow + docs done; running tools/gate.sh
