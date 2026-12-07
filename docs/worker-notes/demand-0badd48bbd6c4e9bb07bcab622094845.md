# demand-0badd48bbd6c4e9bb07bcab622094845 (attempt 2: post-check fixes)
Fix pyright findings: static __all__ in __init__.py, Any typing in _functions.py, bdist_wheel import in setup.py.
Reduce vulture false positives where cheap (functional IntEnum, setattr loops).
Cut new-file count 7->6: drop python/.gitignore; setup.py puts build/ and egg-info under target/.
Then run ruff, pyright, tools/gate.sh.
- edits done (Any via local variables, static stub, setup.py import, build_base under target/, python/.gitignore dropped); next: gate
- 2026-12-07T19:25:27Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-0badd48bbd6c4e9bb07bcab622094845.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmunitary.egg-info/PKG-INFO, python/pyrmunitary.egg-info/SOURCES.txt, python/pyrmunitary.egg-info/dependency_links.txt, python/pyrmunitary.egg-info/top_level.txt.
- 2026-12-07T19:26:27Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-0badd48bbd6c4e9bb07bcab622094845.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmunitary.egg-info/PKG-INFO, python/pyrmunitary.egg-info/SOURCES.txt, python/pyrmunitary.egg-info/dependency_links.txt, python/pyrmunitary.egg-info/top_level.txt.
