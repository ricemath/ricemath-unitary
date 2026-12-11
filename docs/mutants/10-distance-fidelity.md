Mutants not caught before this row: 25. Killed by this row: 0. Listed as equivalent: 25 (the second run of cargo-mutants was not done in this session; each entry was checked by hand-changing the line and running a scan of the public result).

Result bits of the public functions were compared with the real code for each change below (a grid of 61 x 61 x 121 chamber points for `is_perfect_entangler`; ten one-qubit unitaries with a global phase for `diamond_distance_one_qubit`; 2000 full-mantissa pairs for `product_parts`). No change was seen, except for the single-ulp case noted. The new tests pin the exact values at the points where the code is exact.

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

Each one is a loop that has no iteration limit. They are not changed in this row.

| Location | Mutation | Iteration limit |
|---|---|---|
| src/chamber.rs `sum4` | `+` to `-` | The `while s > pi/2` loop in `adjust` has no iteration counter; with the changed sum it can run for ever. |
| src/chamber.rs `adjust` lines 96, 98, 102, 104 | `>` to `<`; `-` to `+`; `<` to `>`; `+` to `*`, `-` | No iteration limit: the loop condition on `s` may never become false after the change. |
| src/euler_zyz.rs `sx_angles` lines 248, 249, 251, 252 | `>` to `<`; `-` to `+`; `<=` to `>`; `+` to `*`, `-` | The two `while` loops that wrap `phase` have no iteration limit; each change makes `phase` move away from the range, so the loop does not stop. |

Locations to report to the owner: the two `while` loops in `sx_angles` and the two in `adjust` (`src/chamber.rs`) are loops with no limit under a changed line. In the real code they stop, because each pass moves the value by `TAU` or `pi` toward the range.
