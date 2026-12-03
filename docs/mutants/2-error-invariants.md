Mutants not caught before this row: 14; killed by this row: 5; listed as equivalent: 9.

## Equivalent mutations

Locations refer to the task's original line numbers; operators and function names identify them.

| Location | Mutation | Code fact giving equivalence |
|---|---|---|
| `src/complex.rs:59`, `Complex::zero` | return `Default::default()` | `Float` is sealed to `f32` and `f64`, whose defaults and `ZERO` both have positive-zero bits in each component. |
| `src/gates.rs:293`, `pauli_pair` | `s * sign` to `s / sign` | Every caller supplies only signs `+1` and `-1`, for which multiplication and division give identical bits, including signed zero. |
| `src/gates.rs:295`, `pauli_pair` | `s * sign` to `s / sign` | The diagonal caller also supplies only `+1` and `-1`, which are their own reciprocals. |
| `src/invariants.rs:94`, `makhlin_invariants` | accumulation `+` to `-` | Subtracting every term negates `m`, leaving both the squared trace and the products in `tr(m*m)` unchanged. |
| `src/invariants.rs:101`, `makhlin_invariants` | trace accumulation `+` to `-` | The trace is used only as `tr * tr`, so negating the whole trace preserves the result. |
| `src/invariants.rs:156`, `makhlin_from_weyl` | accumulation `+` to `-` | The sum `s1` is used only as `s1 * s1`, so negating it preserves both invariants. |
| `src/local.rs:99:27`, `kron_factor` | `i / 2` to `i % 2` | A product of two unitary 2-by-2 factors has a largest-magnitude entry in row zero, so the first eligible product pivot has `i = 0` and both expressions give zero. |
| `src/local.rs:99:27`, `kron_factor` | `i / 2` to `i * 2` | A product pivot has `i = 0`, so both expressions give zero. |
| `src/local.rs:99:34`, `kron_factor` | `i % 2` to `i / 2` | A product pivot has `i = 0`, so both expressions give zero. |

The local pivot argument uses the equal diagonal magnitudes and equal off-diagonal
magnitudes of a unitary 2-by-2 matrix: each row of either factor has the same
maximum magnitude, hence so does each row of its tensor product.
Nonproduct inputs must still fail the componentwise reconstruction check;
mutation execution checks the existing rejection cases as well.

## Regression tests

| Location | Mutation | Test |
|---|---|---|
| `src/error.rs:109:27` | `>` to `>=` | `error::tests::symmetric_tolerance_boundary` |
| `src/error.rs:109:47` | `>` to `==` | `error::tests::symmetric_tolerance_boundary` |
| `src/error.rs:109:47` | `>` to `>=` | `error::tests::symmetric_tolerance_boundary` |
| `src/euler_zxz.rs:59` | `>` to `>=` | `euler_zxz::tests::phi_exactly_pi_is_kept` |
| `src/euler_zxz.rs:68` | `>` to `>=` | `euler_zxz::tests::phase_exactly_pi_is_kept` |

`tests/mutants_2_error_invariants.rs` adds exact identity invariants and reconstruction
of `X tensor I`, including a pivot outside column zero.

## Verification

The requested full command was started with cargo-mutants 27.1.0 (497 mutants).
It reported the zero-default equivalent and was stopped because rebuilds were slow.
A second run filters the same command to the 14 locations above.
The 14-location run finished with four caught and ten missed; nine survivors match
the equivalence table and the remaining survivor was the outer-angle comparison.
After expanding its boundary test across global phases, a separate rerun of
`src/euler_zxz.rs:59` finished with one mutant caught (70 seconds including baseline).
Together these runs account for all 14 original mutants: five caught and nine
equivalents; no timeout occurred in the completed runs.

The full 497-mutant sweep remains uncompleted: its initial run was interrupted,
and temporary storage exhaustion invalidated the first focused attempt.
Completed verification used `TMPDIR` under `target/`; the gate also needs a
writable `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` in this restricted environment.
The final gate result is pending.
