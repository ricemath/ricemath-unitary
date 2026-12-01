Implement the UNITARY-DISTANCES row within its assigned module, tests, and spec.
Read the plan, provenance rules, stub method, and replay helpers before implementation.
Write replay and property tests first and confirm they fail with missing functions.
Implement the specified stable residual methods, then run focused checks and the project gate.
Wrote replay and generic f32/f64 property tests; the initial focused run fails because both distance functions are absent, as required. Next implement the documented residual sums and input checks.
Implemented both documented residual methods, public API examples, and the spec status. All six focused distance tests pass, including replay counts, small rotations, metric properties, zero overlap, and invalid inputs. Next run the full gate.
Completed: tools/gate.sh exited 0 with GATE GREEN, covering strict lint, fixture integrity, specs, all default/no_std tests, doctests, documentation, and the microcontroller build. No fixture changes or failures; implementation and tests are ready for the launcher.
