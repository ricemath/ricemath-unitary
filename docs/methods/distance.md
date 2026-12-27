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
Input: 1 to 16 finite phases `p_k` of the eigenvalues `e^(i p_k)` of `U^dagger V` (else
`InvalidInput "phases"`). The result is the diamond norm `||U . U^dagger - V . V^dagger||` (the
trace norm of the difference, not one half of it). Range `[0, 2]`.
Derivation. Starting equations: (1) the diamond norm is the maximum over input states `rho` on the
system and a reference of the trace norm of the output difference; (2) the trace norm is convex, so
pure inputs `psi` are sufficient; (3) for pure states `|a>`, `|b>` the trace norm of
`|a><a| - |b><b|` is `2 sqrt(1 - |<a|b>|^2)`.
Step 1. For a pure input `psi` (with or without a reference system) the outputs are `(U (x) I)|psi>`
and `(V (x) I)|psi>`, both pure, with overlap `z = <psi| (U^dagger V (x) I) |psi>`. By (3) the
norm is `2 sqrt(1 - |z|^2)`.
Step 2. Write `U^dagger V = sum_k e^(i p_k) |k><k|`. Then `z = sum_k q_k e^(i p_k)` with
`q_k = |<k|psi>|^2` (with a reference, the weights of the reduced state), a probability vector. All
probability vectors occur. So the set of `z` is the convex hull `H` of the points `e^(i p_k)`.
Step 3. The norm is largest when `|z|` is smallest. With `D` the distance from 0 to `H`, the
maximum is `2 sqrt(1 - D^2)`; it is 2 when `0` is in `H` (`D = 0`).
Step 4. The points lie on the unit circle. `0` is in `H` if and only if no open half circle holds all
of them, that is, the smallest arc that holds all phases has the width `w >= pi`. If `w < pi`,
`H` is a polygon whose nearest point to 0 is the middle of the chord between the two end points of
the arc; that chord has the distance `cos(w/2)` from 0. So `D = cos(w/2)` and
`2 sqrt(1 - cos^2(w/2)) = 2 sin(w/2)`.
Steps of the code: reduce each phase to `[0, 2 pi)` (`p - 2 pi floor(p / 2 pi)`), sort, find the
largest gap `g` between neighbours on the circle (including the wrap gap `first + 2 pi - last`),
`w = arc = 2 pi - g`. If `arc < pi` the result is `2 sin(arc/2)`, else `2`.

## diamond_distance_one_qubit
Inputs: two unitary 2 x 2 matrices (`InvalidInput` otherwise). The result is the diamond norm of
the difference of the two unitary channels (the trace norm, not one half of it), range `[0, 2]`.
Derivation: the channels `rho -> U rho U^dagger` and `rho -> V rho V^dagger` have the diamond
distance of `diamond_distance_from_phases` (see its derivation) applied to the eigenphases of
`W = U^dagger V`; for a 2 x 2 matrix there are two eigenvalues, `l1` and `l2` (unit modulus).
Steps: `W = U^dagger V`; the eigenvalues of `W` are `h +- s` with `h = tr/2` and `s^2 = ((w00 - w11)/2)^2 +
w01 w10` (this form avoids cancellation near `W = I`); the root `s` takes the sign that makes
`Re(conj(h) s) >= 0`; `l1 = h + s`, `l2 = det / l1` (or `h - s` when `l1 = 0`); the result is
`diamond_distance_from_phases([arg l1, arg l2])`. For two phases the arc `w` is the shorter angle
between them, so the result is `2 sin(w/2)` for `w < pi`, and `2` for `w = pi`.
