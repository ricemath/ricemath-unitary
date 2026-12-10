KEY_TAIL: SVERIF-FIX-R4-1-RANGE-AND-DETERMINISM
TITLE: Prove D3.1 range ends and D4.15 determinism
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2: D3.1 still lacks the range ends of the Euler, special, symunitary, synthesis and operator_schmidt specs; D4.15 proves identical bits for three functions only. No test is ignored for them. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each range_note of the five specs, when a test calls both ends, then the value or error named by the spec is returned.
2. Given fresh inputs for every public function, when each is called twice and on two threads, then the bits are identical.
3. Given the report, when read, then D3.1 and D4.15 are yes or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-2-SYNTHESIS-PROPERTIES
TITLE: Prove D4.16 synthesis properties and D3.12 polish case
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2: D4.16 lacks the synthesis rebuild property; D3.12 has no public input for a non-converging polish. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh unitaries, when synthesis runs, then its result rebuilds the input within the spec bound.
2. Given the public functions that polish, when a test searches for a non-converging input, then it is found or the report states why none exists.

KEY_TAIL: SVERIF-FIX-R4-3-TOLERANCE-AND-TESTS
TITLE: Audit D7.3 tolerances and D7.7 test names
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2: D7.3 has no test that lists tolerance constants against the fixture bounds; D7.7 has no per-module test count check. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the tolerance constants in tests/, when a test scans them, then none is wider than the spec or fixture bound allows.
2. Given `cargo test -- --list`, when counted per module, then no module has zero tests.
3. Given the report, when read, then D7.3 and D7.7 are marked yes.

KEY_TAIL: SVERIF-FIX-R4-4-RX-ONLY-DOCS
TITLE: Reconcile D6.1 and D6.2 for the other functions
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2: D6.1 and D6.2 are reconciled for rx only. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function doc, when a test scans it, then radians, range, f32 policy and locator are present where the spec has them.
2. Given the report, when read, then D6.1 and D6.2 are yes or name the functions that differ.
