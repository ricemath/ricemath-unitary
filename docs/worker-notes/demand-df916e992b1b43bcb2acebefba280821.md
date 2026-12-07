Fix pyright findings in python/tests/pyo3_survey.py (None into sys.modules, Optional spec). Then run gate.
ruff TRY003/EM102 on raise; switched to stderr print + sys.exit(2); rerunning gate
