Plan: cobc 3.2.0 is present. Prior attempt only edited tools/check_pages.py, so the gate fails on the Languages line.
1. Put COBOL into the Languages line of every user page, drop its section from under-construction.md.
2. Write cobol/ (copybooks, replay test, README, run_tests.sh) over the C library, add the gate step.
3. Commit after each step.
