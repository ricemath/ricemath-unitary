Mutants not caught before this row: 38; killed by this row: not measured (see below); listed as equivalent: 0.

# Status

The tests are in `tests/mutants_1_chamber_euler_zyz.rs` and in the `#[cfg(test)]` modules of `src/chamber.rs`,
`src/euler_zyz.rs`, `src/kak.rs` and `src/symunitary.rs`. They pass with the real code. The session
could not run `cargo mutants`, so no mutant was re-run and no mutant is claimed equivalent. Each listed
mutant has a test aimed at it (boundary, tie, sign or move-order check); the re-run of the command of step 1 is open.

# Mutant to test

| Location | Mutation | Test |
|---|---|---|
| `chamber.rs` `extreme` (78, 81, 83) | constant result, `>` and `<` variants | `extrema_choose_first_tie` |
| `chamber.rs` `adjust` (96, 102, 108) | `>=`, `<=` at the limits | `determinant_tolerance_is_inclusive` |
| `chamber.rs` `weyl_chamber` (211) | `<` to `<=` | `zero_coordinate_does_not_snap` |
| `euler_zyz.rs` `arg_or_zero`, `wrap_outer` (55, 66, 68) | `==`, `>=`, `-` | `negative_real_argument_and_outer_endpoints` |
| `euler_zyz.rs` `zyz_angles`, `u3_angles` (123, 172, 173) | `>=`, `==`, `+`, `/` | `exact_quarter_turn_matrices_keep_principal_phases` |
| `kak.rs` `factor` (124, 126) | `-`, `>=` | `factor_phase_at_positive_endpoint` |
| `kak.rs` `apply` (198 to 215) | deleted match arms and `-` | `shift_powers_preserve_global_sign`, `swap_and_flip_rebuild_canonical_gate` |
| `symunitary.rs` `joint` (164, 169, 178, 186) | `>=`, `*=`, `<=` | `exact_jacobi_tolerance_does_not_rotate`, `noncommuting_parts_hit_sweep_limit`, `equal_phases_keep_column_order` |
| `weyl.rs` `is_perfect_entangler` (212 to 228) | `>=`, `==`, `+`, `/`, deleted `-` | `entangler_faces_and_wrapped_spectra`, `entangler_chamber_grid_matches_planar_faces` |

# Timeout mutants (12)

| Location | Iteration limit that stops the loop? |
|---|---|
| `chamber.rs` `sum4` (73) | No loop in `sum4`; the changed sum feeds the `adjust` loops, which have no limit. |
| `chamber.rs` `adjust` (96, 98, 102, 104) | No. The two `while` loops have no counter. A changed comparison or a changed sign of the shift can keep the sum outside the limit forever. |
| `kak.rs` `factor` (125, 126, 127, 129, 130) | No. The two phase-wrap `while` loops have no counter. A changed operator can keep the phase outside the interval forever. |

These loops can run with no limit under a changed line. The real code ends, because each pass moves the value by pi (or 2 pi) toward the interval. Production code is not changed in this row. Locations for the owner: `src/chamber.rs` `adjust` (both `while` loops) and `src/kak.rs` `factor` (both phase-wrap `while` loops).
