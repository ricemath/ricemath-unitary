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
For three finite coordinates it returns four numbers, sorted from the largest: `sqrt` of
`cc1 cc2 cc3 + ss1 ss2 ss3`, `cc1 ss2 ss3 + ss1 cc2 cc3`, `ss1 cc2 ss3 + cc1 ss2 cc3`,
`ss1 ss2 cc3 + cc1 cc2 ss3`, with `cc_k = cos^2 c_k`, `ss_k = sin^2 c_k`.
Derivation. Start: `Can(c) = exp(i (c1 XX + c2 YY + c3 ZZ))` (code convention, no factor 1/2), and the
operator Schmidt decomposition `U = sum_k s_k A_k (x) B_k` with `A_k`, `B_k` orthonormal sets under the
trace inner product, `sum s_k^2 = 1` for a unitary `U` with `Tr(U^dagger U) = 4`.
Step 1. `XX`, `YY`, `ZZ` commute (each pair of factors anticommutes in two places), so
`Can(c) = e^(i c1 XX) e^(i c2 YY) e^(i c3 ZZ)`. Each `P` squares to `II`, so
`e^(i c P) = cos c II + i sin c P`.
Step 2. `(XX)(YY) = (XY) (x) (XY) = (iZ) (x) (iZ) = -ZZ`; likewise `(YY)(ZZ) = -XX` and
`(ZZ)(XX) = -YY`; and `(XX)(YY)(ZZ) = -ZZ ZZ = -II`.
Step 3. Multiply out the three factors and write `k_a = cos c_a`, `n_a = sin c_a`. The term with no
Pauli factor is `k1 k2 k3`; the term with all three is `i^3 n1 n2 n3 (-II) = i n1 n2 n3 II`. So
`II` has the coefficient `k1 k2 k3 + i n1 n2 n3`. The `XX` terms are `i n1 k2 k3 XX` and
`(i n2)(i n3) k1 (YY)(ZZ) = -n2 n3 k1 (-XX) = k1 n2 n3 XX`, so its coefficient is
`i n1 k2 k3 + k1 n2 n3`. By exchanging the indices, `YY` has `i n2 k1 k3 + k2 n1 n3` and `ZZ` has
`i n3 k1 k2 + k3 n1 n2`.
Step 4. `II`, `XX`, `YY`, `ZZ` are orthogonal under `Tr(A^dagger B)` with the norm squared 4. So
`Can(c) = sum_P g_P P` with `P = A (x) B` already a product of two Pauli operators, and the Schmidt
coefficient of each term is `|g_P|` (the Paulis have the same norm, so all are scaled alike). The
squares are `k1^2 k2^2 k3^2 + n1^2 n2^2 n3^2` (`II`; the cross term has no real part to add because
the two parts of the coefficient have a phase difference of `pi/2`), `n1^2 k2^2 k3^2 + k1^2 n2^2 n3^2`
(`XX`) and the two analogues. These are the four numbers under the root in the list above (the code
sorts them), and their sum is `(c1^2 + s1^2)(c2^2 + s2^2)(c3^2 + s3^2) = 1`.

## operator_entanglement_from_weyl
Result `1 - sum_k s_k^4` with `s_k` from `operator_schmidt_from_weyl`. Derivation: the operator
entanglement is the linear entropy of the squared Schmidt coefficients, `1 - sum_k (s_k^2)^2`, and
the four `s_k^2` are derived in `operator_schmidt_from_weyl`, so the code sums the fourth powers. Range
`[0, 3/4]`: the sum of the `s_k^2` is 1 and there are four, so `sum s_k^4 >= 1/4`; SWAP, with all four
squares equal to `1/4`, gives `3/4`; a product operator, with one square equal to 1, gives 0.

## operator_entanglement
`x = polish(u)`; `R` is the realignment of `x`:
`R[i][j] = x[2 (i/2) + j/2][2 (i%2) + j%2]`; `Q = R R^dagger`; `purity` = the sum of `|Q_ij|^2`; the
result is `1 - purity/16`.
Derivation. With the Schmidt form `x = sum_k s_k A_k (x) B_k` of `operator_schmidt_from_weyl` (`A_k`,
`B_k` orthonormal under the trace inner product, up to the factor 2 per side), the realignment puts
the index pair of the first qubit in the row and the pair of the second in the column, so
`R = sum_k (2 s_k) |a_k><b_k|` with orthonormal vectors `a_k`, `b_k` (the vectorised `A_k/sqrt 2` and
`B_k/sqrt 2`, and `Tr(x^dagger x) = 4`). So `R` has the singular values `2 s_k`, `Q = R R^dagger` has
the eigenvalues `4 s_k^2`, and `purity = Tr(Q^2) = 16 sum_k s_k^4`. Then `1 - purity/16 =
1 - sum_k s_k^4`, the linear entropy of the squared Schmidt coefficients. This is the same value as
`operator_entanglement_from_weyl` for the canonical gate of `x`.
