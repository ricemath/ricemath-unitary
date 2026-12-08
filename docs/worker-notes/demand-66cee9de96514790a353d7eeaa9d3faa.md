# Worker notes: UNITARY-MUTANTS-6-DISTANCE-FIDELITY-EULER-ZYZ-LOCAL-WEYL

Plan: read the mutated functions, write tests in tests/mutants_6_distance_fidelity.rs (public API)
and cfg(test) modules for private helpers, list equivalent mutants and TIMEOUT loop limits in
docs/mutants/6-distance-fidelity.md, then run focused tests and tools/gate.sh.
Reference values come from exact mathematics (Pauli/identity gates) or repo fixtures.

- Start: reading src/distance.rs, fidelity.rs, euler_zyz.rs, local.rs, weyl.rs, gates.rs.
