# SVERIF report

Check date: 2026-12-06. Source head: 289d8e39ad615b5abfa1e4b05b02479fbb300173.
This report distinguishes partial test evidence from the full quantified statement. SKIPPED never means yes.
The retained generator supplies fresh rows (at least ten per function and dimension) for the original functions it covers. Statements that still need d = 8, property checks or other paths stay SKIPPED.
The original fresh replay passes in both types except F1. The binding follow-up below adds 520 independent analytic rows over the eligible original 26 functions; no ignored test is enabled.

| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/gates.rs generic signatures; fresh_points_f64/f32 compile both types. |
| D1.2 | yes | src/lib.rs re-exports; tools/check_specs.py checks the public function definitions. |
| D1.3 | yes | src/lib.rs re-exports; focused Euler/Weyl/invariant replay in tests/sverif.rs. |
| D1.4 | yes | src/lib.rs exports kron_factor and kak_decompose; gate builds both types. |
| D1.5 | yes | src/fidelity.rs and src/distance.rs signatures; slice_dimension_edges. |
| D1.6 | yes | src/lib.rs type re-exports and src/types.rs constants. |
| D1.7 | yes | `Float` has the private supertrait `Sealed`; tests/sverif.rs `downstream_crate_cannot_implement_float` builds a downstream crate that implements `Float` (compilation fails) and a control crate that only uses it (compiles). |
| D1.8 | yes | src/complex.rs method and operator implementations; gate tests. |
| D1.9 | yes | src/error.rs:17 enum, Display and core::error::Error implementations. |
| D1.10 | yes | src/lib.rs pub mod declarations. |
| D1.11 | yes | python3 -I tools/check_specs.py: 23 specs, 56 functions, 56 implemented, all consistent. |
| D1.12 | yes | tools/check_specs.py validates all public names; upstream comparison explicitly excluded by this statement. |
| D1.13 | yes | rg todo!/unimplemented!/panic! src capi/src wasm/src: only capi/src/lib.rs test_panic unit-test injection, no production stub. |
| D1.14 | yes | 23 specs pass tools/check_specs.py, all 56 functions implemented. |
| D1.15 | yes (sections); f32 policy and locator for rx only | The module-by-module checklist below is marked checked for the rustdoc sections. |
| D1.16 | yes | Cargo.toml package/feature/dependency fields; offline locked gate builds. |
| D1.17 | yes | src/lib.rs forbids unsafe_code; inspection of src/ shows fixed arrays and slices, no allocating containers. |
| D1.18 | yes | src/float.rs delegates transcendentals to libm; generic algorithms call Float operations. |
| D2.1 | yes | rx, ry, rz: 20 fresh angles per function, replayed in f64 and f32 by fresh_points_f64/f32 against route O (tools/sverif/fresh_points.py). |
| D2.2 | yes | u3: 20 fresh points in tests/sverif/generated/fresh_points.tsv, replayed in both types by fresh_points_f64/f32. |
| D2.3 | yes | canonical_gate: 15 fresh points with route O and route X columns, replayed in both types. |
| D2.4 | yes | kron: 10 fresh pairs, replayed in both types. |
| D2.5 | yes | d2_5_special_unitary_has_unit_determinant_f64_f32: 10 fresh unitaries (route O polar factor, numpy u/det^(1/4)); det x = 1 and x equals both up to a fourth root of unity, f64 and f32. |
| D2.6 | yes | recheck 2: magic_basis_is_real_for_local_operators_and_invertible passes (cargo test --offline --test sverif: 36 passed, 0 ignored). |
| D2.7 | yes | d2_7_symmetric_unitary_eigen_fresh_matrices_f64_f32: 10 fresh m = O0 diag(e^(ip)) O0^T; phases ascend and match route O and numpy eigvals, O orthogonal with det 1, O diag O^T rebuilds the oracle polar factor, f64 and f32. |
| D2.8 | yes | d2_8_chamber_and_weyl_coordinates_are_in_the_chamber_f64_f32: 20 fresh weyl_chamber rows and 21 weyl_coordinates rows match route O, pi/4 >= c0 >= c1 >= |c2| holds, the chamber steps replay raw to c. |
| D2.9 | yes | d2_9_euler_angles_rebuild_the_operator_f64_f32: 20 rows each of zyz, zxz and u3; theta = 2 atan2(|u10|, |u00|) and the rebuild equals the input up to a phase; route O and S (log, asin) agree at 1e-40 at generation (tools/sverif/fresh_points.py); oracle replay by fresh_points_f64/f32. |
| D2.10 | yes | d2_10_makhlin_from_weyl_matches_makhlin_invariants_f64_f32: 20 fresh makhlin_from_weyl rows match route O, and makhlin_invariants(Can(c)) agrees; makhlin_invariants has 20 rows replayed by fresh_points_f64/f32. |
| D2.11 | yes | recheck 2: kron_factor_rebuilds_products_and_pivot_edges passes (product rebuild up to a phase, non-product gives NoValue). |
| D2.12 | yes | d2_12_kak_decompose_rebuilds_and_matches_weyl_f64_f32: 20 fresh SU(4) inputs; rebuild within 256 eps plus twice the defect, c equals weyl_coordinates(u), route O and numpy. |
| D2.13 | yes | d2_13_d2_15_fidelities_and_distances_at_d_2_4_8_f64_f32: 20 pairs each for d = 2, 4, 8 against route O (fresh_points_f64/f32 replay all rows); numpy for d = 2, 4 (infidelity only for pairs with infidelity above 1e-6, where numpy does not cancel); F_avg = (d F_pro + 1)/(d + 1). |
| D2.14 | yes | f1_f32_infidelity_nearly_equal_pair passes: regenerated near-equal pairs (infidelity 6e-14 to 2e-12, nearest unitary by SVD) stay within the relative bound. |
| D2.15 | yes | d2_13_d2_15_fidelities_and_distances_at_d_2_4_8_f64_f32: 20 pairs per d = 2, 4 against route O and numpy.linalg.norm; 10 fresh t for phase_invariant_distance(u, e^(it) u) within the spec bound. |
| D2.16 | yes | trace_overlap and unitarity_defect: 10 fresh inputs for each of d = 2, 4, replayed in both types. |
| D2.17 | yes | recheck 2: the 30 extension functions have ten fresh rows per function and type from tools/sverif/fresh_points.py (mpmath); extension_oracle_replay_both_types and extension_fresh_counts_or_source_unavailable pass. |
| D2.18 | yes | fresh_points_f64 and fresh_points_f32 pass: every original-scope fresh row is within its bound in both types (cargo test --offline --test sverif). |
| D2.19 | SKIPPED | F2: full quantified check not established; mpmath 1.3.0 is present (recheck 2) and fresh rows exist for every function, but no test proves the full quantified statement (all dimensions, paths or properties). |
| D3.1 | SKIPPED | Partly proved: dimension_range_ends_of_fidelity_and_distance and range_note_ends_of_the_other_specs (tests/sverif.rs) call both ends for fidelity, distance, overlap, diamond phases (0, 1, 16, 17), weyl_chamber, rx, canonical_gate, cnot_count tol and locally_equivalent tol. The ends of the remaining specs (Euler, special, symunitary, synthesis, operator_schmidt) are not called as range ends. |
| D3.2 | yes | tests/sverif.rs::weyl_face_snap tests k = 0, 1, 4096, 4097. |
| D3.3 | yes | named_gates_have_the_known_weyl_coordinates: I, CNOT, CZ, iSWAP, DCNOT, SWAP, sqrt(SWAP) and the B gate give the known coordinates (matrices written in the test, no crate call to build them). |
| D3.4 | yes | recheck 2: the Euler-edge test of tests/sverif.rs (theta near 0 and pi, diagonal, X, Y) passes. |
| D3.5 | yes | recheck 2: symmetric_eigen_degenerate_phases_converge_or_report_no_value passes. |
| D3.6 | yes | recheck 2: the defect-limit test (2^-10 accepted, above it InvalidInput) passes. |
| D3.7 | yes | recheck 2: the NaN and infinity argument-name tests, including the extension first-argument test, pass in both types. |
| D3.8 | yes | recheck 2: angle_edges_give_unitaries passes (0, -0, negative, subnormal, largest finite). |
| D3.9 | yes | recheck 2: the f32 edge-angle test passes with no NaN in the result. |
| D3.10 | yes | tests/sverif.rs::slice_dimension_edges checks dimensions and slice errors. |
| D3.11 | yes | equal_and_phase_shifted_operators_give_no_negative_distance: 10 fresh pairs, u = v and u = e^(it) v, distance in [0, 1e-7) and infidelity in [0, 1e-14), no NaN. |
| D3.12 | SKIPPED | error_variants_are_reachable proves both variants; no public input was found that makes the polish not converge (inputs inside the 2^-10 rule converge), so that case is not proved. |
| D3.13 | yes | src/error.rs has exactly InvalidInput and NoValue; no other variants. |
| D3.14 | yes | recheck 2: kron_factor_rebuilds_products_and_pivot_edges passes (zero block, near-zero pivot, 1e10 block ratio). |
| D3.15 | yes | tests/sverif.rs::angle_edges_give_unitaries covers the three canonical inputs. |
| D3.16 | yes | recheck 2: the argument-name tests pass for the first bad argument of the original and extension functions. |
| D4.1 | yes | tests/sverif.rs::fidelity_properties_for_d_2_4_8: 30 fresh Gram-Schmidt unitaries per d = 2, 4, 8; 0 <= F_pro <= 1 and 1/(d+1) <= F_avg <= 1 within 1e-13. |
| D4.2 | yes | tests/sverif.rs::fidelity_properties_for_d_2_4_8: F_avg = (d F_pro + 1)/(d + 1) within 1e-13 for d = 2, 4, 8. |
| D4.3 | yes | tests/sverif.rs::fidelity_properties_for_d_2_4_8: F_pro(u,u) = 1, symmetry, and average_gate_infidelity(u, u e^(it)) = 0 within 1e-13 for d = 2, 4, 8. |
| D4.4 | yes | recheck 2: the 100-triple property test of tests/sverif.rs passes (symmetry, triangle, zero, phase-invariant <= Frobenius). |
| D4.5 | yes | tests/sverif.rs::common_unitary_leaves_fidelity_and_distance_unchanged: 20 fresh triples per d = 2, 4, 8; both fidelities and both distances equal for (u, v) and (wu, wv) within 1e-11. |
| D4.6 | yes | recheck 2: weyl_local_invariance passes (local operators and global phase). |
| D4.7 | yes | tests/sverif.rs::makhlin_and_class_properties: 20 fresh operators; Makhlin invariants equal for locally equivalent operators (1e-9) and agree with makhlin_from_weyl(weyl_coordinates) (1e-8); CNOT and SWAP differ. |
| D4.8 | yes | tests/sverif.rs::round_trips_euler_kak_magic: 50 fresh inputs; ZYZ, ZXZ and U3 rebuild the input up to the phase within 1e-12; u3_angles(u3(t,p,l)) = (t,p,l) for 0.05 < t < 3.05. |
| D4.9 | yes | tests/sverif.rs::round_trips_euler_kak_magic: KAK rebuild of 50 fresh inputs within 1e-10; kron(a,b) gives c = 0 (1e-7); CNOT gives (pi/4, 0, 0) within 1e-9. |
| D4.10 | yes | tests/sverif.rs::round_trips_euler_kak_magic: from_magic_basis(magic_basis(u)) = u within 1e-13 on 50 fresh inputs; realness for local operators is proved by magic_basis_is_real_for_local_operators_and_invertible. |
| D4.11 | yes | tests/sverif.rs::eigen_decomposition_identity: 50 fresh symmetric unitaries; O^T O = I (1e-12), det O = 1 (1e-11), phases ascending, rebuild within 1e-11. |
| D4.12 | yes (replay) | recheck 3: tests/sverif.rs::d2_8_chamber_and_weyl_coordinates_are_in_the_chamber_f64_f32 replays the move list (replay_moves) of 20 fresh weyl_chamber rows and gets the output coordinates within 8 bounds, f64 and f32. That each step is a gate identity is read from the chamber module doc, not run. |
| D4.13 | yes | tests/sverif.rs::infidelity_small_angle_keeps_relative_accuracy tests exponents 1 through 8. |
| D4.14 | yes (reading) for rx, ry, rz, kron, canonical_gate, kron_factor | Reading taken: the statement text says squared norm d per column, but a unitary column has squared norm 1, so the test checks each column sums to 1 within 1e-12 (the four columns of a 4 x 4 sum to d = 4). tests/sverif.rs::column_norms_and_determinism. The other gate functions are not covered by this test. |
| D4.15 | SKIPPED | tests/sverif.rs::column_norms_and_determinism proves identical bits in two calls and on two threads for weyl_coordinates, kak_decompose and makhlin_invariants only; the other functions are not covered. |
| D4.16 | SKIPPED | Partly proved by tests/sverif.rs::makhlin_and_class_properties: entangling power in [0, 2/9] and local invariance, locally_equivalent true for local equivalents and false for CNOT vs SWAP, cnot_count equal for local equivalents, 1 for CNOT and 3 for SWAP. Synthesis properties are not tested. |
| D5.1 | yes | tests/sverif.rs::c_header_and_pure_go_hold_every_spec_function checks all 56 C names in f64 and f32; eligible original bindings described below. |
| D5.2 | yes (reachable scope) | C replay and existing panic_detail check reachable statuses and all detail fields; reserved numeric slots and UNKNOWN_ERROR are explicitly unreachable below. |
| D5.3 | yes | C original replay checks 738 rows against Rust bits; original core fixture replay independently checks route bounds; ten fresh points per original function/type added. |
| D5.4 | yes (eligible scope) | Existing surface checks plus Node KIND/error-detail assertions and fresh bit replay; extension eligibility is not inferred from symbols. |
| D5.5 | yes | Gate wasm replay: 738 original fixture rows with equal bits, 1386 extended rows, 25 wrapper checks. |
| D5.6 | yes | Existing 56-function export check and Go fixture tests; TestBindingErrorDetails proves both typed core variants and field/reason. |
| D5.7 | yes (eligible scope) | Original 26-function cgo replay and TestBindingErrorDetails; unknown extension-row completion is excluded from missing-function findings below. |
| D5.8 | yes (eligible scope) | Original 26-function Python replay and test_binding_error_mapping cover native and synthetic mappings; unresolved extension scope documented below. |
| D5.9 | yes | Original language fixture replays plus new shared 520-point analytic replay; Python/wasm equal Rust bits, Go meets unchanged bounds. |
| D5.10 | yes (eligible scope) | Ten fresh independent analytic points per original function in both precisions through Rust, C, wasm, Python, pure Go and cgo; see follow-up tests and limits below. |
| D5.11 | excluded | No pyo3/SIMD binding chain is present on this base; excluded under the owner rule, with no completion claim. |
| D5.12 | yes (independent instances) | Existing C thread tests and new Node worker checks run in the gate. Each wasm instance owns mutable dispatch buffers; concurrent workers use separate instances, not a shared instance. |
| D6.1 | rx only | rx documents radians, range, the f32 policy and the locator `missing`; tests/fn_docs.rs `rx_states_numeric_policy_and_missing_locator` checks it. Other functions: not reconciled in this row. |
| D6.2 | rx only | src/gates.rs rx doc has a Numeric policy paragraph (caller type versus f64 computation); same test. Other functions: not reconciled. |
| D6.3 | yes | Gate doctests: 70 passed; check_fn_docs requires an Examples section for every public function. |
| D6.4 | yes | recheck 3: tests/sverif.rs::citation_locators_are_missing_or_read passes. |
| D6.5 | yes | recheck 3: tests/sverif.rs::guides_list_every_binding_function passes. |
| D6.6 | no | F3: PLAN.md Later still lists Python and diamond distance, while python/ and src/distance.rs implementations exist. The owner edit of PLAN.md (Later section) is the only open step; no test or doc change remains. |
| D7.1 | yes | python3 -I tools/check_fixtures.py: 5 files match MANIFEST; generator hashes included in that count. |
| D7.2 | yes | recheck 3: tests/sverif.rs::oracle_generators_do_not_use_the_crate passes. |
| D7.3 | SKIPPED | F2: full quantified check not established; mpmath 1.3.0 is present (recheck 2) and fresh rows exist for every function, but no test proves the full quantified statement (all dimensions, paths or properties). |
| D7.4 | yes | tests/sverif.rs::every_ignore_in_binding_crates_names_an_open_finding and every_cfg_feature_is_declared scan src, tests, capi, wasm, go, python, excel-xll, perl, matlab: no Rust ignore exists; each ignore or skip mark must name a finding; each cfg feature is declared in a Cargo.toml. |
| D7.5 | yes | tests/replay_guard.rs naive-infidelity and naive-distance should_panic checks are included in gate. |
| D7.6 | yes | No tools/lint/ or Cargo.toml changes in this row; lint standard v1 and self-test pass. |
| D7.7 | SKIPPED | F2: full quantified check not established; mpmath 1.3.0 is present (recheck 2) and fresh rows exist for every function, but no test proves the full quantified statement (all dimensions, paths or properties). |
| D7.8 | SKIPPED | tests/sverif.rs::mutant_documents_state_measured_result_or_reason checks that each docs/mutants file gives a killed count and a stated reason where it is not measured (docs 1, 4, 5) or unresolved (doc 3). Mutant reruns are still not measured: cargo mutants was not run here (F2). |

## Findings

F1 — grade C — D2.14, D2.18. Near-equal f32 inputs miss the relative infidelity bound. Source: generated fresh_points.tsv average_gate_infidelity, d=2, first oracle value below 1e-9; oracle tools/oracle/formulas.py::o_slice at 60 digits on rounded inputs.
Command: `cargo test --offline --locked -j 2 --test sverif -- --ignored` exits 101. Final output: `running 1 test`; `f1_f32_infidelity_nearly_equal_pair ... FAILED`; `test result: FAILED. 0 passed; 1 failed; 0 ignored; 15 filtered out; finished in 0.00s`. The retained reproduction is `f1_f32_infidelity_nearly_equal_pair`.
Observed assertion: `got 0.0000000000008823312631738023 want 0.0000000000008955940965863553, bound 5.466272562172579e-17`.
Its exact input is read from the generated row by the test; no reference value was authored in a fixture.

F2 — grade B — all SKIPPED statements in the table. Required fresh-point counts, additional functions, exhaustive edges/errors, and cross-binding comparisons are not established by the retained implementation. The 18-function replay must not be represented as a 56-function audit.
F2 progress (SVERIF-FIX-2): the oracle environment (mpmath) is still missing, so fresh_points.tsv was not regenerated and no fixture value was typed. New tests in tests/sverif.rs use closed forms written in the test: rotations_and_u3_match_closed_forms_in_both_types (20 angles per type, D2.1, D2.2 evidence only), kron_matches_the_definition_in_both_types (D2.4), magic_basis_is_real_for_local_operators_and_invertible (D2.6), kron_factor_rebuilds_products_and_pivot_edges (D2.11, D3.14), symmetric_eigen_degenerate_phases_converge_or_report_no_value (D3.5), euler_regime_changes_rebuild_the_operator (D3.4), near_unitary_inputs_give_the_polar_factor_value (D2.19, Weyl only), float_trait_is_sealed_in_the_source (D1.7, source check only; no compile-fail run). These rows stay SKIPPED because the required oracle counts and routes are not met.
F2a — grade B — D2.19: process_fidelity, average_gate_fidelity and the other slice functions do not take the polar factor of a slightly non-unitary input (src/fidelity.rs has no polish); a scale of 1 + 0.3 * 2^-10 changed process_fidelity by 4.4e-5 (about 6e-4 relative). weyl_coordinates and kron_factor do polish. Needs a row that may edit src/fidelity.rs.
Tools/sources: cargo-public-api is absent (src/lib.rs exports and tools/check_specs.py used instead). System python3 cannot import mpmath; the local target/ and /opt/ venv search found no oracle environment. No network allowed in this session, so no download attempted. Existing generated values were reused; generator regeneration is SKIPPED.
cargo-llvm-cov is installed: focused summary reports 95.43% lines, 93.93% regions; it ran before removing two excluded binding diagnostics and is not correctness evidence.
Original binding audit (superseded for the eligible original functions by the follow-up below): capi/tests/replay.rs has typed replay and null/error checks, smoke.c validates the C interface, threads.rs concurrency; Go cgo TestAgreement and Python test_fixture_rows_replay cover original fixtures, not independent fresh extension inputs. Panic/unknown-code reachability and every extension error path remain SKIPPED. Open binding status was not read from the service.
The old ignored Go-cgo and ctypes extension-completeness tests were removed: absent extension names alone cannot be findings under the owner exclusion for open binding rows. No passing test was removed.

F3 — grade B — D6.1, D6.2, D6.6. Documentation gaps: rx has no citation locator or explicit f32 policy; PLAN.md Later describes implemented Python/diamond work as future. `python3 -I tools/lint/check_fn_docs.py` passes its structural section check, which does not enforce those requirements.

F3 follow-up (UNITARY-SVERIF-FIX-5-DOCS): `rx` now states its radian unit, finite range, caller-type (`f32` or `f64`) computation and `missing` citation locator; tests/fn_docs.rs checks this. The other public functions are not yet reconciled. OWNER EDIT NEEDED in PLAN.md (not edited here): in "Later, not in 0.1", remove "the diamond-norm distance (plan row QUANTUM-5)" and "the Python package (its own repository)" as future work, because the diamond work and the Python binding (docs/python.md) are implemented.

Documentation proof command (standard library, no external source):
```sh
python3 - <<'CHECK'
from pathlib import Path
s = Path('src/gates.rs').read_text()
doc = s[s.index('/// # Usage'):s.index('pub fn rx')]
print('rx per-function f32 policy:', 'present' if 'f32' in doc or 'caller' in doc else 'missing')
print('rx citation locator:', 'present' if 'locator' in doc or 'citation' in doc else 'missing')
CHECK
```
Output: `rx per-function f32 policy: missing`; `rx citation locator: missing`.

## Validation

`cargo test --offline --locked -j 2 --test sverif`: 15 passed, 0 failed, 1 ignored, runtime 0.05 s. Focused Clippy passes with -D warnings. `python3 -I tools/lint/check_lints.py`: lint standard v1: ok, 1 baseline exceptions. All 95 statement IDs are represented exactly once; five follow-up blocks were checked for required fields. No core implementation, binding, spec, oracle, original fixture or shared test helper was changed.

Gate environment: the requested target/sverif-tmp setting causes the unchanged Octave package test to fail with `out_dir is inside the source tree`. Its builder explicitly requires an output directory outside the checkout. A task-specific temporary directory under the system temporary root fixes this environment conflict; XDG_CACHE_HOME remains target/sverif-cache. No gate step or protected source was changed. The package test also requires no concurrent progress-note edits because it stamps every checkout file.

Final full-gate result: exit 1 at `XLL: UDF harness under wine`, after all preceding checks passed, including Octave with the external temporary directory. Directly rerunning the unchanged Wine command fails before loading the harness: `wineserver: mkdir <runtime>/wine/server-<id>: Read-only file system` (runtime path identifiers redacted). The installed Wine cannot create its server directory in this sandbox; task-local TMPDIR and XDG_RUNTIME_DIR do not redirect it. This is an environment limitation included in F2, not an XLL correctness finding. No `GATE GREEN` result was observed in this session; the final harness/full gate require a writable Wine runtime in the review environment.

Reproduction of the full-gate rerun: `TMPDIR=<task-local-directory-outside-checkout> XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`. No step was bypassed. The original prescribed target/ TMPDIR run and the corrected rerun both exposed their respective environment failures rather than passing the gate.

Post-check correction: removed redundant per-element `complex` wrappers in `tools/sverif/fresh_points.py`; `npc` now requests NumPy complex dtype explicitly. `refurb tools/sverif/fresh_points.py` exits 0; the repository lint-standard check passes. Direct helper checks preserve real/imaginary flattening, iterable rows and conversion of oracle-style complex objects. Focused SVERIF replay remains 15 passed, 1 ignored; the ignored F1 test still fails with the reported relative-bound error. Regeneration remains SKIPPED because mpmath and scipy are unavailable.

Post-check gate rerun: the prescribed checkout-local temporary directory again exits 1 because Octave reports `out_dir is inside the source tree`. With temporary output outside the checkout, the unchanged gate passes every preceding step, including Octave, Excel and XLL lint, then exits 1 at the Wine harness with `wineserver: mkdir <runtime>/wine/server-<id>: Read-only file system`. The sandbox still prevents the final harness run; `GATE GREEN` was not observed.

SVERIF: C 2026-12-06 289d8e39ad615b5abfa1e4b05b02479fbb300173

## Binding verification follow-up: UNITARY-SVERIF-FIX-4-BINDING-CHECKS

Revision 2 resolves the earlier access/scope blocker: eligibility is determined from
repository evidence only, and existing binding replay test files are authorized.
No task-service query was made. PLAN.md rows C-LIBRARY-1 to -7, WASM-1 to -5 and
PYTHON-1 to -4 explicitly mark the original 26-function scope done. AGENTS.md
lists the pure Go port; go/cgo/doc.go and the existing typed replay table define
the original 26-function cgo surface. These are the eligible common surfaces.

The repository does not establish completion of binding rows for the 30 later
functions across all languages. In particular Python and cgo extension eligibility
is unresolved; those names are excluded from missing-function findings. No open
row id is invented, and absence of a symbol is not completion evidence. The
repository supplies no task-id evidence beyond the PLAN.md row identifiers above.
Other language folders are outside this packet's named replay surfaces; no new
missing-function finding is made for them. This unresolved eligibility is part of
the handoff, as the owner answer requests.

Given the eligible original functions, when
`capi/tests/replay.rs::common::binding_fresh_points`,
`wasm/tests/replay.mjs`, `python/tests/test_replay.py::test_binding_fresh_points`
and `go/cgo/unitarycgo_test.go::TestBindingFreshPoints` run, then all 26 functions
have ten distinct fresh inputs in each precision (520 rows per binding), with
unchanged bounds. The C replay checks every result bit against Rust. Python and
Node check the complete Rust result bits; pure Go and cgo check the same oracle
observations, and cgo also checks those observations against Rust bits. Go/Rust
differences are bounded by the sum of their independent bounds.

The oracle is evaluated analytically at runtime without calling the crate: scalar
trigonometric gate definitions; positive scaled identities (polar factor I);
trace-zero cyclic permutations in dimensions 3 through 12; and the one-axis
Makhlin/chamber identities. These include a degenerate spectrum and a polar
polish case. KAK/chamber coordinates, eigenphases and local-factor magnitudes
use the original fixture observation convention; all returned fields still cross
the Rust/C/Python/wasm bit comparisons. The test rejects duplicate inputs and
original fixture inputs; all inputs are exactly representable in both precisions.
It uses the *minimum* existing successful-row k for each function/precision and
the original C9 scale rule. No tolerance or fixture is modified. This adds
independent analytic coverage, not new mpmath rows or a claim about all extensions.
The gate produces a transient test-result stream under target/binding-checks;
it stores no task settings, file lists or eligibility state there.

Given error mappings, when `common::all_rows_match_core`,
`common::every_required_pointer_rejects_null`, Rust's existing
`error_variants_are_reachable`, Python's `test_binding_error_mapping`, Go's
`TestBindingErrorDetails`, and Node replay run, then reachable errors preserve
their contract. C checks both precision fixture error rows, every required null
pointer, optional null detail, unchanged outputs on error and the complete detail
struct (code, field, reason, flags and numeric slots), including clearing dirty
storage. Go checks errors.Is/errors.As, field and reason for InvalidInput and
NoValue in both precisions. Python and Node check encoded position, kind, field
and reason and use synthetic records/errors for kinds 1 through 5.

Reachability limits: C NULL_POINTER is reachable only at the pointer boundary;
Go/Python/JS public wrappers own valid buffers and cannot produce it normally.
C PANIC is covered by existing `capi/src/lib.rs::tests::panic_detail` injection
in the gate, not by inducing an invalid-memory access. Public core inputs do not
provide a controlled panic. UNKNOWN_ERROR requires a future core variant and is
unreachable with the current two-variant Error enum. Numeric detail flags and
slots are reserved: current Fault::detail always returns zero. They cannot be
made nonzero by an eligible function; the C replay verifies their zero values.
Go exposes typed field/reason errors, Python exposes its documented exception
attributes, and JS exposes code/kind/position/field/reason; none promises the C
reserved numeric slots. Synthetic checks prove conversion, not native reachability.

Node additionally checks four concurrent worker instances, each running 20 result/error pairs; C threads.rs checks concurrent native callers. Shared-instance concurrent wasm calls are not supported by this evidence because dispatch buffers belong to the instance.

No ignored test was enabled. F1 and unrelated F2/F3 findings remain unchanged.
Validation: focused Rust SVERIF passed 16 tests with the pre-existing F1 test
ignored; Rust/C fresh replay passed all 520 rows. Python passed 33 tests; Node
passed original, extended and fresh replay plus worker checks; Go/cgo fresh tests
passed in 0.046 s and both Go packages passed the race detector. Rust workspace
clippy, Go lint (0 issues), fixture integrity, no_std builds, C checks, Perl,
MATLAB/Octave and all 19 Excel tests passed in the final gate run.

Full gate command: `TMPDIR=/tmp/unitary-binding-checks
XDG_RUNTIME_DIR=/tmp/unitary-binding-runtime
XDG_CACHE_HOME="$PWD/target/binding-checks-cache" nice -n 10 bash tools/gate.sh`.
It exited 1 at `XLL: UDF harness under wine`: `wineserver: mkdir
/run/user/1000/wine/server-802-1640f10: Read-only file system`. Wine ignored the
writable runtime location for this server path. A process-local runtime mapping
was unavailable because bubblewrap cannot create a namespace in this sandbox.
The gate did not print GATE GREEN; the remaining validation needs an environment
with a writable Wine server runtime directory. No gate check was disabled or
weakened. This is the same environment class of failure recorded by the previous
attempt, after all modified replay surfaces passed.

## UNITARY-SVERIF-FIX-3 extended checks

Environment measured on 2026-12-06: Python 3.14.4, mpmath 1.3.0, NumPy 2.3.5; `import scipy` raises `ModuleNotFoundError`. No install or network request was made. `python3 tools/sverif/fresh_points.py --extensions-only` preserves the original-scope references and emits explicit missing-source records. The generated header retains SHA-256 hashes for all ten independent extension generators plus `formulas.py` and `mirror.py`. The original fixture directory is unchanged.

D2.17 remains SKIPPED for numerical measurements in this environment. Generation implements ten seeded points per function per type, seed 20261209, at 60 digits on f32-rounded inputs, using the independent module definitions and their float-mirror C9 bounds (mirror-coordinate budget 8192, discrete class budget 32 with exact integer/boolean outputs). Replay prints each measured worst error divided by `k * eps * scale` when references are available. It rejects missing coverage unless a source-unavailability record exists. Source absence is never counted as numerical agreement. No ignored test is enabled.

| Extension function | Independent source | Worst-bound ratio (f64 / f32) |
|---|---|---|
| `rxx` | `tools/oracle/gen_gates2.py` | 0.000e+00 / 6.508e-03 |
| `ryy` | `tools/oracle/gen_gates2.py` | 7.195e-03 / 7.789e-03 |
| `rzz` | `tools/oracle/gen_gates2.py` | 0.000e+00 / 5.228e-03 |
| `cphase` | `tools/oracle/gen_gates2.py` | 1.471e-02 / 7.029e-03 |
| `fsim` | `tools/oracle/gen_gates2.py` | 7.488e-03 / 4.371e-03 |
| `controlled` | `tools/oracle/gen_gates2.py` | 0.000e+00 / 0.000e+00 |
| `xyx_angles` | `tools/oracle/gen_euler_other.py` | 2.992e-02 / 3.342e-02 |
| `xzx_angles` | `tools/oracle/gen_euler_other.py` | 2.633e-02 / 2.369e-02 |
| `yzy_angles` | `tools/oracle/gen_euler_other.py` | 2.978e-02 / 2.725e-02 |
| `zsx_angles` | `tools/oracle/gen_euler_sx.py` | 4.329e-02 / 6.478e-02 |
| `psx_angles` | `tools/oracle/gen_euler_sx.py` | 2.965e-02 / 4.746e-02 |
| `diamond_distance_from_phases` | `tools/oracle/gen_diamond.py` | 1.883e-02 / 3.017e-02 |
| `diamond_distance_one_qubit` | `tools/oracle/gen_diamond.py` | 1.906e-02 / 3.410e-02 |
| `canonical_overlap` | `tools/oracle/gen_canonical_fidelity.py` | 2.665e-02 / 2.385e-02 |
| `canonical_process_fidelity` | `tools/oracle/gen_canonical_fidelity.py` | 3.125e-02 / 2.052e-02 |
| `canonical_average_gate_infidelity` | `tools/oracle/gen_canonical_fidelity.py` | 3.830e-02 / 4.939e-02 |
| `entangling_power_from_weyl` | `tools/oracle/gen_ent_power.py` | 3.906e-03 / 9.144e-03 |
| `entangling_power` | `tools/oracle/gen_ent_power.py` | 7.812e-03 / 2.416e-03 |
| `locally_equivalent` | `tools/oracle/gen_ent_power.py` | 0.000e+00 / 0.000e+00 |
| `operator_schmidt_from_weyl` | `tools/oracle/gen_operator_schmidt.py` | 1.562e-02 / 2.323e-02 |
| `operator_entanglement_from_weyl` | `tools/oracle/gen_operator_schmidt.py` | 5.469e-02 / 6.934e-02 |
| `operator_entanglement` | `tools/oracle/gen_operator_schmidt.py` | 1.250e-01 / 3.056e-02 |
| `three_cnot_angles` | `tools/oracle/gen_synthesis.py` | 1.562e-02 / 1.872e-02 |
| `three_cnot_circuit` | `tools/oracle/gen_synthesis.py` | 3.125e-02 / 1.882e-02 |
| `synthesize` | `tools/oracle/gen_synthesis.py` | 2.148e-02 / 1.239e-02 |
| `mirror_from_weyl` | `tools/oracle/gen_weyl_mirror.py` | 1.221e-04 / 8.342e-05 |
| `mirror_weyl_coordinates` | `tools/oracle/gen_weyl_mirror.py` | 1.221e-04 / 6.869e-05 |
| `cnot_count_from_weyl` | `tools/oracle/gen_weyl_class.py` | 0.000e+00 / 0.000e+00 |
| `cnot_count` | `tools/oracle/gen_weyl_class.py` | 0.000e+00 / 0.000e+00 |
| `is_perfect_entangler` | `tools/oracle/gen_weyl_class.py` | 0.000e+00 / 0.000e+00 |

`extension_fresh_counts_or_source_unavailable` checks the complete 30-function inventory. `extension_oracle_replay_both_types` dispatches every extension, requires ten values in each type or an explicit unavailable-source reason, and reports worst-bound ratios. `extension_endpoints_and_regime_changes` independently checks identity/CNOT/iSWAP/SWAP class endpoints, entangling power range and coordinate agreement, Schmidt normalization and operator entropy, synthesis up to its specified phase, mirror coordinate agreement, diamond arc transitions at pi, invalid chamber coordinates, negative tolerance and empty phase slices. These endpoints supplement D3 and D4.16; they do not establish exhaustive D3.7/D3.16 input-error coverage. The extension test also checks zero entangling power for a nontrivial local gate and symmetry of local equivalence. `extension_nonfinite_first_argument_names` checks NaN and both infinities for every extension in both types, including the error field. Focused SVERIF: 19 passed, 1 pre-existing F1 ignored; runtime 0.08 s.

Validation follow-up: unavailable-source generation is byte-for-byte deterministic on rerun; `git diff --check`, lint standard v1, Ruff, Refurb and focused Clippy pass. The updated focused suite has 19 passed, one existing ignore, runtime 0.06 s. The first full gate passed Rust/std/no_std, C, wasm and Python binding checks, then stopped because the default staticcheck cache is read-only. An unchanged-gate retry uses workspace-local XDG/staticcheck/golangci caches and `/tmp` temporary files.

Final gate result for this row: exit 1 at `XLL: UDF harness under wine`; no `GATE GREEN` was observed. The retry passed every preceding stage, including Go lint/race/cross builds, Perl, MATLAB/Octave, Excel replay/build, XLL cross-build and XLL static analysis. Wine then failed before running the harness because it cannot create `/run/user/1000/wine/server-*` on the sandbox's read-only filesystem. This is an environment limitation; gate logic was not changed. The XLL harness and full gate still need a writable Wine runtime. Fresh extension numerical generation/replay additionally needs SciPy; the successful source-available generator branch was not executed here and all 30 numerical measurements remain explicitly SKIPPED.

## Recheck 1: UNITARY-SVERIF-4-RECHECK-1

Base commit 0d1fe363 (tests run on this head). Environment: system python3 imports mpmath and scipy. Fix rows 1, 2, 3 and 5 are merged; row 4 was in progress and its work is in this base.

F1 — CLOSED (yes). `cargo test --offline --test sverif`: 31 passed, 0 failed, 0 ignored. `f1_f32_infidelity_nearly_equal_pair ... ok` without `#[ignore]`.

F2 (extension part) — the 30 extension rows were regenerated with `python3 -I tools/sverif/fresh_points.py --extensions-only`: no SKIPPED record remains and the table above holds the measured worst-bound ratios (all below 0.13). The generator needed one fix (`+mp.pi`: mpmath 1.4 constants cannot be called as a type); no oracle module was changed. F2 stays open (grade B) for the original-scope statements still marked SKIPPED, D1.15, D7.x and the Wine step of the gate.

F2a — still open, grade B: src/fidelity.rs has no polish. No test is ignored for it; a follow-up row adds one.

F3 — still open, grade B: only rx is reconciled; PLAN.md needs an owner edit.

Not run in this row: the full gate (see earlier sections for the Wine limit).

SVERIF: B 2026-12-09 0d1fe363


## Module-by-module documentation checklist (D1.15)

Checked with `python3 -I tools/lint/check_fn_docs.py` (passes): every `pub fn` has Usage, Examples and See also, plus Errors for `Result` returns. Scope: rustdoc sections only. The f32 policy and citation locator are checked for rx only; other functions are not reconciled here.

| Module | Public functions | Status |
|---|---|---|
| src/chamber.rs | 1 | checked |
| src/complex.rs | 12 | checked |
| src/distance.rs | 6 | checked |
| src/error.rs | 0 | checked |
| src/euler_zxz.rs | 4 | checked |
| src/euler_zyz.rs | 6 | checked |
| src/fidelity.rs | 9 | checked |
| src/float.rs | 0 | checked |
| src/gates.rs | 12 | checked |
| src/invariants.rs | 7 | checked |
| src/kak.rs | 5 | checked |
| src/lib.rs | 0 | checked |
| src/linalg.rs | 0 | checked |
| src/local.rs | 5 | checked |
| src/overlap.rs | 2 | checked |
| src/special.rs | 3 | checked |
| src/symunitary.rs | 1 | checked |
| src/types.rs | 0 | checked |
| src/weyl.rs | 7 | checked |

## Recheck 2: UNITARY-SVERIF-4-RECHECK-2

Command: `cargo test --offline --test sverif`: 36 passed, 0 failed, 0 ignored. No test carries an `#[ignore]`, so no ignored test is turned on.
Tools: `python3 -I -c "import mpmath"` works (mpmath 1.3.0); the generator header reads mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3. Every function of the generator list has fresh rows in tests/sverif/generated/fresh_points.tsv.
F1 — CLOSED (yes), unchanged: f1_f32_infidelity_nearly_equal_pair passes without an ignore.
F2a — CLOSED as accepted: fix row R2-1 kept fidelity on the raw input (spec/fidelity.yaml findings F2a, status accepted; proof tests/sverif.rs f2a_raw_input_semantics, which passes). D2.19 for the slice functions therefore stays no: the statement asks for the polar factor and the code does not take it. This is a recorded decision, not a code fix; weyl_coordinates and kron_factor do polish (near_unitary_inputs_give_the_polar_factor_value passes). The owner should confirm the decision.
F2 — still open, grade B: 13 statements were closed above with passing tests. The statements still SKIPPED have no test that proves the full quantified statement (D3.1, D3.12 public non-converging polish, D4.1 to D4.3, D4.5, D4.7 to D4.12, D4.14 to D4.16, D6.4, D6.5, D7.2, D7.3, D7.7, D7.8). Mutant reruns were not run (cargo-mutants not run here).
F3 — still open, grade B: D6.4, D6.5 and D6.6 are not closed; PLAN.md needs an owner edit and was not changed.
Not run in this row: no code was changed; the gate result is given by the launcher.

SVERIF: B 2026-12-09 b3f56f8c

## Recheck 3: UNITARY-SVERIF-4-RECHECK-3

Command: `cargo test --offline --test sverif`: 55 passed, 0 failed, 0 ignored. No test carries an `#[ignore]`, so no ignored test is turned on and no finding keeps an ignored failing test.
Tools: tests/sverif/generated/fresh_points.tsv is unchanged; D2.5, D2.7 to D2.10, D2.12, D2.13 and D2.15 are yes with passing tests.
Closed with evidence in this row: D4.12 (move replay), D6.4 (citation_locators_are_missing_or_read), D6.5 (guides_list_every_binding_function), D7.2 (oracle_generators_do_not_use_the_crate).
F1 - CLOSED, unchanged.
F2a - CLOSED as accepted (recorded decision); D2.19 stays no for the slice functions. The owner should confirm.
F2 - still open, grade B. Still SKIPPED: D3.1 (range ends of Euler, special, symunitary, synthesis, operator_schmidt not called), D3.12 (no public input makes the polish not converge), D4.15 (determinism for three functions only), D4.16 (synthesis properties not tested), D7.3 (no tolerance audit test), D7.7 (no per-module test count check), D7.8 (cargo-mutants not run here). D6.1 and D6.2 are rx only.
F3 - still open, grade B: D6.6 is no; the owner edit of PLAN.md (Later section) is the only open step. This row does not change PLAN.md.
No code was found wrong in this check; no code was changed.

SVERIF: B 2026-12-10 6b7d4231
