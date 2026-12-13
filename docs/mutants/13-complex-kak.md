Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Code fact that makes the result equal |
|---|---|---|
| `src/complex.rs:59`, `Complex::zero` | Body to `Default::default()` | `Complex` derives fieldwise `Default`, and the sealed `Float` implementations are only `f32` and `f64`, whose defaults have the same positive-zero bits as `T::ZERO` in both fields. |
| `src/kak.rs:126`, `factor` | `phase > T::PI` to `phase >= T::PI` | Only equality differs, where subtracting `PI + PI` gives exactly `-PI` and the following `phase <= -PI` loop adds that same turn back to exactly `PI` in both precisions. |
| `src/symunitary.rs:186`, `joint` | `rdet4(&o) < T::ZERO` to `rdet4(&o) <= T::ZERO` | `o` starts as the identity and undergoes only plane rotations for at most `MAX_SWEEPS` sweeps and column swaps, so its determinant remains near +1 or -1 and cannot reach the zero required to distinguish these comparisons. |

The equivalence claims concern returned values, errors and termination, rather than
execution time or the number of arithmetic instructions. No new test can distinguish
these three replacements through those results. No production code is changed.

`tests/mutants_13_complex_kak.rs` checks positive-zero component bits and the exact
proper eigenbasis for an odd permutation of four distinct diagonal phases, in both
precisions. The diagonal values are the exact fourth roots of unity; the expected
basis follows their phase order and the determinant-one convention, without
reimplementing the Jacobi calculation. `src/kak.rs` test
`mutation_tests::factor_phase_endpoints_both_precisions` directly checks both phase
endpoints and whole turns for both scalar types, including the equality branch.

## Timeout mutations

The five supplied timeout mutations are in the phase normalization of `factor`.
Neither phase loop has an iteration counter or limit; the existing convergence
limit in `joint` does not bound these later loops. The locations below refer to
the production lines, which this row leaves unchanged.

| Location | Mutation | Iteration limit and possible nontermination |
|---|---|---|
| `src/kak.rs:125`, `turn = T::PI + T::PI` | `+` to `-` | None: `turn` becomes zero, so an out-of-range phase never changes. |
| `src/kak.rs:127`, `phase = phase - turn` | `-` to `+` | None: a phase above pi grows, eventually reaching positive infinity, which still satisfies the loop condition. |
| `src/kak.rs:129`, `phase <= -T::PI` | `<=` to `>` | None: a phase above negative pi grows, eventually reaching positive infinity, which still satisfies the mutated condition. |
| `src/kak.rs:130`, `phase = phase + turn` | `+` to `*` | None: a phase at or below negative pi grows in negative magnitude, eventually reaching negative infinity, which still satisfies the loop condition. |
| `src/kak.rs:130`, `phase = phase + turn` | `+` to `-` | None: a phase at or below negative pi decreases, eventually reaching negative infinity, which still satisfies the loop condition. |

## Validation

- Focused tests: 45 library tests passed in 0.10 seconds; the new integration
  file passed all three tests (including the shared helper test) in 0.07 seconds.
- cargo-mutants 27.1.0, restricted to the three supplied replacements and the
  library plus new integration tests: three tested, three `MISSED`, matching
  the equivalence table above (54 seconds total).
- The full requested file scan found 261 candidates and passed its unmutated
  baseline (139 seconds build, 48 seconds test); it was interrupted after two
  caught candidates because individual builds took 57 and 172 seconds, making
  completion impractical within the session limit.
- The complete file scan and repeat are pending the long-run input handoff;
  the partial scan does not establish that there are no additional survivors.
- `nice -n 10 tools/gate.sh` passed clippy, lint checks, full workspace tests,
  validation-report comparison, host no_std tests, documentation, microcontroller
  builds, C smoke tests, WebAssembly replay, and Python ctypes and wheel tests.
  It was interrupted at the Go step near the session deadline; Go and later
  gate steps remain unverified, and `GATE GREEN` was not reached.
