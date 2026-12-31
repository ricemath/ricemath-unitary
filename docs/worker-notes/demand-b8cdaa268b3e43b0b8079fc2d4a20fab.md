I will inspect the current workflows and gate configuration, then fix invalid YAML and add a focused validation check.
The task identifies a malformed Python block in the release workflow and requires validation of every workflow file.
I will preserve workflow commands and behavior while checking the parser availability used by this checkout.
- 2026-12-31T09:56:41Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-b8cdaa268b3e43b0b8079fc2d4a20fab.md.
The YAML validator passes its malformed-file self-test and checks all workflow YAML files; the corrected NOTICE heredoc compiles after YAML parsing.
Ruff passed for the validator. The full gate is prohibited in this run, so I am doing a final diff and status review without invoking it.
Final review: the release workflow YAML is valid, all workflow files pass the validator, and the gate step is wired; the complete gate remains for merge checks.
