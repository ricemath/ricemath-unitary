I will inspect the plan and workflow validator, then repair workflow YAML and lint findings.
I will add focused regression coverage for invalid YAML and invalid step shapes using project conventions.
I will run focused checks only; this run explicitly prohibits the full gate.
The initial validator self-test and directory scan passed; Ruff found two formatting/type-import issues, now fixed.
Next I verify a malformed workflow reports its filename and rerun focused Ruff checks.
Malformed YAML probe reports broken-workflow.yml; validator self-test and full workflow directory scan pass.
Ruff check, Ruff format check, and git diff check pass; full gate was not run because task rules prohibit it.
Work is complete; final evidence records focused checks and gate limitation.
