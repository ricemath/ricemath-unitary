# Methods: special

The magic basis is `Q = P / sqrt(2)`; the columns of `Q` are `|00> + |11>`, `i (|01> + |10>)`,
`|01> - |10>` and `i (|00> - |11>)`, each over `sqrt(2)`. `P` has the entries 0, 1, -1, `i`, `-i`.

## special_unitary
Calculates `(x, g)` with `u = e^(i g) x`, `det x = 1`, for the unitary polar factor of `u`.
Units: `g` in radians, in `[-pi/4, pi/4]`.
Equations. Let `x0` be the polished `u` (unitary, `det x0 = e^(i 4 g)` for a real `g`). With
`g = arg(det x0) / 4` and `x = e^(-i g) x0`: `det x = e^(-4 i g) det x0 = 1` (a `4 x 4` matrix scales
its determinant by the fourth power of the factor). `arg` is in `(-pi, pi]`, so `g` is in
`(-pi/4, pi/4]`.
Steps that the code does: (1) check that `u` has finite entries and obeys the unitarity rule
(`InvalidInput "u"`); (2) `x0 = polish(u)`: Newton-Schulz steps `X <- X - X (X^dagger X - I) / 2` until
the defect is at most `16 eps` (design point C6 of `PLAN.md`); more than 8 steps give `NoValue`;
(3) `det4(x0)` by the Laplace expansion of `src/linalg.rs`; (4) `g = arg(det) * 1/4`;
(5) multiply each entry of `x0` by `cis(-g)`.
Limit. `g` is fixed only up to a multiple of `pi/2` (the choice of fourth root of the determinant).
The convergence of the Newton-Schulz iteration is not derived here, and the source of the method was
not read, so the function stays in the gap list.

## magic_basis
Definition. `Q^dagger u Q`, with `Q` as above. Since `Q = P / sqrt(2)`, `Q^dagger u Q = P^dagger u P / 2`.
Steps that the code does: check that all entries of `u` are finite (`InvalidInput "u"`; unitarity is
not checked); form `u P`, then `P^dagger (u P)`, with each entry a sum over `k` ascending; multiply by
`1/2`. The entries of `P` are 0, 1, -1, `i`, `-i`, so no rounding comes from the basis itself.

## from_magic_basis
Definition. `Q y Q^dagger = P y P^dagger / 2`, the inverse of `magic_basis` because `Q` is unitary
(`Q^dagger Q = I`).
Steps that the code does: check that all entries of `y` are finite (`InvalidInput "y"`); form
`y P^dagger`, then `P (y P^dagger)`, sums over `k` ascending; multiply by `1/2`.
