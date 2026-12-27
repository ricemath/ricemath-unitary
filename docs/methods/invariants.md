# Methods: invariants

## makhlin_invariants
Result `[re G1, im G1, G2]` for a two-qubit unitary `u` (checked first,
`InvalidInput "u"`). With `U_B` the matrix in the magic (Bell) basis and `m = U_B^T U_B`:
`G1 = tr(m)^2 / (16 det u)`, `G2 = re((tr(m)^2 - tr(m^2)) / (4 det u))`. These are Eqs. (28) and (30),
p. 8 of the arXiv PDF, of Zhang et al. 2003 (place read by the planner, 2026-12-26), which also states
that two gates are locally equivalent if and only if `G1` and `G2` are equal. In the paper `G2` is
real for a unitary; the code takes the real part. Examples:
identity `(1, 0, 3)`, CNOT `(0, 0, 1)`, SWAP `(-1, 0, -3)`. Steps of the code: `y = to_magic(u)`;
`m_ij = sum_k y_ki y_kj`; `tr = sum m_kk`; `tr2 = sum_ij m_ij m_ji`; `det = det4(u)`;
`q = conj(det)/|det|^2`; `G1 = (tr^2 q)/16`; `G2 = re(((tr^2 - tr2) q)/4)`. No polish: the result
depends on the entries of `u`.

## makhlin_from_weyl
For `c` in the chamber (any finite triple is accepted, `InvalidInput "c"`
otherwise). The eigenphases of `m` for `Can(c)` are `2 t_k` with
`t = (c0 - c1 + c2, c0 + c1 - c2, -c0 - c1 - c2, -c0 + c1 + c2)`. Steps: `s1 = sum cis(2 t_k)`,
`s2 = sum cis(4 t_k)`, `G1 = s1^2/16`, `G2 = re(s1^2 - s2)/4`. This uses `tr(m) = s1`,
`tr(m^2) = s2` and `det Can = 1` in Eqs. (28), (30), p. 8 of the arXiv PDF, of Zhang et al. 2003
(place read by the planner, 2026-12-26). Convention: the paper writes the gate as
`exp((i/2)(c1 XX + c2 YY + c3 ZZ))`; `Can(c)` of this code has no factor 1/2, so its `c` is one half
of the `c` of the paper. In the paper's form `G1 = cos^2 c1 cos^2 c2 cos^2 c3 - sin^2 c1 sin^2 c2
sin^2 c3 + (i/4) sin 2c1 sin 2c2 sin 2c3`; the code, with `c_k` replaced by `2 c_k`, agrees (test
`citation_values`).

## entangling_power_from_weyl
Not complete (gap list). Formula as coded, with `x_k = sin^2(2 c_k)`:
`(2/9) ((x0 + x1 + x2) - (x0 x1 + x1 x2 + x2 x0))`. The formula is that of the entangling power
(Zanardi 2001; Balakrishnan and Sankaranarayanan 2010), neither read. Input: three finite numbers.

## entangling_power
Not complete (gap list). `(2/9) (1 - |G1|)`, with `G1` from `makhlin_invariants` (`|G1|` by `hypot`).
The relation to the invariants is from the published works named above; no source was read.

## locally_equivalent
Inputs: two unitary 4 x 4 matrices and a tolerance `tol >= 0`, finite
(`InvalidInput` for `u`, `v` and `tol`). Result: true when each of the three Makhlin invariants of
`u` and `v` differ by at most `tol`. The criterion (two gates are locally equivalent if and only if
`G1` and `G2` are equal) is stated in Zhang et al. 2003, Eqs. (28), (30), p. 8 of the arXiv PDF
(place read by the planner, 2026-12-26). The tolerance is the code's own rule for rounded input.
