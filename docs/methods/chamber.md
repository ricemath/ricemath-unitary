# Methods: chamber

## weyl_chamber
`weyl_chamber(phases)` reduces the four phases `phi_k` of the eigenvalues `e^(i phi_k)` of
`U_B^T U_B` (`U_B` is a two-qubit operator in the magic basis) to the Weyl chamber
`pi/4 >= c0 >= c1 >= |c2|`, and lists the steps. Units: radians. Errors: a non-finite phase, and a
phase set whose half sum is not within `2^-10` of a multiple of `pi`, give `InvalidInput "phases"`.

Equations. With `t_k = phi_k / 2` the coordinates of the operator are
`a = (t0 + t1)/2`, `b = (t1 + t3)/2`, `c = (t0 + t3)/2` and the operator is locally equivalent to
`Can(a, b, c)`.

Steps that the code does, in order:
1. `t_k = phi_k / 2`, `S = t0 + t1 + t2 + t3`. While `S > pi/2`, subtract `pi` from the first largest
   `t_k` (lowest index on ties) and sum again. While `S < -pi/2`, add `pi` to the first smallest.
   If `|S| > 2^-10`, return the error.
2. `raw = ((t0 + t1)/2, (t1 + t3)/2, (t0 + t3)/2)`.
3. For each axis: while `x > pi/4`, `x -= pi/2`; while `x <= -pi/4`, `x += pi/2`; record `Shift`.
4. Order by magnitude with the compares `(0,1)`, `(1,2)`, `(0,1)`; a `Swap` when `|c_i| < |c_j|`.
5. If `c0 < 0`: `Flip(0,2)`. If `c1 < 0`: `Flip(1,2)`.
6. Snap: if `c0 >= pi/4 - 2^12 eps` and `c2 < 0`: `Shift(0,1)` and `Flip(0,2)` (on the face `c0 = pi/4`
   the points `c2` and `-c2` are the same class).

Each step is a gate identity with local operators (the module doc of `src/chamber.rs`). The source of
the chamber is the Weyl chamber of Zhang et al. (2003) and Tucci (2005); neither was read, so the
function stays in the gap list.

## Step limit of `weyl_chamber`

Step 1 counts its `pi` steps with one division and a rounding up, before any loop runs. The
reduction is defined only while every phase has `|phase| <= 8193 pi` and the sum of the four
phases has `|sum| <= 8193 pi`; that is 4096 steps of `pi` at most. A larger phase (for example
`1e9`, `1e17`, `1.28e287` or the largest finite value) returns `InvalidInput "phases"` at once.
The limit is the same for `f32` and `f64`, and for the `_u` and `_propagate` forms.
