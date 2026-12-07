# Worker notes: UNITARY-PYTHON-WHEEL-PYRMUNITARY
Plan: rename python/ricemath_unitary to python/pyrmunitary, extend _native.load() with _lib/ lookup,
add python/pyproject.toml + setup.py (build_py runs cargo, copies C lib; platform wheel),
add gate step "Python: wheel build, install and replay", add .github/workflows/wheels.yml (pinned cibuildwheel),
update docs/python.md and README.md. Then run tools/gate.sh.
- renamed package, _native load order, pyproject/setup.py written; next: try wheel build
- workflow + docs done; running tools/gate.sh
- 2026-12-07T19:12:36Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-0badd48bbd6c4e9bb07bcab622094845.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmunitary/__init__.py, python/pyrmunitary/__init__.pyi, python/pyrmunitary/_functions.py.
- 2026-12-07T19:13:36Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-0badd48bbd6c4e9bb07bcab622094845.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmunitary/__init__.py, python/pyrmunitary/__init__.pyi, python/pyrmunitary/_functions.py.
- pip took 'python' as a name; use ./python; rerun gate
- 2026-12-07T19:15:07Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-0badd48bbd6c4e9bb07bcab622094845.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmunitary/__init__.py, python/pyrmunitary/__init__.pyi, python/pyrmunitary/_functions.py.
- 2026-12-07T19:16:08Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-0badd48bbd6c4e9bb07bcab622094845.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmunitary/__init__.py, python/pyrmunitary/__init__.pyi, python/pyrmunitary/_functions.py.
