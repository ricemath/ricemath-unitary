I will fix the reported refurb finding in the workflow validator self-test.
The change uses the intended truthiness check for an empty error list.
I will run the focused validator self-test and inspect the diff.
Focused check passed: python3 -I tools/check_workflows.py --self-test. The refurb finding is fixed; next I confirm final changed paths.
Final: validator assertion now uses negation, and focused self-test passes.
