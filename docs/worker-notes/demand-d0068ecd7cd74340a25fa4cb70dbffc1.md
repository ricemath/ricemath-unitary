Implement UNITARY-KRON-FACTOR in the assigned module, test, and spec paths.
Read the repository plan and stub mathematics before writing the implementation.
Start with replay and property tests and confirm that the missing function fails compilation.
Implement the prescribed pivot and SU(2) scaling, then run focused tests and the project gate.
Wrote replay and generic f32/f64 property tests; the focused run fails as required because local::kron_factor is absent. Next implement the documented operation order and reject singular blocks through the residual check.
