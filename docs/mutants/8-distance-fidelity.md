Not caught before this row: 33. Killed by this row: 9. Listed as equivalent: 24.

# Mutants of distance, fidelity, euler_zyz, local, weyl and gates

This list replaces, for these files, the claims of `6-distance-fidelity.md` where the two differ.

The `cargo mutants` run was not permitted in the session that wrote this file. Each of the 33 changes
was made by hand at its line and column, `cargo test --offline --lib --tests` was run, and the change
was undone. Mutants that are not in the list of 33 were not checked.

## Killed

| Location | Mutation | Test |
|---|---|---|
| euler_zyz.rs:246 `sx_angles` | `+` to `-` | `zsx_phase_of_rz_pi_is_exact` |
| euler_zyz.rs:260 `sx_shift` | `+` to `-` | `a_positive_angle_adds_pi_to_the_phase` |
| fidelity.rs:167 `residual_part` | `+` to `-` (col 27) | `residual_part_adds_the_errors_of_both_subtractions` |
| fidelity.rs:356 `average_gate_infidelity` | `*` to `+`, `*` to `/`, `&&` to `\|\|` | `far_pairs_give_the_correctly_rounded_infidelity` |
| gates.rs:299, 301 `pauli_pair` | `*` to `/` | `the_sign_multiplies_the_sine` |
| weyl.rs:286 `is_perfect_entangler` | `-` to `+` | `perfect_entangler_gap_limit_just_past_cnot` |

## Equivalent mutants

"Rounding" marks a mutant that is equal in exact arithmetic but is not proved equal bit for bit: no
input with an exactly known result was found that separates it from the real code.

| Location | Mutation | Reason |
|---|---|---|
| distance.rs:177 `diamond_distance_from_phases` | `<` to `<=` | At `r == 0` the branch sets `r` to zero, which it already is. |
| distance.rs:194 `diamond_distance_from_phases` | `<` to `<=` | At `arc == PI`, `2 sin(PI / 2)` rounds to exactly 2, the value of the other branch. |
| distance.rs:248 `diamond_distance_one_qubit` | `>` to `>=` | At `r == 0` the branch gives `cis(..).scale(0)`, which is zero like the other branch. |
| distance.rs:254 `diamond_distance_one_qubit` | `*` to `+` | Rounding: the test only picks the sign of `s`, which only picks which root is `l1`. |
| distance.rs:254 `diamond_distance_one_qubit` | `<` to `<=` | Rounding: the sign of `s` only picks which root is `l1`. |
| distance.rs:254 `diamond_distance_one_qubit` | `<` to `==` | Rounding: the sign of `s` only picks which root is `l1`. |
| distance.rs:254 `diamond_distance_one_qubit` | `<` to `>` | Rounding: both roots have modulus near 1, so neither choice cancels. |
| distance.rs:255 `diamond_distance_one_qubit` | delete `-` | Rounding: the sign of `s` only picks which root is `l1`. |
| distance.rs:257 `diamond_distance_one_qubit` | `+` to `-` | Rounding: `l1` is then the other root and `det / l1` is the first, so the phase set is the same. |
| distance.rs:259 `diamond_distance_one_qubit` | `>` to `<` | Rounding: `h - s` is the same second root as `det conj(l1) / n1`. |
| distance.rs:259 `diamond_distance_one_qubit` | `>` to `==` | Rounding: `h - s` is the same second root as `det conj(l1) / n1`. |
| distance.rs:259 `diamond_distance_one_qubit` | `>` to `>=` | `n1` is never zero for an input that passes `check_unitary`. |
| distance.rs:260 `diamond_distance_one_qubit` | `/` to `*` | Rounding: only the argument of `l2` is used, and a positive real factor does not change it. |
| distance.rs:262 `diamond_distance_one_qubit` | `-` to `+` | The branch needs `n1 == 0`, which a unitary input never gives. |
| euler_zyz.rs:172 `u3_angles` | `>` to `>=` | At `phase == PI` the mutant gives `-PI`, and the next test adds `TAU` back to exactly `PI`. |
| euler_zyz.rs:248 `sx_angles` | `>` to `>=` | At `phase == PI` the mutant gives `-PI`, and the next loop adds `TAU` back to exactly `PI`. |
| fidelity.rs:143 `product_parts` | `+` to `*` | A splitter of `2^s` still gave exact part products in the exact-error tests and in 20000 random pairs each for `f32` and `f64`. |
| fidelity.rs:143 `product_parts` | `+` to `-` | A splitter of `2^s - 1` still gave exact part products in the same checks. |
| fidelity.rs:356 `average_gate_infidelity` | `>` to `>=` | `a == 0` gives a sum near `2 d`, so the first test of the `&&` is already false. |
| local.rs:99 `kron_factor` | `/` to `%` | For a product the pivot is in row 0, where `i / 2 == i % 2`; for a non-product the residual test fails with any pivot. |
| local.rs:99 `kron_factor` | `/` to `*` | The pivot row is 0, and `0 * 2 == 0 / 2`. |
| local.rs:99 `kron_factor` | `%` to `/` | The pivot row is 0, and `0 / 2 == 0 % 2`. |
| weyl.rs:270 `is_perfect_entangler` | `>` to `==` | Rounding: an angle left above `PI` is the same point of the circle, and the four gaps are circular. |
| weyl.rs:270 `is_perfect_entangler` | `>` to `>=` | `PI` and `-PI` are the same point of the circle, and the four gaps are circular. |

## Mutants with a test run over 120 seconds

These loops have no iteration limit. With the real code the phase is finite and a few multiples of
`PI` at most, so each loop ends. These five were not run again.

| Location | Mutation | Has an iteration limit? |
|---|---|---|
| euler_zyz.rs:248 `sx_angles` | `>` to `<` | No: a phase below `PI` only gets smaller. |
| euler_zyz.rs:249 `sx_angles` | `-` to `+` | No: a phase above `PI` only gets larger. |
| euler_zyz.rs:251 `sx_angles` | `<=` to `>` | No: a phase above `-PI` only gets larger. |
| euler_zyz.rs:252 `sx_angles` | `+` to `*` | No: a phase at or below `-PI` stays there. |
| euler_zyz.rs:252 `sx_angles` | `+` to `-` | No: a phase at or below `-PI` only gets smaller. |
