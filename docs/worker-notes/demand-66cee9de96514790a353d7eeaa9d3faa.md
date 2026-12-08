# Worker notes: UNITARY-MUTANTS-6-DISTANCE-FIDELITY-EULER-ZYZ-LOCAL-WEYL

Plan: read the mutated functions, write tests in tests/mutants_6_distance_fidelity.rs (public API)
and cfg(test) modules for private helpers, list equivalent mutants and TIMEOUT loop limits in
docs/mutants/6-distance-fidelity.md, then run focused tests and tools/gate.sh.
Reference values come from exact mathematics (Pauli/identity gates) or repo fixtures.

- Start: reading src/distance.rs, fidelity.rs, euler_zyz.rs, local.rs, weyl.rs, gates.rs.
- 2026-12-08T08:51:47Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-66cee9de96514790a353d7eeaa9d3faa.md.
- 2026-12-08T08:52:47Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-66cee9de96514790a353d7eeaa9d3faa.md.
- 2026-12-08T08:54:18Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-66cee9de96514790a353d7eeaa9d3faa.md, src/fidelity.rs, tests/mutants_6_distance_fidelity.rs.
- cargo mutants not permitted; used hand mutants. residual_part killed; product_parts splitter, weyl third+second survive (equivalent). Doc written. Next: gate.
- 2026-12-08T08:56:19Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/mutants/6-distance-fidelity.md, docs/worker-notes/demand-66cee9de96514790a353d7eeaa9d3faa.md, src/fidelity.rs, tests/mutants_6_distance_fidelity.rs.
- 2026-12-08T08:57:20Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/mutants/6-distance-fidelity.md, docs/worker-notes/demand-66cee9de96514790a353d7eeaa9d3faa.md, src/fidelity.rs, tests/mutants_6_distance_fidelity.rs.
- 2026-12-08T08:58:21Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/mutants/6-distance-fidelity.md, docs/worker-notes/demand-66cee9de96514790a353d7eeaa9d3faa.md, src/fidelity.rs, tests/mutants_6_distance_fidelity.rs.
- 2026-12-08T08:59:21Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: docs/mutants/6-distance-fidelity.md, docs/worker-notes/demand-66cee9de96514790a353d7eeaa9d3faa.md, src/fidelity.rs, tests/mutants_6_distance_fidelity.rs.
- 2026-12-08T09:00:22Z launcher: no commit for 60 s; 605 s elapsed. Files changed so far: docs/mutants/6-distance-fidelity.md, docs/worker-notes/demand-66cee9de96514790a353d7eeaa9d3faa.md, src/fidelity.rs, tests/mutants_6_distance_fidelity.rs.
- 2026-12-08T09:01:23Z launcher: no commit for 60 s; 666 s elapsed. Files changed so far: docs/mutants/6-distance-fidelity.md, docs/worker-notes/demand-66cee9de96514790a353d7eeaa9d3faa.md, src/fidelity.rs, tests/mutants_6_distance_fidelity.rs.
- Last: gate GREEN after format fixes; committing. cargo mutants re-run not possible (needs permission).
