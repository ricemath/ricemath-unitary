Fix the reported Python example and test lint findings within their assigned paths.
Inspect the existing implementation and reuse its helpers; preserve public bindings and task scope.
Run focused Python checks, then the declared project gate and record the outcome.
Reproduced all three reported findings. Read exports through the module namespace and flatten the fixed 2x2 matrices by joining their row tuples; no extra import or binding change.
Focused verification passes: pyright and refurb report no findings; Ruff lint and format pass; all 31 Python tests pass in 1.34 seconds. Running the unchanged full project gate next.
