//! The KAK (Cartan) decomposition of a two-qubit operator.
//!
//! Status: implemented. Row `KAK-DECOMPOSITION` provides this module and its test file
//! `tests/kak.rs` (spec `spec/kak.yaml`). It calls `crate::local::kron_factor` (row
//! `KRON-FACTOR`).
//!
//! Function (the spec file holds the formula, the input rules, the citations and the routes):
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

use crate::complex::Complex;
use crate::error::{Error, no_value};
use crate::float::Float;
use crate::gates::{kron, rx, ry, rz};
use crate::linalg::{adjoint, at, mul, put, rat};
use crate::types::{ChamberMove, KakDecomposition, Mat2, Mat4, RealMat4};

/// The KAK decomposition of a two-qubit operator:
/// `u = e^(i phase) kron(a0, a1) Can(c0, c1, c2) kron(b0, b1)` with
/// `Can(a, b, c) = exp(i (a XX + b YY + c ZZ))`.
///
/// # Usage
///
/// Recover determinant-one local factors, canonical coordinates, and global phase;
/// use [`weyl_coordinates`](crate::weyl_coordinates) if only coordinates are needed.
/// `u` is a finite row-major `4 x 4` matrix; each real and imaginary component
/// of `u^dagger u - I` must have magnitude at most `2^-10`.
/// The result decomposes its unitary polar factor. Angles are radians, with `phase`
/// in `(-pi, pi]` and `pi/4 >= c0 >= c1 >= |c2|`, subject to the chamber face snap
/// of `4096` machine epsilons (wider for `f32`). Keep the returned global phase.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"u"` for nonfinite entries or a matrix outside the
/// unitarity rule. [`Error::NoValue`] if polishing or any later step fails.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::kak_decompose;
/// use ricemath_unitary::Complex;
/// let mut identity = [[Complex::zero(); 4]; 4];
/// for (k, row) in identity.iter_mut().enumerate() {
///     row[k] = Complex::one();
/// }
/// let d = kak_decompose::<f64>(&identity).unwrap();
/// // The identity has coordinates (0, 0, 0), within 64 machine epsilons.
/// assert!(d.c.into_iter().all(|x| x.abs() <= 64.0 * f64::EPSILON));
/// ```
///
/// # See also
///
/// - [`weyl_coordinates`](crate::weyl_coordinates) — extract only chamber coordinates.
/// - [`kron_factor`](crate::kron_factor) — factor a product operator.
/// - [`canonical_gate`](crate::canonical_gate) — build the nonlocal factor.
/// - [`kron`](crate::kron) — combine the local factors.
pub fn kak_decompose<T: Float>(u: &Mat4<T>) -> Result<KakDecomposition<T>, Error> {
    let (x, g) = crate::special::special_unitary(u)?;
    factor(&x, g).map_err(|_| no_value("KAK decomposition failed"))
}

/// Steps 2 to 7 of the module doc, for `x` of determinant 1 with the phase `g`.
fn factor<T: Float>(x: &Mat4<T>, g: T) -> Result<KakDecomposition<T>, Error> {
    let y = crate::special::magic_basis(x)?;
    let mut m = [[Complex::zero(); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            let mut entry = Complex::zero();
            for k in 0..4 {
                entry = entry + at(&y, k, i) * at(&y, k, j);
            }
            put(&mut m, i, j, entry);
        }
    }
    let e = crate::symunitary::symmetric_unitary_eigen(&m)?;
    let r = crate::chamber::weyl_chamber(e.phases)?;

    let (k1, k2) = orthogonal_factors(&y, &e.o, r.theta)?;

    let one = identity2::<T>();
    let mut left_chain = kron(&one, &one)?;
    let mut right_chain = left_chain;
    for &step in r.moves.iter().take(r.count) {
        apply(step, &mut left_chain, &mut right_chain)?;
    }

    let left = crate::local::kron_factor(&mul(&k1, &left_chain))?;
    let right = crate::local::kron_factor(&mul(&right_chain, &k2))?;

    let mut phase = g + left.phase + right.phase;
    let turn = T::PI + T::PI;
    while phase > T::PI {
        phase = phase - turn;
    }
    while phase <= -T::PI {
        phase = phase + turn;
    }
    Ok(KakDecomposition {
        phase,
        a0: left.a,
        a1: left.b,
        c: r.c,
        b0: right.a,
        b1: right.b,
    })
}

/// Steps 3 and 4 of the module doc: `(K1, K2)` with `x = K1 Can(raw) K2`.
fn orthogonal_factors<T: Float>(
    y: &Mat4<T>,
    o: &RealMat4<T>,
    theta: [T; 4],
) -> Result<(Mat4<T>, Mat4<T>), Error> {
    let mut real_o = [[Complex::zero(); 4]; 4];
    let mut transposed = real_o;
    for i in 0..4 {
        for j in 0..4 {
            put(&mut real_o, i, j, Complex::real(rat(o, i, j)));
            put(&mut transposed, i, j, Complex::real(rat(o, j, i)));
        }
    }
    let mut left = mul(y, &real_o);
    for row in &mut left {
        for (entry, &t) in row.iter_mut().zip(&theta) {
            *entry = Complex::real((*entry * Complex::cis(t).conj()).re);
        }
    }
    let k1 = crate::special::from_magic_basis(&left)?;
    let k2 = crate::special::from_magic_basis(&transposed)?;
    Ok((k1, k2))
}

/// The `2 x 2` identity.
fn identity2<T: Float>() -> Mat2<T> {
    let (o, l) = (Complex::zero(), Complex::one());
    [[l, o], [o, l]]
}

/// The Pauli matrix `X`, `Y` or `Z` for 0, 1 or 2.
fn pauli<T: Float>(axis: usize) -> Mat2<T> {
    let (o, l) = (Complex::zero(), Complex::one());
    let i = Complex::new(T::ZERO, T::ONE);
    match axis {
        0 => [[o, l], [l, o]],
        1 => [[o, -i], [i, o]],
        _ => [[l, o], [o, -l]],
    }
}

/// Step 5 of the module doc for one chamber step: updates `L1` (`left`) and `L2` (`right`).
fn apply<T: Float>(
    step: ChamberMove,
    left: &mut Mat4<T>,
    right: &mut Mat4<T>,
) -> Result<(), Error> {
    match step {
        ChamberMove::None => {}
        ChamberMove::Shift { axis, k } => {
            let one = identity2::<T>();
            let id = kron(&one, &one)?;
            let p = pauli::<T>(axis);
            let pp = kron(&p, &p)?;
            let r = match k.rem_euclid(4) {
                0 => id,
                1 => pp.map(|row| row.map(Complex::mul_i)),
                2 => id.map(|row| row.map(|z| -z)),
                _ => pp.map(|row| row.map(|z| -z.mul_i())),
            };
            *right = mul(&r, right);
        }
        ChamberMove::Swap { i, j } => {
            let v = match (i, j) {
                (0, 1) => rz(T::FRAC_PI_2)?,
                (0, 2) => ry(T::FRAC_PI_2)?,
                _ => rx(T::FRAC_PI_2)?,
            };
            conjugate(&kron(&v, &v)?, left, right);
        }
        ChamberMove::Flip { i, j } => {
            let axis = match (i, j) {
                (0, 1) => 2,
                (0, 2) => 1,
                _ => 0,
            };
            let ip = pauli::<T>(axis).map(|row| row.map(Complex::mul_i));
            conjugate(&kron(&ip, &identity2())?, left, right);
        }
    }
    Ok(())
}

/// `L1 = L1 V`, `L2 = V^dagger L2`.
fn conjugate<T: Float>(v: &Mat4<T>, left: &mut Mat4<T>, right: &mut Mat4<T>) {
    *left = mul(left, v);
    *right = mul(&adjoint(v), right);
}
