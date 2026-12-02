This attempt addresses the post-check line budget for the Go replay and chamber row.
Read the plan and repository rules, then inspect the existing three-file implementation.
Reduce duplication while preserving replay formulas, error checks, and test coverage.
Run the focused Go tests and the declared gate; the launcher handles commits.
Inspected the three Go files and Rust replay rules; the starting implementation has 470 lines.
The focused race test is running; next reduce repeated helper construction without widening tolerances.
Shared the matrix multiplication loop and matrix difference helper; removed duplicate identity construction and inlined replay value checks.
Removed redundant helper smoke tests while retaining all required chamber tests, replay guards, and gate identities; running the reduced implementation next.
Focused race tests pass: both 12-row replays, identities, errors, and both perturbation guards (nine rejected rows each); three Go files now fit 399 lines. Running the full gate.
The three Go files total 399 lines; formatting and diff checks pass. The gate has passed fixture checks, Rust/C lints, and workspace tests and continues through platform checks.
The gate reached Go linting, then staticcheck could not write its default cache; rerunning with XDG and lint caches under /tmp.
Staticcheck found retained replay helpers unused after the smoke-test reduction; added their identity checks to the existing identity test and kept the three files at 398 lines.
Go lint required avoiding a uint-to-int cast and a negated comparison; restored direct checked integer parsing and the Rust error condition, reaching exactly 400 Go lines.
Final: the three Go files total exactly 400 lines. The full gate exited 0 with GATE GREEN; both fixture replays, gate identities, error checks and deliberate perturbation guards pass. The launcher handles commits.
