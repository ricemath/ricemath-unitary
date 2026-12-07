# SVERIF report

Check date: 2026-12-06. Source head: 289d8e39ad615b5abfa1e4b05b02479fbb300173.
This report distinguishes partial test evidence from the full quantified statement. SKIPPED never means yes.
The retained generator supplies 110 rows for 18 functions, not all 56. Its header records mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1.
Fresh replay passes in both types except F1. The new freshness test compares input bits after rounding to both types.

| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/gates.rs generic signatures; fresh_points_f64/f32 compile both types. |
| D1.2 | yes | src/lib.rs re-exports; tools/check_specs.py checks the public function definitions. |
| D1.3 | yes | src/lib.rs re-exports; focused Euler/Weyl/invariant replay in tests/sverif.rs. |
| D1.4 | yes | src/lib.rs exports kron_factor and kak_decompose; gate builds both types. |
| D1.5 | yes | src/fidelity.rs and src/distance.rs signatures; slice_dimension_edges. |
| D1.6 | yes | src/lib.rs type re-exports and src/types.rs constants. |
| D1.7 | SKIPPED | Sealed trait inspection supports this; independent downstream compile-fail check not run (F2). |
| D1.8 | yes | src/complex.rs method and operator implementations; gate tests. |
| D1.9 | yes | src/error.rs:17 enum, Display and core::error::Error implementations. |
| D1.10 | yes | src/lib.rs pub mod declarations. |
| D1.11 | yes | python3 -I tools/check_specs.py: 23 specs, 56 functions, 56 implemented, all consistent. |
| D1.12 | yes | tools/check_specs.py validates all public names; upstream comparison explicitly excluded by this statement. |
| D1.13 | yes | rg todo!/unimplemented!/panic! src capi/src wasm/src: only capi/src/lib.rs test_panic unit-test injection, no production stub. |
| D1.14 | yes | 23 specs pass tools/check_specs.py, all 56 functions implemented. |
| D1.15 | SKIPPED | No complete module-by-module documentation checklist was retained (F2). |
| D1.16 | yes | Cargo.toml package/feature/dependency fields; offline locked gate builds. |
| D1.17 | yes | src/lib.rs forbids unsafe_code; inspection of src/ shows fixed arrays and slices, no allocating containers. |
| D1.18 | yes | src/float.rs delegates transcendentals to libm; generic algorithms call Float operations. |
| D2.1 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.2 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.3 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.4 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.5 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.6 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.7 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.8 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.9 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.10 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.11 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.12 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.13 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.14 | no | F1: ignored f1_f32_infidelity_nearly_equal_pair fails the relative bound. |
| D2.15 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.16 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.17 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D2.18 | no | F1: a fresh f32 infidelity row exceeds its fixture-derived bound. |
| D2.19 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.1 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.2 | yes | tests/sverif.rs::weyl_face_snap tests k = 0, 1, 4096, 4097. |
| D3.3 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.4 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.5 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.6 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.7 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.8 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.9 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.10 | yes | tests/sverif.rs::slice_dimension_edges checks dimensions and slice errors. |
| D3.11 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.12 | SKIPPED | error_variants_are_reachable proves both variants; public nonconverging-polish case not independently established (F2). |
| D3.13 | yes | src/error.rs has exactly InvalidInput and NoValue; no other variants. |
| D3.14 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D3.15 | yes | tests/sverif.rs::angle_edges_give_unitaries covers the three canonical inputs. |
| D3.16 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.1 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.2 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.3 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.4 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.5 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.6 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.7 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.8 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.9 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.10 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.11 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.12 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.13 | yes | tests/sverif.rs::infidelity_small_angle_keeps_relative_accuracy tests exponents 1 through 8. |
| D4.14 | SKIPPED | Statement says column squared norm d; unitary columns have squared norm 1. Requires clarification before a literal test (F2). |
| D4.15 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D4.16 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D5.1 | yes | tests/sverif.rs::c_header_and_pure_go_hold_every_spec_function; generated header check in gate. |
| D5.2 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D5.3 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D5.4 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D5.5 | yes | Gate wasm replay: 738 original fixture rows with equal bits, 1386 extended rows, 25 wrapper checks. |
| D5.6 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D5.7 | SKIPPED | tests/sverif.rs::binding_surfaces_match_declared_eligibility: wasm and the C header hold all 56 spec functions; cgo binds the 26 original functions. The repository (PLAN.md, AGENTS.md) does not say whether the 30 extension names are assigned to an open binding row, so they are not claimed and not tested (F2). |
| D5.8 | SKIPPED | Same test: every Python name has a C header symbol; the 30 extension names are absent and the repository does not settle their binding row, so they are not claimed (F2). |
| D5.9 | yes | Gate wasm replay has equal bits; Python has 31 passing tests; Go and cgo race/replay tests pass. These prove existing fixtures, not D5.10 fresh-point coverage. |
| D5.10 | SKIPPED | No independent fresh-point cross-binding replay was implemented; existing binding fixture replay is narrower evidence (F2). |
| D5.11 | SKIPPED | No pyo3/SIMD comparison performed; absence/open chains are excluded from findings by owner rule (F2). |
| D5.12 | SKIPPED | F2: complete wasm concurrency evidence not established; capi/tests/threads.rs, wasm/tests and tools/gate.sh contain the concurrency checks; no shared error state in C finish path. |
| D6.1 | no | F3: rx docs state radians/range but lack a citation locator and per-function f32 rule. |
| D6.2 | no | F3: src/gates.rs rx documentation omits caller-type versus f64 computation policy. |
| D6.3 | yes | Gate doctests: 70 passed; check_fn_docs requires an Examples section for every public function. |
| D6.4 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D6.5 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D6.6 | no | F3: PLAN.md Later still lists Python and diamond distance, while python/ and src/distance.rs implementations exist. |
| D7.1 | yes | python3 -I tools/check_fixtures.py: 5 files match MANIFEST; generator hashes included in that count. |
| D7.2 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D7.3 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D7.4 | SKIPPED | SVERIF ignore has a finding reason; exhaustive cfg/ignore audit across every binding not completed (F2). |
| D7.5 | yes | tests/replay_guard.rs naive-infidelity and naive-distance should_panic checks are included in gate. |
| D7.6 | yes | No tools/lint/ or Cargo.toml changes in this row; lint standard v1 and self-test pass. |
| D7.7 | SKIPPED | F2: full quantified check not established; independent regeneration is blocked by the missing oracle environment. Existing gate/fixture coverage does not prove every required fresh point or path. |
| D7.8 | SKIPPED | docs/mutants/1-chamber-euler-zyz.md and 4-kak-complex.md explicitly say mutant reruns were not measured; no rerun in this row (F2). |

## Findings

F1 — grade C — D2.14, D2.18. Near-equal f32 inputs miss the relative infidelity bound. Source: generated fresh_points.tsv average_gate_infidelity, d=2, first oracle value below 1e-9; oracle tools/oracle/formulas.py::o_slice at 60 digits on rounded inputs.
Command: `cargo test --offline --locked -j 2 --test sverif -- --ignored` exits 101. Final output: `running 1 test`; `f1_f32_infidelity_nearly_equal_pair ... FAILED`; `test result: FAILED. 0 passed; 1 failed; 0 ignored; 15 filtered out; finished in 0.00s`. The retained reproduction is `f1_f32_infidelity_nearly_equal_pair`.
Observed assertion: `got 0.0000000000008823312631738023 want 0.0000000000008955940965863553, bound 5.466272562172579e-17`.
Its exact input is read from the generated row by the test; no reference value was authored in a fixture.

F2 — grade B — all SKIPPED statements in the table. Required fresh-point counts, additional functions, exhaustive edges/errors, and cross-binding comparisons are not established by the retained implementation. The 18-function replay must not be represented as a 56-function audit.
Tools/sources: cargo-public-api is absent (src/lib.rs exports and tools/check_specs.py used instead). System python3 cannot import mpmath; the local target/ and /opt/ venv search found no oracle environment. No network allowed in this session, so no download attempted. Existing generated values were reused; generator regeneration is SKIPPED.
cargo-llvm-cov is installed: focused summary reports 95.43% lines, 93.93% regions; it ran before removing two excluded binding diagnostics and is not correctness evidence.
Binding audit: capi/tests/replay.rs has typed replay and null/error checks, smoke.c validates the C interface, threads.rs concurrency; Go cgo TestAgreement and Python test_fixture_rows_replay cover original fixtures, not independent fresh extension inputs. Panic/unknown-code reachability and every extension error path remain SKIPPED. Open binding status was not read from the service.
The old ignored Go-cgo and ctypes extension-completeness tests were removed: absent extension names alone cannot be findings under the owner exclusion for open binding rows. No passing test was removed.

F3 — grade B — D6.1, D6.2, D6.6. Documentation gaps: rx has no citation locator or explicit f32 policy; PLAN.md Later describes implemented Python/diamond work as future. `python3 -I tools/lint/check_fn_docs.py` passes its structural section check, which does not enforce those requirements.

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

The follow-up cannot establish binding eligibility in this session. No task-service
connector is exposed, and the project instructions prohibit network access and
access to the REST API. No task-id query was made. The repository's PLAN.md and
symbol presence or absence are not substituted for task-service completion evidence.
D5 statements remain SKIPPED; no binding function is newly classified as missing,
complete, or assigned to an open row.

The packet scope permits changes to tests/sverif.rs, this report and tools/gate.sh.
It does not permit changes to the existing language replay tests named in the
intent under capi/tests/, wasm/tests/, go/, go/cgo/ and python/tests/.
Owner resolution is required for authorized task-id access and replay-test scope
before ten-point binding replay and the error-detail audit can be completed.
No ignored test was enabled, no fixture or bound was changed, and the gate was
left unchanged.

Follow-up baseline validation: `nice -n 10 cargo test --offline --locked -j 2
--test sverif` passed 15 tests with the existing F1 test ignored, in 0.07 s.
The first unchanged gate run stopped at Go staticcheck's read-only default cache.
Rerun command: `TMPDIR=/tmp/unitary-binding-checks
XDG_CACHE_HOME="$PWD/target/binding-checks-cache" nice -n 10 bash tools/gate.sh`.
This rerun passed the preceding checks, including WebAssembly replay, Python's
31 tests, Go/cgo race tests, MATLAB/Octave checks and Excel's 19 tests, then exited
1 at `XLL: UDF harness under wine`: `wineserver: mkdir
/run/user/1000/wine/server-802-15a23bd: Read-only file system`.
The gate did not print `GATE GREEN`. This baseline does not satisfy the new
binding-verification criteria; eligibility queries and new replay/error checks
remain unwritten pending the owner decision in NEEDS_OWNER.json.
