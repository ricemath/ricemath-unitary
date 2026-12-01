//! The KAK (Cartan) decomposition of a two-qubit operator.
//!
//! Status: planned. Row `KAK-DECOMPOSITION` writes this module and its test file
//! `tests/kak.rs`, and sets `status: implemented` in `spec/kak.yaml`. Nothing else is in this
//! file yet. It needs `crate::local::kron_factor` (row `KRON-FACTOR`).
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn kak_decompose<T: Float>(u: &Mat4<T>) -> Result<KakDecomposition<T>, Error>
//! ```
//!
//! Convention (`crate::types::KakDecomposition`):
//! `u = e^(i phase) kron(a0, a1) Can(c0, c1, c2) kron(b0, b1)`, `a0, a1, b0, b1` in `SU(2)`,
//! `c` the Weyl chamber coordinates (the same values as `weyl_coordinates` of row
//! `WEYL-CHAMBER-COORDINATES`, from the same seed steps). The decomposition is that of the
//! unitary polar factor of `u`.
//!
//! Inputs: the checks of `crate::special::special_unitary` (name `"u"`).
//!
//! Method (call the seed functions, do not write them again; an error of steps 2 to 7 other
//! than that of step 1 is `Error::NoValue`):
//!
//! ```text
//! 1. (x, g) = crate::special::special_unitary(u)?
//! 2. y = crate::special::magic_basis(&x)?;  m_ij = sum_k y_ki y_kj  (k ascending)
//!    e = crate::symunitary::symmetric_unitary_eigen(&m)?;  r = crate::chamber::weyl_chamber(e.phases)?
//! 3. F = diag(cis(r.theta[k]));  O = e.o (real, det 1);  OL = re(y O conj(F))  (real 4 x 4)
//! 4. K1 = from_magic(OL);  K2 = from_magic(O^T)   (crate::special::from_magic_basis)
//!    now x = K1 Can(r.raw) K2  (Can = crate::gates::canonical_gate)
//! 5. L1 = I, L2 = I; for each step of r.moves[..r.count] (the gate identities of the
//!    module doc of `chamber`):
//!      Shift { axis, k }: L2 = R L2 with R = (i P x P)^(k mod 4): I, i PP, -I, -i PP
//!      Swap { i, j }:     L1 = L1 V,  L2 = V^dagger L2,  V = kron(v, v)
//!      Flip { i, j }:     L1 = L1 W,  L2 = W^dagger L2,  W = kron(i P, I)
//!    now x = (K1 L1) Can(r.c) (L2 K2)
//! 6. left = crate::local::kron_factor(&(K1 L1))?;  right = crate::local::kron_factor(&(L2 K2))?
//! 7. phase = g + left.phase + right.phase, then into (-pi, pi] (- 2 pi while > pi, + 2 pi
//!    while <= -pi);  a0 = left.a, a1 = left.b, c = r.c, b0 = right.a, b1 = right.b
//! ```
//!
//! The fixture rows compare `c`; the tests check the product against `u` with a bound that
//! counts the unitarity defect of `u`, and `det = 1` of the four factors.
