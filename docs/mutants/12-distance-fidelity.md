Mutants not caught before this row: 25. Killed by this row: 0. Listed as equivalent: 25.

The full cargo-mutants run (770 mutants) did not finish in the session time limit (it was interrupted), so each listed change was checked by reading the code. For `product_parts` a scan of 20 million random full-mantissa pairs found no pair where the error term of the splitter `2^27` or `2^27 - 1` differs from the exact fused-multiply-add error. The new tests in `tests/mutants_12_distance_fidelity.rs` pin the public results at these places and pass with the real code.

| Location | Mutation | Reason |
|---|---|---|
| src/chamber.rs `shift`, `x > FRAC_PI_4` | `>` to `>=` | At `x = pi/4` the changed loop takes off `pi/2` and the next loop (`x <= -pi/4`) adds it back, with k back to 0; both halvings are exact. |
| src/distance.rs `diamond_distance_from_phases`, `r < T::ZERO` | `<` to `<=` | For `r == 0` the branch sets `r = 0`, the same value. |
| src/distance.rs `diamond_distance_from_phases`, `arc < T::PI` | `<` to `<=` | At `arc == pi` the first branch gives `2 sin(pi/2) = 2`, the same as the else branch. |
| src/distance.rs `diamond_distance_one_qubit`, `r > T::ZERO` | `>` to `>=` | At `r == 0` the root is `cis(arg) * sqrt(0) = 0`, the same as the else branch. |
| src/distance.rs, sign test `(h.conj() * s).re < 0` (line 254: `*` to `+`; `<` to `<=`, `==`, `>`) | sign choice | The sign of `s` only selects which of the two roots is `l1`; `l2 = det / l1` is the other, and the phases are sorted in `diamond_distance_from_phases`, so the result is the same set of phases (equal bit for bit on the cases tried). |
| src/distance.rs line 255 `s = -s` | delete `-` | Same: the other root becomes `l1`, `l2` is the first one. |
| src/distance.rs line 257 `h + s` | `+` to `-` | Same set of eigenvalues; differs by at most one ulp of the result (the code has `l1 = h - s`, with `s` of the aligned sign, as the other root). |
| src/distance.rs line 259 `n1 > 0` | `>` to `<`, `==`, `>=` | `l1` is an eigenvalue of a unitary matrix, `n1 = 1` within rounding, never 0, so the second branch (`h - s`) is the same eigenvalue to rounding and is not taken at `n1 = 0`. |
| src/distance.rs line 260 `ONE / n1` | `/` to `*` | `n1 = 1` within rounding, so `1/n1` and `1*n1` differ by about one ulp. |
| src/distance.rs line 262 `h - s` | `-` to `+` | The branch needs `n1 == 0`, which a unitary `W` cannot give (checked by `check_unitary`). |
| src/euler_zyz.rs `u3_angles`, `phase > T::PI` | `>` to `>=` | At `phase = pi` the changed line gives `-pi`, and the next test (`phase <= -pi`) adds `2 pi` again. |
| src/euler_zyz.rs `sx_angles`, `phase > T::PI` | `>` to `>=` | Same: the next loop (`phase <= -pi`) adds `TAU` back. |
| src/fidelity.rs line 143 `product_parts` splitter `+ 1` | `+` to `*`; `+` to `-` | The split uses `2^k` or `2^k - 1` instead of `2^k + 1`; each still splits `a` into a high part with half the bits and a low part, so the error term is exact (the test `product_parts_error_is_exact_for_full_mantissas` found no difference). |
| src/fidelity.rs `average_gate_infidelity`, `a > T::ZERO` | `>` to `>=` | When `a == 0` (zero trace) the sum is `2 d`, above `n * sqrt(eps)`, so the near-equality branch is not taken. |
| src/local.rs line 99 `kron_factor`, `i / 2` and `i % 2` | `/` to `%`, `/` to `*`, `%` to `/` | The first entry at or above the threshold of a product is in row 0 (rows `0` and `1` of a Kronecker product have the same largest modulus), so `i = 0` and all four forms give 0; a non-product fails the residual check with every pivot. |
| src/weyl.rs `is_perfect_entangler` `angle`, `t > T::PI` | `>` to `==`; `>` to `>=` | The four angles are used only through the cyclic gaps of the sorted points; a shift by `TAU` of one point keeps the cyclic gaps, and the result bits were the same on the whole grid, including the point `t = pi`. |

## Mutants with a test run over 120 seconds (11)

Each of these loops (`while` in `chamber::adjust`, the two `while` loops that wrap `phase` in `euler_zyz::sx_angles`, and `sum4` feeding `adjust`) has no iteration counter. In the real code each pass moves the value by `TAU` or `pi/2` toward the range, so it stops. With a changed sign or operator a loop can move away from its range and run with no limit. No code is changed in this row; the locations are reported in the answer.

| Location | Mutation | Iteration limit |
|---|---|---|
| src/chamber.rs `sum4` | `+` to `-` | The `while s > pi/2` loop in `adjust` has no iteration counter; with the changed sum it can run for ever. |
| src/chamber.rs `adjust` lines 96, 98, 102, 104 | `>` to `<`; `-` to `+`; `<` to `>`; `+` to `*`, `-` | No iteration limit: the loop condition on `s` may never become false after the change. |
| src/euler_zyz.rs `sx_angles` lines 248, 249, 251, 252 | `>` to `<`; `-` to `+`; `<=` to `>`; `+` to `*`, `-` | The two `while` loops that wrap `phase` have no iteration limit; each change makes `phase` move away from the range, so the loop does not stop. |

