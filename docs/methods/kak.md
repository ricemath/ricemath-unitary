# Methods: kak

## kak_decompose
Not complete (gap list). Result: `u = e^(i phase) (a0 (x) a1) Can(c0, c1, c2) (b0 (x) b1)` with the
four factors in `SU(2)` and `c` in the Weyl chamber, for the unitary polar factor of `u`.
Steps the code does:
1. `(x, g) = special_unitary(u)`: the `SU(4)` part `x` and the phase `g` (errors of `u` are those of
   this function).
2. `y = magic_basis(x)`, `m = y^T y`, the eigen-decomposition `symmetric_unitary_eigen(m)` (phases and
   a real orthogonal `O`), and `weyl_chamber(phases)` (steps and `theta`).
3. `OL = re(y O conj(F))` with `F = diag(cis(theta_k))`; `K1 = from_magic(OL)`,
   `K2 = from_magic(O^T)`; then `x = K1 Can(raw) K2`.
4. For each chamber step the identities of `docs/methods/chamber.md` give local operators: a
   `Shift` multiplies the right chain by `(i P (x) P)^(k mod 4)`; a `Swap` and a `Flip` multiply the
   left chain by `V` or `W` and the right chain by its adjoint. Now `x = (K1 L1) Can(c) (L2 K2)`.
5. `kron_factor` splits each of the two local products; the phase is `g + left + right`, reduced
   into `(-pi, pi]`. Any failure of steps 2 to 5 is reported as `NoValue "KAK decomposition failed"`.
The sources (Tucci 2005, Vatan and Williams 2004, Zhang et al. 2003) were not read.

## three_cnot_angles
Not complete (gap list). For `c` (three finite numbers) it returns
`(pi/2 - 2 c2, 2 c0 - pi/2, pi/2 - 2 c1)`. These are the angles of the three-CNOT circuit of
Vatan and Williams 2004 (not read); the code does not derive them.

## three_cnot_circuit
Not complete (gap list). For three finite angles `t1, t2, t3` it multiplies, left to right,
`I (x) Rz(pi/2)`, `CNOT21`, `Rz(t1) (x) Ry(t2)`, `CNOT12`, `I (x) Ry(t3)`, `CNOT21`,
`Rz(-pi/2) (x) I` (4 x 4 products in this order), where `CNOT12 = controlled(X)` and `CNOT21` is the
same matrix with the two qubits swapped. The circuit is that of Vatan and Williams 2004 (not read).

## synthesize
Not complete (gap list). `synthesize(u)`: `k = kak_decompose(u)`, the circuit
`three_cnot_circuit(three_cnot_angles(k.c))`, and the product
`e^(i phase) (a0 (x) a1) circuit (b0 (x) b1)`. It repeats `u` (with the unitary polar factor) up to
rounding if the circuit is right; the circuit is from the source that was not read.
