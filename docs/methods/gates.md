# Methods: gates

Conventions: `X, Y, Z` are the Pauli matrices, `P^2 = I` for each of them, angles are in radians,
and `c = cos(t/2)`, `s = sin(t/2)` are computed by the `cos` and `sin` of the `Float` trait (libm).
Every function checks its angles for finiteness first (`InvalidInput` with the argument name).
Matrices are row-major, basis order `|00>, |01>, |10>, |11>` for two qubits.

## rx
Definition: `Rx(t) = exp(-i t X / 2)`. Derivation: because `X^2 = I`, the series of the exponential
splits into even and odd powers, `exp(-i h X) = cos(h) I - i sin(h) X` with `h = t/2`. So
`Rx(t) = [[c, -i s], [-i s, c]]`. The code stores `c` on the diagonal and `-i s` off the diagonal.
Range: any finite `t`; the result is unitary.

## ry
Definition: `Ry(t) = exp(-i t Y / 2)`. With `Y^2 = I` the same split gives `cos(h) I - i sin(h) Y`.
Since `-i Y = [[0, -1], [1, 0]]`, `Ry(t) = [[c, -s], [s, c]]` (real entries). Range: any finite `t`.

## rz
Definition: `Rz(t) = exp(-i t Z / 2)`. `Z` is diagonal with `(1, -1)`, so the exponential is
`diag(e^(-i t/2), e^(i t/2)) = diag(c - i s, c + i s)`. Range: any finite `t`.

## u3
Definition: `U3(theta, phi, lambda) = e^(i (phi + lambda)/2) Rz(phi) Ry(theta) Rz(lambda)`.
Derivation: with `Rz(phi) Ry(theta) Rz(lambda) = diag(e^(-i phi/2), e^(i phi/2)) [[c, -s], [s, c]]
diag(e^(-i lambda/2), e^(i lambda/2))` (`c, s` of `theta/2`) the entry `(j, k)` of `Ry` is multiplied by
the row factor `e^(+-i phi/2)` and the column factor `e^(+-i lambda/2)`:
`[[c e^(-i(phi+lambda)/2), -s e^(-i(phi-lambda)/2)], [s e^(i(phi-lambda)/2), c e^(i(phi+lambda)/2)]]`.
Multiplying by `e^(i(phi+lambda)/2)` gives `[[c, -e^(i lambda) s], [e^(i phi) s, e^(i(phi+lambda)) c]]`.
The code builds these four entries with `cis`.

## canonical_gate
Definition: `Can(a, b, c) = exp(i (a XX + b YY + c ZZ))` with `XX = X (x) X` and so on.
Derivation: `XX`, `YY` and `ZZ` commute, so the exponential is the product of three exponentials. On
the span of `|00>, |11>`: `XX|00> = |11>`, `YY|00> = -|11>`, `ZZ|00> = |00>`, so the three act as
`sigma_x`, `-sigma_x`, `I`; the exponent is `i c I + i (a - b) sigma_x` and
`exp = e^(i c) (cos(a-b) I + i sin(a-b) sigma_x)`. On the span of `|01>, |10>`: `XX` and `YY` act as
`sigma_x` and `ZZ` as `-I`, so `exp = e^(-i c) (cos(a+b) I + i sin(a+b) sigma_x)`. The code writes
`p = e^(i c)`, `q = conj(p)`, and the entries `(0,0) = (3,3) = p cos(a-b)`, `(0,3) = (3,0) = i p sin(a-b)`,
`(1,1) = (2,2) = q cos(a+b)`, `(1,2) = (2,1) = i q sin(a+b)`; all other entries are 0.
Range: any finite `a, b, c`; the result is unitary.

## kron
Definition: `(A (x) B)[2p + r][2q + s] = A[p][q] B[r][s]` for `A, B` in 2 x 2. The code makes the 16
complex products in the loop order `p, q, r, s`. Inputs: entries must be finite (`InvalidInput`
otherwise); the inputs need not be unitary.

## rxx
Definition: `Rxx(t) = exp(-i t XX / 2)`. Because `XX^2 = I`, `exp = c I - i s XX`. `XX` maps basis
state `i` to `3 - i` with sign `+1`, so the matrix has `c` on the diagonal and `-i s` on the anti-diagonal.

## ryy
Definition: `Ryy(t) = exp(-i t YY / 2)`. As above with `YY^2 = I`: `c I - i s YY`. `YY` maps `|00>`,
`|01>`, `|10>`, `|11>` to `-|11>`, `|10>`, `|01>`, `-|00>`, so the anti-diagonal signs are
`(-1, +1, +1, -1)`; the code multiplies `-i s` by these signs.

## rzz
Definition: `Rzz(t) = exp(-i t ZZ / 2)`. `ZZ` is diagonal with `(1, -1, -1, 1)`, so the matrix is
`diag(c - i s z_k)` with `z = (1, -1, -1, 1)`.

## cphase
Definition: `diag(1, 1, 1, e^(i phi))`. The code writes three ones and `cis(phi)`.

## fsim
Definition (this library): the block matrix with `1` at `|00>`, `[[cos theta, -i sin theta], [-i sin theta, cos theta]]`
on `|01>, |10>`, and `e^(-i phi)` at `|11>`. The code builds it with `cos`, `sin` and `cis(-phi)`.

## controlled
Definition: `controlled(U) = [[I, 0], [0, U]]`, the control on the first qubit. The code copies
`U` into rows and columns 2 and 3 and writes ones at `(0,0)` and `(1,1)`. `U` must be unitary
(`InvalidInput "u"` otherwise).
