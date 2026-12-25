# Methods: symunitary

## symmetric_unitary_eigen
Calculates `(phases, O)` with `m = O diag(e^(i phases)) O^T` for a symmetric unitary `4 x 4` matrix
`m` (`m = m^T`, not Hermitian). `phases` are in radians, ascending, in `[-pi, pi]`; `O` is real
orthogonal with `det O = 1`.
Equations. Write `m = A + i B` with `A`, `B` real symmetric. `m^dagger m = I` and `m = m^T` give
`A B = B A`, so one real orthogonal `O` makes both diagonal (two commuting real symmetric matrices
are simultaneously diagonalizable). The eigenvalue `k` is `A_kk + i B_kk`; its phase is `arg` of it.
Steps that the code does:
1. Check `m` is finite, obeys the unitarity rule and is symmetric to `2^-10` (`InvalidInput "m"`).
   Copy the lower triangle into the upper triangle, then `polish` (Newton-Schulz, design point C6;
   `NoValue` when it does not converge).
2. `A = re`, `B = im` of the lower triangle, mirrored; `O = I`; `n2 = sum (A_ij^2 + B_ij^2)`.
3. Before each sweep compute `off = sum_{i != j} (A_ij^2 + B_ij^2)`. Stop when `off <= 64 eps^2 n2`.
   After 32 sweeps without it: `NoValue`.
4. A sweep visits `(p, q)` = `(0,1), (0,2), (0,3), (1,2), (1,3), (2,3)`. Skip a plane with
   `A_pq = B_pq = 0`. Else `x1 = A_pp - A_qq`, `y1 = 2 A_pq`, `x2 = B_pp - B_qq`, `y2 = 2 B_pq`,
   `t = atan2(-2 (x1 y1 + x2 y2), (x1^2 + x2^2) - (y1^2 + y2^2)) / 4`; rotate the columns, then the
   rows, of `A` and `B` by the angle `t` in the plane `(p, q)`, and the columns of `O`. The angle
   minimizes the joint off-diagonal `(p, q)` weight of `A` and `B`: this is the joint Jacobi method
   of the module doc of `src/symunitary.rs`.
5. `phases_k = arg(A_kk + i B_kk)`; stable insertion sort ascending, the columns of `O` move with
   them; if `det O < 0` change the sign of column 0.
Limit. Columns of `O` for equal phases are not unique. The rotation formula is not derived here and
the source (Cardoso and Souloumiac 1996 is the nearest) was not read, so the function stays in the
gap list.
