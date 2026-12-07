# demand-0badd48bbd6c4e9bb07bcab622094845 (post-check round)
- Removed committed python/pyrmunitary.egg-info (4 files): file budget 10 -> 6.
- setup.py: egg_info egg_base under target/python-build so pip wheel stops writing egg-info into python/.
- Vulture items are ctypes argtypes/restype, function metadata and setuptools has_ext_modules hooks (renamed unchanged code / task-required); left as false positives.
- 2026-12-07T19:30:47Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-0badd48bbd6c4e9bb07bcab622094845.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmunitary/__init__.py, python/pyrmunitary/__init__.pyi, python/pyrmunitary/_functions.py, python/pyrmunitary/_native.py.
