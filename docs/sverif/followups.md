KEY_TAIL: SVERIF-FIX-R2-1-SLICE-POLAR-FACTOR
TITLE: Take the polar factor in slice functions
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2a (D2.19). No test is ignored for it yet: the first step adds an ignored failing test in tests/sverif.rs that scales a unitary by 1 + 0.3 * 2^-10 and compares process_fidelity with the oracle value of the polar factor, then removes the ignore after the fix. Files it may change: src/fidelity.rs, src/distance.rs, tests/fidelity.rs, tests/sverif.rs, spec/fidelity.yaml.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a slightly non-unitary input, when process_fidelity and average_gate_fidelity run in both types, then the result equals the value for the polar factor within the declared bound.
2. Given the existing fidelity fixtures, when tests/fidelity.rs runs, then all checks pass without wider bounds.

KEY_TAIL: SVERIF-FIX-R2-2-QUANTIFIED-ORACLE-COUNTS
TITLE: Add fresh oracle rows for the 26 original functions
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2, D2.x, D3.x and D4.x statements still SKIPPED. The 30 extension functions are now measured (ten rows per function and type, mpmath, numpy and scipy present). The original scope has 110 rows for 18 functions only. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs, then it writes at least ten fresh rows per type for each of the 26 original functions.
2. Given the generated rows, when `cargo test --offline --test sverif` runs, then every row passes within its bound.
3. Given docs/sverif/report.md, when read, then each D2, D3 and D4 statement with full evidence is marked yes.

KEY_TAIL: SVERIF-FIX-R2-3-DOCS-AND-SEALED-TRAIT
TITLE: Close documentation and sealed-trait checks
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (D6.1, D6.2, D6.6, D6.4, D6.5) and D1.7, D1.15. Only rx is reconciled. Files it may change: src/*.rs documentation comments, tests/fn_docs.rs, tests/sverif.rs, docs/sverif/report.md. PLAN.md needs an owner edit and is not changed.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function, when tests/fn_docs.rs runs, then its doc states the f32 policy and a citation locator or `missing`.
2. Given a downstream crate that implements the Float trait, when it is compiled in a test, then compilation fails.
3. Given a module-by-module checklist in docs/sverif/report.md, when read, then each module is marked checked.

KEY_TAIL: SVERIF-FIX-R2-4-AUDITS-AND-GATE
TITLE: Complete cfg, mutant and gate audits
SIZE: m
DEPENDS_ON: none
TEXT:
Findings D7.2, D7.3, D7.4, D7.7, D7.8 and D3.12. Mutant reruns were not measured; the XLL Wine step needs a writable runtime on the check machine. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all binding crates, when an audit test lists every cfg and ignore, then each ignore names an open finding.
2. Given docs/mutants, when the report is read, then each mutant statement has a measured result or a reason.
3. Given a writable Wine runtime, when tools/gate.sh runs, then the last line is GATE GREEN.
