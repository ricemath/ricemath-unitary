# Methods: weyl

Convention. `u = e^(i g) k1 Can(c0, c1, c2) k2` with `k1`, `k2` products of one-qubit operators,
`Can(a, b, c) = exp(i (a XX + b YY + c ZZ))`, and `pi/4 >= c0 >= c1 >= |c2|`. Units: radians, no
factor of 1/2, not in units of `pi`.

## weyl_coordinates
Calculates the class `c = [c0, c1, c2]` of a two-qubit operator.
Steps that the code does: (1) `x = special_unitary(u)` (checks `"u"` finite and unitarity rule,
polishes, `det x = 1`); (2) `y = magic_basis(x)`; (3) `m = y^T y`, `m_ij = sum_k y_ki y_kj`, `k`
ascending, complex products; (4) `e = symmetric_unitary_eigen(m)`; (5) `weyl_chamber(e.phases)` and
return its `c`. An error in step 4 or 5 becomes `NoValue`.
Why. In the magic basis `kron(a, b)` with `a`, `b` in `SU(2)` is real orthogonal and `Can` is
diagonal, so `y^T y` has the eigenvalues of `Can^2` and does not depend on `k1`, `k2`: the class
follows from the phases `2 t_k` (see `weyl_chamber`). The functions called here are in the gap list
and the source (Zhang et al. 2003, Tucci 2005) was not read, so this function stays in the gap list.

## mirror_weyl_coordinates
Calculates the class of `u SWAP`. Steps: build the `4 x 4` SWAP matrix (entries `(0,0)`, `(1,2)`,
`(2,1)`, `(3,3)` equal to 1); `u SWAP` by the product of `src/linalg.rs`; `weyl_coordinates` of it.
Errors are those of `weyl_coordinates`. The class does not change if SWAP is on the left, because
SWAP conjugates a local operator into a local operator. The code does not derive the class of
`Can(c) SWAP` in closed form; it computes it. Gap list: the source was not read.

## mirror_from_weyl
Calculates the class of `Can(c) SWAP`. Steps: `check_chamber(c)` (`"c"` finite and
`pi/4 >= c0 >= c1 >= |c2|`, each compare within `4096 eps`, else `InvalidInput "c"`);
`canonical_gate(c0, c1, c2)`; `mirror_weyl_coordinates` of it. Gap list: the source was not read.

## cnot_count_from_weyl
Calculates the least number of CNOT gates (with any one-qubit gates) for the class `c`, with the
tolerance `tol` (finite, not negative; `InvalidInput "tol"`; `"c"` is checked first).
Steps: with `small(x) = |x| <= tol`: 0 if `small(c0)`, `small(c1)`, `small(c2)`; else 1 if
`small(c0 - pi/4)`, `small(c1)`, `small(c2)`; else 2 if `small(c2)`; else 3.
The counts 0, 1, 2, 3 are the published results on the CNOT cost (Vatan and Williams 2004; Zhang et
al. 2003); neither was read, so the function stays in the gap list.

## cnot_count
Definition. `cnot_count_from_weyl(weyl_coordinates(u)?, tol)`. Errors: those of `weyl_coordinates`
(`"u"`), then `"tol"`. Rounding of the computed coordinates is why `tol` must be positive in use.

## is_perfect_entangler
Calculates whether `0` is in the convex hull of the four eigenvalues `e^(i 2 l_k)` of
`U_B^T U_B` of `Can(c)`, with `l = (c0 - c1 + c2, c0 + c1 - c2, -c0 - c1 - c2, -c0 + c1 + c2)`.
Steps: `check_chamber(c)`; each angle `2 l_k` is moved to `(-pi, pi]` (subtract or add `2 pi`);
sort the four angles by a fixed network of compares; the answer is true when each of the gaps
between neighbours, and the wrap gap `first - last + 2 pi`, is at most `pi + 16 eps`. Points on a
circle have 0 in their convex hull when no gap is larger than `pi`; the `16 eps` makes CNOT and iSWAP
(on a face) count as perfect. The criterion is Theorem 1, p. 10 of the arXiv PDF, of Zhang et al.
(2003): `U` is a perfect entangler if and only if the convex hull of the eigenvalues of `m(U)`
contains zero (place read by the planner, 2026-12-26).
