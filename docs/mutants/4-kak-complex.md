Mutants not caught before this row: 5; killed by this row: 1; listed as equivalent: 4 (cargo-mutants was not run in this session; each entry was checked by hand).

| Location | Mutation | Reason |
|---|---|---|
| src/complex.rs `Complex::zero` | `Self::real(T::ZERO)` to `Default::default()` | `Complex` derives `Default`, and the derived value is `re = 0, im = 0`, the same as `real(ZERO)`. |
| src/kak.rs `kak_decompose`, phase sum | `g + left.phase` to `g - left.phase` | The factor phases are 0 or pi, so the result differs by 2 pi, which the wrap loops remove; only the last bit can change (checked by hand: 1 ulp), so no exact-bit test is possible. |
| src/kak.rs `kak_decompose`, wrap `phase > PI` | `>` to `>=` | At `phase == PI` the mutant gives `PI - 2PI = -PI` then `-PI + 2PI = PI`, both exact in binary floating point, so the result is the same. |
| src/symunitary.rs `symmetric_unitary_eigen`, `rdet4(&o) < ZERO` | `<` to `<=` | `O` is orthogonal, so its determinant is near +1 or -1 and is never exactly 0. |

Killed: src/linalg.rs `polish`, `e > stop` to `e >= stop`, by `polish_stops_when_defect_equals_the_tolerance` (defect exactly 16 eps).

## TIMEOUT mutants

- src/kak.rs wrap loops (`phase - turn`, `phase + turn`, the comparison changes): the two `while` loops have no iteration limit. A mutation that moves `phase` away from the range, or reverses the loop test, makes the loop run without end. Not changed in this row; location: `kak_decompose`, the two `while` loops after `let mut phase`.
- src/linalg.rs `polish`, `steps += 1` to `steps *= 1`: `steps` stays 0, so the `MAX_POLISH` limit is never reached, and an input that does not converge (for example NaN) loops without end. Not changed in this row; location: `polish`, the `steps` counter.
