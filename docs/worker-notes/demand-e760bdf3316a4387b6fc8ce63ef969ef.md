Implement Python ctypes bindings, public stubs, and gate coverage in the assigned paths.
Read repository plan and C ABI before implementation; preserve existing gate steps.
Start with package tests, replay native result bits, then run the full project gate.
Initial tests fail without bindings, as required. C ABI and replay format reviewed; implementing shared layouts and table-driven calls.
Shared ABI types, error classes, generated wrappers, stubs, and both gate steps are written. Native build and focused replay are running.
Focused replay passes for all 18 gate/precision combinations; package tests also pass. Tightening lint compliance and keeping the implementation within the row limit.
All focused tests pass in 0.14 seconds. Exact native error reasons are checked; resolving remaining ALL-rule formatting issues before the full gate.
Strict ruff checks now pass. Full gate is running; replacing dynamic value classes with annotated frozen dataclasses and typed stub re-exports.
Full gate has passed Rust, fixture, C, and documentation checks so far. Reviewing typed exports and final line budget before the final gate run.
- 2026-12-02T14:57:07Z launcher: no commit for 60 s; 511 s elapsed. Files changed so far: docs/worker-notes/demand-e760bdf3316a4387b6fc8ce63ef969ef.md, python/ricemath_unitary/__init__.py, python/ricemath_unitary/__init__.pyi, python/ricemath_unitary/_functions.py, python/ricemath_unitary/_native.py, python/ricemath_unitary/py.typed, python/tests/test_gates.py, python/tests/test_package.py, tools/gate.sh.
Full gate ended GATE GREEN, including both Python steps and all existing checks. Consolidating shared schemas and tests to satisfy the row line limit.
- 2026-12-02T14:58:37Z launcher: no commit for 60 s; 601 s elapsed. Files changed so far: docs/worker-notes/demand-e760bdf3316a4387b6fc8ce63ef969ef.md, python/ricemath_unitary/__init__.py, python/ricemath_unitary/__init__.pyi, python/ricemath_unitary/_functions.py, python/ricemath_unitary/_native.py, python/ricemath_unitary/py.typed, python/tests/test_gates.py, python/tests/test_package.py, tools/gate.sh.
Public record generation and stub declarations now share tested field ordering. Reducing repeated declarations while preserving complete typed interfaces.
- 2026-12-02T15:00:38Z launcher: no commit for 60 s; 721 s elapsed. Files changed so far: docs/worker-notes/demand-e760bdf3316a4387b6fc8ce63ef969ef.md, python/ricemath_unitary/__init__.py, python/ricemath_unitary/__init__.pyi, python/ricemath_unitary/_functions.py, python/ricemath_unitary/_native.py, python/ricemath_unitary/py.typed, python/tests/test_gates.py, python/tests/test_package.py, tools/gate.sh.
