KEY_TAIL: SVERIF-FIX-1-INFIDELITY
TITLE: Preserve relative f32 infidelity accuracy for near-equal gates
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D2.14, D2.18). Enable tests/sverif.rs::f1_f32_infidelity_nearly_equal_pair after correcting the near-equal path. Allowed files: src/fidelity.rs, tests/fidelity.rs, tests/sverif.rs, spec/fidelity.yaml. Preserve caller-type policy and independent reference values. Do not widen a tolerance or alter fixtures. Keep tests under one minute, use no whole-board reads, and make no Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generated near-equal f32 inputs, when f1_f32_infidelity_nearly_equal_pair runs in tests/sverif.rs without ignore, then the fixture-derived relative bound holds.
2. Given existing fidelity fixtures, when tests/fidelity.rs runs for both types, then all oracle, upstream and property checks pass without wider bounds.

KEY_TAIL: SVERIF-FIX-2-SEED-CHECKS
TITLE: Complete the seed-function SVERIF checks
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2, seed-function and type statements marked SKIPPED in report.md. Allowed files: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Add the missing seed oracle cases, required fresh sample counts, polar-factor comparisons, downstream sealing check and edge/error assertions. Reuse independent oracle definitions. This row enables no ignored test. Keep each test under one minute, avoid whole-board reads and make no Petri change. Stop at the module boundary and request a dependent continuation if writing exceeds 40 minutes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the seed functions and counts in D2.1 to D2.16, when the generator and tests/sverif.rs run, then each required fresh case is generated independently and checked for both types.
2. Given seed ranges and errors in D3, when the new named tests in tests/sverif.rs run, then argument order, exact boundaries and convergence behavior have observable assertions.
3. Given both original fixture files, when fresh_inputs_are_not_fixture_inputs in tests/sverif.rs runs, then every generated input differs after rounding to each type.

KEY_TAIL: SVERIF-FIX-3-EXTENDED-CHECKS
TITLE: Complete the extended-function oracle checks
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2, D2.17 and extended D3/D4 statements. Allowed files: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Extend fresh generation and replay to the 30 beyond-scope spec functions using their independent oracle modules. Record worst errors per function and the exact source/environment used. This row enables no ignored test. Do not change library code or original fixtures. Keep tests under one minute, avoid whole-board reads and make no Petri change. Create a dependent continuation at a module boundary if writing exceeds 40 minutes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every extended spec function, when tools/sverif/fresh_points.py runs, then it generates the D2.17 count and tests/sverif.rs checks both types with the specified bounds.
2. Given extension endpoints and regime changes, when tests/sverif.rs runs its new named extension cases, then each result or error agrees with the independent definition.
3. Given fresh replay results, when docs/sverif/report.md is read, then every extension function has a measured worst-bound ratio or an explicit source-unavailability SKIPPED reason.

KEY_TAIL: SVERIF-FIX-4-BINDING-CHECKS
TITLE: Complete eligible binding verification
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2, D5 statements marked SKIPPED. Allowed files: tests/sverif.rs, docs/sverif/report.md and the existing replay test files under capi/tests/, wasm/tests/, go/, go/cgo/, python/tests/. Confirm binding-row completion using task-id queries through an authorized task-service session; do not infer completion from absent symbols. Test only surfaces whose implementation work is complete. Limits: tests only. This row enables no ignored test. Use independent fresh points and preserve original fixture bounds. Keep each new test under one minute, avoid whole-board reads and make no Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given completed binding surfaces, when their existing language replay tests run on ten fresh points per eligible function, then outputs agree with Rust and the independent oracle within the declared bounds.
2. Given each eligible binding error mapping, when the named Rust, C, Go, Python or Node error tests run, then reachable variants and detail fields match the contract, and unreachable cases are explicitly documented.
3. Given a function assigned to an open binding row, when docs/sverif/report.md is read, then it is excluded from missing-function findings with the task-id evidence.

KEY_TAIL: SVERIF-FIX-5-DOCS
TITLE: State numeric policies and reconcile release documentation
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3, D6.1, D6.2, D6.6; F2 documentation audit gaps. Allowed files: public-item documentation in src/*.rs, tests/fn_docs.rs, docs/c-api.md, docs/wasm.md, docs/python.md, docs/go.md, README.md, CHANGELOG.md, PLAN.md through a separately authorized owner documentation edit. No algorithm changes. State units, valid range, numeric type policy and honest citation provenance for every function. Do not invent unread locators or change the task plan. This row enables no ignored test. If PLAN.md cannot be edited under the standing plan rule, report that sentence for an owner edit. Keep tests under one minute, avoid whole-board reads and make no Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given public function docs, when tests/fn_docs.rs and documentation tests run, then every function states its f32 computation policy and has a compiling example.
2. Given unread source texts, when tests/fn_docs.rs checks citation metadata, then locators remain explicitly missing and no unread locator is invented.
3. Given implemented functions and bindings, when docs/sverif/report.md is read, then stale future-work sentences are corrected in authorized documents or identified for an owner edit.
