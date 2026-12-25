# Methods: local

## kron_factor
Equation: `u = e^(i phase) (a (x) b)` with `a`, `b` in `SU(2)`. The pair `(-a, -b)` gives the same
product; the code picks one by the principal square root. Input: a 4 x 4 `u` (finite, unitarity rule,
`InvalidInput "u"`). The factors belong to the unitary polar factor `x = polish(u)`.
Derivation: if `x = e^(i phase) (A (x) B)`, then `x[2p + r][2q + s] = e^(i phase) A[p][q] B[r][s]`.
So for a fixed entry `(i, j)` with `p = i/2, r = i%2, q = j/2, s = j%2`: the 2 x 2 array
`x[2p' + r][2q' + s]` (varying `p', q'`) equals `e^(i phase) B[r][s] A`, a scalar multiple of `A`, and
`x[2p + r'][2q + s']` equals `e^(i phase) A[p][q] B`, a multiple of `B`. A scalar multiple `kM`
of an `SU(2)` matrix has `det = k^2`, so dividing by `z = sqrt(det)` (principal root,
`sqrt|det| cis(arg det / 2)`) gives `M` up to sign. The phase is then fixed by the pivot entry:
`phase = arg(x_ij conj(A[p][q] B[r][s]))`.
Steps: `x = polish(u)`; `mx` = largest `|x_ij|`; the pivot is the first entry in row-major order with
`|x_ij| >= 0.99609375 mx` (a nearly largest entry avoids a division by a small number); build the two
blocks; normalise each to determinant 1; compute the phase; the residual is the largest real or
imaginary part of `x - e^(i phase) A (x) B`; if it is above `2^-10` (or not a number, as for a
singular block), return `NoValue "not a product of one-qubit operators"`. The polar factor step
`polish` has its own method (a later part).

## operator_schmidt_from_weyl
Not complete (gap list). For three finite coordinates it returns four numbers, sorted from the
largest: `sqrt` of `cc1 cc2 cc3 + ss1 ss2 ss3`, `cc1 ss2 ss3 + ss1 cc2 cc3`,
`ss1 cc2 ss3 + cc1 ss2 cc3`, `ss1 ss2 cc3 + cc1 cc2 ss3`, with `cc_k = cos^2 c_k`, `ss_k = sin^2 c_k`.
These are the operator Schmidt coefficients (Zanardi 2001, not read); the code does not derive them.

## operator_entanglement_from_weyl
Not complete (gap list). `1 - sum_k s_k^4` with `s` from `operator_schmidt_from_weyl`. The definition
is from Zanardi 2001 (not read).

## operator_entanglement
Not complete (gap list). `x = polish(u)`; `R` is the realignment of `x`:
`R[i][j] = x[2 (i/2) + j/2][2 (i%2) + j%2]`; `Q = R R^dagger`; `purity` = the sum of `|Q_ij|^2`; the
result is `1 - purity/16`. The definition is from Zanardi 2001 (not read).
