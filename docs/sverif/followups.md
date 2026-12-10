KEY_TAIL: SVERIF-FIX-R3-1-ORACLE-STATEMENTS
TITLE: Prove the SKIPPED D2 statements with oracle tests
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2: statements D2.5, D2.7, D2.8, D2.9, D2.10, D2.12, D2.13 and D2.15 are still SKIPPED. No test is ignored for them. Each needs a test that matches the full statement (for example 20 fresh points, d = 2, 4, 8 for the fidelities, numpy cross checks). Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs, then it writes the rows each of the eight statements names (count, dimensions, numpy route).
2. Given the generated rows, when `cargo test --offline --test sverif` runs, then every row passes within its bound in f32 and f64.
3. Given docs/sverif/report.md, when read, then each of the eight statements is marked yes with the test name.

KEY_TAIL: SVERIF-FIX-R3-2-PROPERTY-STATEMENTS
TITLE: Prove the SKIPPED D3 and D4 property statements
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2: statements D3.1, D3.12 (public non-converging polish), D4.1, D4.2, D4.3, D4.5, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.14, D4.15 and D4.16 are still SKIPPED. D4.14 states "squared norm d per column" while a unitary column has squared norm 1; the row records the reading it takes in the report. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh pseudo-random unitaries for d = 2, 4, 8, when the fidelity properties D4.1 to D4.3 run, then they hold within the spec bound.
2. Given fresh inputs, when the round trips D4.8 to D4.11 run, then the rebuilds equal the inputs within the spec bound.
3. Given each spec range_note, when D3.1 calls each end, then the value or error named by the spec is returned.
4. Given the report, when read, then each of these statements is marked yes or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-3-DOCS-AND-AUDITS
TITLE: Close documentation, tolerance and mutant statements
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F2 and F3: D6.4, D6.5, D7.2, D7.3, D7.7 and D7.8 are SKIPPED, and D6.6 is no (PLAN.md needs an owner edit and is not changed here). Mutant reruns need cargo-mutants and are not run in a test. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given spec/*.yaml, when a test scans the citation locators, then each locator is `missing` or marked read.
2. Given docs/c-api.md, docs/wasm.md and docs/python.md, when a test compares them with the binding function lists, then every function is listed.
3. Given tools/oracle/*.py, when a test scans the imports, then no generator imports the crate or calls its binary.
4. Given the report, when read, then D6.6 names the owner edit as the only open step.
