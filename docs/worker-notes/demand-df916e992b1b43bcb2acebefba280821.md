Fix pyright findings in python/tests/pyo3_survey.py (None into sys.modules, Optional spec). Then run gate.
ruff TRY003/EM102 on raise; switched to stderr print + sys.exit(2); rerunning gate
- 2026-12-07T22:43:50Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-df916e992b1b43bcb2acebefba280821.md, python/tests/pyo3_survey.py, python/tests/test_bdd_pyo3_wheel.py, python/tests/test_example.py.
- 2026-12-07T22:44:50Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-df916e992b1b43bcb2acebefba280821.md, python/tests/pyo3_survey.py, python/tests/test_bdd_pyo3_wheel.py, python/tests/test_example.py.
gate exit 0, GATE GREEN, wheel step ran (not SKIPPED). Done.
