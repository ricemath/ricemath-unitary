# Methods: distance

Inputs of the functions with a dimension `d` (checked first, in this order): `d` in `1..=MAX_DIM`,
then `u` and `v` with `d*d` finite entries that obey the unitarity rule (error `InvalidInput`,
names `"d"`, `"u"`, `"v"`). Row-major storage.

## frobenius_distance
Definition: `||U - V||_F = sqrt(sum_k |u_k - v_k|^2)`. The code sums `norm_sqr(u_k - v_k)` over the
`d*d` entries in row-major order, then takes one square root. Result `>= 0`; it is 0 when `u = v`.

## phase_invariant_distance
Equation: `min_g ||U - e^(i g) V||_F`, with `g` real.
Derivation: `||U - wV||^2 = ||U||^2 + ||V||^2 - 2 Re(w <U, V>)` for `|w| = 1`, with the inner product
`<U, V> = Tr(U^dagger V) = t`. The term `Re(w t)` is largest, `= |t|`, for `w = conj(t)/|t|`; any `w`
when `t = 0`. So the minimum is reached at that `w`.
Steps: `t = trace_overlap(d, u, v)` (which makes the same input checks), `a = |t|` by `hypot`,
`w = conj(t) / a` (or 1 when `a = 0`), then `sqrt(sum_k |u_k - w v_k|^2)` as above. For unitary
operators the result is `sqrt(2 (d - |t|))`; the code does not use that form, because it loses half of
the digits for nearly equal operators.

## diamond_distance_from_phases
Not complete (gap list). Input: 1 to 16 finite phases `p_k` of the eigenvalues of `U^dagger V`
(else `InvalidInput "phases"`). Steps: reduce each phase to `[0, 2 pi)` (`p - 2 pi floor(p / 2 pi)`),
sort, find the largest gap `g` between neighbours on the circle (including the wrap gap
`first + 2 pi - last`), `arc = 2 pi - g`. If `arc < pi` the result is `2 sin(arc/2)`, else `2`. The
formula for the diamond distance of two unitaries is a published result (Watrous); that book was not
read, and the code is not derived here.

## diamond_distance_one_qubit
Not complete (gap list). Inputs: two unitary 2 x 2 matrices (`InvalidInput` otherwise). Steps:
`W = U^dagger V`; the eigenvalues of `W` are `h +- s` with `h = tr/2` and `s^2 = ((w00 - w11)/2)^2 +
w01 w10` (this form avoids cancellation near `W = I`); the root `s` takes the sign that makes
`Re(conj(h) s) >= 0`; `l1 = h + s`, `l2 = det / l1` (or `h - s` when `l1 = 0`); the result is
`diamond_distance_from_phases([arg l1, arg l2])`. The source of the diamond formula was not read.
