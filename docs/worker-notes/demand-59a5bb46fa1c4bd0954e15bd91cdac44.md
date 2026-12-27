I will inspect the Python package typing exports and the gate's Python stage.
I will address the reported Vulture findings while preserving the public API.
I will run focused verification and the project gate if available within the run budget.
Attempted pyright public type verification: passed at 100% (189/189). The reported enum names are required public MoveKind members; added targeted Vulture suppressions instead of changing that API. Next: run lint and the package-focused test.
The package test passed (3 tests); Ruff accepted the edit but warned that the first suppression spelling was invalid. Changed it to Vulture’s plain noqa marker. Next: rerun focused checks and the configured gate.
