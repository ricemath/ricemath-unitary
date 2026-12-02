Implement canonical coordinate fidelity functions with stable infidelity.
Start with failing Rust tests; generate independent matrix oracle data.
Keep the assigned file set and run focused tests plus the project gate.
- 2026-12-02T04:00:41Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-4b3be203fa0c4c289157ca1bd6df9ba9.md, tests/canonical_fidelity.rs.
Failing tests confirmed missing APIs; added stable formulas and independent matrix oracle generator.
Focused tests pass in both precisions; adapting generated table function column for the spec gate.
Spec, Rust documentation, formatting and clippy checks pass; fixing generator annotations and line length.
All lint checks pass; full gate is running, including all importing tests and no_std checks.
Complete: GATE GREEN, including default/no_std tests and microcontroller build; generated tables reproduce byte-for-byte.
