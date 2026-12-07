# demand-df916e992b1b43bcb2acebefba280821
Plan: fix the ruff error the review found (subprocess check=True / SURVEY at line 64), run tools/gate.sh until GATE GREEN, commit.
Why: the previous attempt failed only on the gate (ruff Found 1 error).
- moved SURVEY to python/tests/pyo3_survey.py (S603 fix, no noqa allowed); running gate next
