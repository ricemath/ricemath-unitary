# demand-0badd48bbd6c4e9bb07bcab622094845 (attempt 2: post-check fixes)
Fix pyright findings: static __all__ in __init__.py, Any typing in _functions.py, bdist_wheel import in setup.py.
Reduce vulture false positives where cheap (functional IntEnum, setattr loops).
Cut new-file count 7->6: drop python/.gitignore; setup.py puts build/ and egg-info under target/.
Then run ruff, pyright, tools/gate.sh.
- edits done (Any via local variables, static stub, setup.py import, build_base under target/, python/.gitignore dropped); next: gate
