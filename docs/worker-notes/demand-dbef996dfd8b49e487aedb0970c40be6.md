Implement the Go fixture replay helper and Weyl chamber reduction in the three assigned Go files.
Read the plan and Rust reference helpers first; preserve their operation order and tolerances.
Write and run failing tests before implementation, then exercise deliberate replay perturbations.
Run the focused race tests and project gate; leave git writes to the launcher.
Read the Rust chamber method and shared replay formulas; added chamber tests first and ran them to establish missing-symbol failure before implementing the reduction.
The test-first run failed on missing WeylChamber and replay symbols as expected; implemented the reduction and generic replay, and started focused race verification.
Implemented route O/X bounds and chamber step identity tests using independent Pauli-matrix exponentials; now checking race tests and Go lint before adding replay rejection checks and reducing file size to the row limit.
Both 12-row replays and all chamber tests pass under the race detector. Added recording-sink checks for 1+1e-6 and 1+2^-40 perturbations, missing rows, and wrong error names; initial lint exposed function-size and helper-use issues being resolved.
Both deliberate perturbations were rejected in nine value rows with one aggregated failed-rows message; the production function remains unmodified. Full gate is running while the row-size limit is checked.
Reduced duplicate matrix construction using independent parity-block canonical gates and shared conversion helpers; preserved strict comparisons, tie order, and floating-point rounding of the Rust method.
Go lint now passes. Review caught and corrected maxDiff4 to subtract in T before converting to float64, matching the Rust helper for float32; final gate must be rerun after this correction.
Focused race tests remain green after the helper correction. The gate has passed fixture/spec checks, Rust lint/tests, and validation-report comparison and is compiling the no_std test suite.
The complete implementation and focused tests are present, with no third-party dependency. File-size review still exceeds the 400-line cap; further simplification must preserve all shared-helper semantics and chamber property coverage.
Commit-message note for the launcher: test-first build failed on missing symbols; scaling WeylChamber results by 1+2^-40 rejected nine value rows, then the unmodified implementation passed. The same recording-sink test also rejects 1+1e-6.
Full gate reached Go staticcheck, then failed because its default cache is read-only. Restarted the declared gate with writable temporary XDG/staticcheck and golangci cache locations; no repository configuration changed.
The rerun passed all Go lint and race tests and is finishing cross-build checks. Final scope comparison contains only the three assigned Go files and the mandatory worker-notes file; the 400-line requirement remains unmet at 470 Go lines.
Final verification: declared tools/gate.sh exited 0 with last line GATE GREEN, and final focused race tests passed. Handoff is partial solely because the three Go files total 470 lines, exceeding the 400-line task cap; no fixtures, dependencies, shared Go files, or git metadata were changed by this worker.
