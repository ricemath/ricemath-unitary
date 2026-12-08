Not caught before this row: 33. Killed by this row: 1. Listed as equivalent: 32.

# Mutants of distance, fidelity, euler_zyz, local, weyl and gates

Killed: `src/fidelity.rs` line 167 (`residual_part`) `+` to `-`, by
`fidelity::mutation_tests::residual_part_adds_the_correction` (exact values from `b = 1 + 2^-30`).

New tests that pin behavior but kill no listed mutant: `product_parts_keeps_the_exact_error_f64/_f32`
(exact Dekker error terms), `perfect_entangler_named_classes`, `perfect_entangler_grid_matches_polytope`
and `average_gate_infidelity_far_pair` in `tests/mutants_6_distance_fidelity.rs`.

cargo-mutants could not be run in this session (the command was not permitted). The by-hand check of
step 1 was used: the mutants marked "hand" below were made in the code, the tests were run, and the
change was undone.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| distance.rs:177 `diamond_distance_from_phases` | `<` to `<=` | When `r == 0` the branch sets `r` to 0, which it already is. |
| distance.rs:194 `diamond_distance_from_phases` | `<` to `<=` | At `arc == PI` the other branch gives `2 sin(PI/2)`, which rounds to exactly `2`, the same as the else branch. |
| distance.rs:248 `diamond_distance_one_qubit` | `>` to `>=` | When `r == 0` the branch gives `cis(0).scale(0) = 0`, the same as `Complex::zero()`. |
| distance.rs:254 `diamond_distance_one_qubit` | `*` to `+` | This only selects the sign of `s`; `h + s` and `h - s` are the two unit-modulus eigenvalues, so either sign gives the same phase set up to rounding. |
| distance.rs:254 `diamond_distance_one_qubit` | `<` to `<=` | Same as the line above: the sign of `s` only selects which eigenvalue is `l1`. |
| distance.rs:254 `diamond_distance_one_qubit` | `<` to `==` | Same as the line above: the sign of `s` only selects which eigenvalue is `l1`. |
| distance.rs:254 `diamond_distance_one_qubit` | `<` to `>` | Same as the line above. Both roots have modulus 1, so no cancellation can occur. |
| distance.rs:255 `diamond_distance_one_qubit` | delete `-` | Same as the line above: the sign of `s` only selects which eigenvalue is `l1`. |
| distance.rs:257 `diamond_distance_one_qubit` | `+` to `-` | `h - s` is the other eigenvalue and `l2 = det / l1` is then the first; the phase set `{l1, l2}` and the distance do not change. |
| distance.rs:259 `diamond_distance_one_qubit` | `>` to `<` | `n1 = abs(l1)^2` is about 1 for a unitary input, so the else branch `h - s` gives the same second eigenvalue as `det conj(l1) / n1` up to rounding. |
| distance.rs:259 `diamond_distance_one_qubit` | `>` to `==` | Same as the line above: both branches give the second eigenvalue. |
| distance.rs:259 `diamond_distance_one_qubit` | `>` to `>=` | `n1` is never 0 for an input that passes `check_unitary`. |
| distance.rs:260 `diamond_distance_one_qubit` | `/` to `*` | The factor `n1` or `1/n1` is a positive real, and `arg` does not change under a positive scale. |
| distance.rs:262 `diamond_distance_one_qubit` | `-` to `+` | The else branch is reached only when `n1 == 0`, and a unitary input never gives `n1 == 0`. |
| euler_zyz.rs:172 `u3_angles` | `>` to `>=` | At `phase == PI` the mutant gives `PI - TAU = -PI`, then line 175 adds `TAU` back to exactly `PI`. |
| euler_zyz.rs:246 `sx_angles` | `+` to `-` | `wrap_phase` is 0, `PI` or `2 PI`; adding or subtracting it gives values that are equal modulo `2 PI`, which the loops at lines 248-253 reduce to the same value up to rounding. |
| euler_zyz.rs:248 `sx_angles` | `>` to `>=` | At `phase == PI` the mutant subtracts `TAU` to `-PI`, then the loop at line 251 adds it back to exactly `PI`. |
| euler_zyz.rs:260 `sx_shift` | `+` to `-` | `*phase` only collects multiples of `PI`, and `+PI` and `-PI` are equal modulo `2 PI`, which `sx_angles` reduces. |
| fidelity.rs:143 `product_parts` | `+` to `*` (hand) | The splitter `2^27` still gives a Veltkamp split whose part products are exact; the exact-error tests pass. |
| fidelity.rs:143 `product_parts` | `+` to `-` (hand) | The splitter `2^27 - 1` still gives a split whose part products are exact; the exact-error tests pass. |
| fidelity.rs:356 `average_gate_infidelity` | `*` to `+` | `near_infidelity` computes the same sum with compensation, so sending far inputs to it changes only rounding. |
| fidelity.rs:356 `average_gate_infidelity` | `*` to `/` | Same as the line above: both paths compute the same infidelity. |
| fidelity.rs:356 `average_gate_infidelity` | `&&` to `\|\|` | With `a == 0` the sum is `2 d`, above any threshold, so only far inputs with `a > 0` change path, and both paths compute the same infidelity. |
| fidelity.rs:356 `average_gate_infidelity` | `>` to `>=` | `a == 0` gives `w = 1` and a sum of `2 d`, which never passes the first test. |
| gates.rs:299 `pauli_pair` | `*` to `/` | Every `sign` from the callers (lines 327, 350, 374) is `+1` or `-1`, and `s / (+-1) == s * (+-1)` exactly. |
| gates.rs:301 `pauli_pair` | `*` to `/` | Same as the line above: every `sign` is `+1` or `-1`. |
| local.rs:99 `kron_factor` | `/` to `%` | For a product `a x b`, row 0 holds the entry `max abs(a) * max abs(b)`, so the row-major pivot search finds `i == 0`, and then `i / 2 == i % 2 == 0`. For a non-product the residual test fails for any pivot. |
| local.rs:99 `kron_factor` | `/` to `*` | Same as the line above: `i == 0` gives `0 * 2 == 0`. |
| local.rs:99 `kron_factor` | `%` to `/` | Same as the line above: `i == 0` gives `0 / 2 == 0 % 2`. |
| weyl.rs:270 `is_perfect_entangler` | `>` to `==` | In the chamber the only angle above `PI` is `2(c0 + c1 - c2)`, and its wrapped value is the smallest of the four. Sorting it last unwrapped gives the same gaps. |
| weyl.rs:270 `is_perfect_entangler` | `>` to `>=` | `PI` and `-PI` are the same point on the circle, and the gap test is circular, so the result does not change. |
| weyl.rs:286 `is_perfect_entangler` | `-` to `+` (hand) | Inside the chamber the two middle angles never sum to more than `PI` when the other gaps pass; `perfect_entangler_grid_matches_polytope` (over 3000 chamber points) passes with the mutant. |

## Mutants with a test run over 120 seconds

None of these loops has an iteration limit. Each mutant makes an infinite loop for some input. This
row does not change the code (see the answer of the row).

| Location | Mutation | Has an iteration limit? |
|---|---|---|
| euler_zyz.rs:248 `sx_angles` | `>` to `<` | No: `while phase < PI { phase -= TAU }` never ends. |
| euler_zyz.rs:249 `sx_angles` | `-` to `+` | No: when `phase > PI`, adding `TAU` makes it grow forever. |
| euler_zyz.rs:251 `sx_angles` | `<=` to `>` | No: when `phase > -PI`, adding `TAU` makes it grow forever. |
| euler_zyz.rs:252 `sx_angles` | `+` to `*` | No: when `phase <= -PI`, multiplying by `TAU` keeps it at or below `-PI`. |
| euler_zyz.rs:252 `sx_angles` | `+` to `-` | No: when `phase <= -PI`, subtracting `TAU` keeps it below `-PI`. |
