# Methods: overlap

## unitarity_defect
Definition. For a `d x d` operator `U` the result is
`max_ij max(|re (U^dagger U - I)_ij|, |im (U^dagger U - I)_ij|)`, with
`(U^dagger U)_ij = sum_k conj(u_ki) u_kj`. No unit. It is 0 for an exactly unitary `U`.
Steps that the code does: check `d` in `1..=MAX_DIM` (`InvalidInput "d"`); check that `u` has `d*d`
entries and all are finite (`InvalidInput "u"`); then `defect_slice` forms each entry of
`U^dagger U` with `k` ascending, subtracts 1 on the diagonal, and keeps the largest absolute real or
imaginary part. The function does not test the unitarity rule: it measures it (the rule of the other
functions is `defect <= 2^-10`).

## trace_overlap
Definition. `Tr(U^dagger V) = sum_i (U^dagger V)_ii = sum_ij conj(u_ij) v_ij` for two `d x d`
operators. Complex, no unit; it is not divided by `d`.
Steps that the code does: check `d` in `1..=MAX_DIM` (`InvalidInput "d"`); check `u`, then `v`, for
`d*d` finite entries with defect at most `2^-10` (`InvalidInput "u"`, `"v"`); then sum
`conj(u_k) * v_k` over `k = 0..d*d` in row-major order, starting from 0.
Range. For unitary operators `|t| <= d`, with equality when `V = e^(i g) U`: by the Cauchy-Schwarz
inequality on the entry vectors, each of norm `sqrt(d)`, `|t| <= d`; equality needs `v = w u` with
`|w| = 1`.
