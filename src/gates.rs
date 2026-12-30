//! Gate matrices: the one-qubit rotations, the `U3` gate, the two-qubit canonical gate and the
//! Kronecker product of two one-qubit operators.
//!
//! The specification is in spec/gates.yaml and the tests are in tests/gates.rs. The tests of
//! every module build their operators with these functions.
//!
//! Conventions: `Rx(t) = exp(-i t X / 2)`, `Ry(t) = exp(-i t Y / 2)`, `Rz(t) = exp(-i t Z / 2)`;
//! `U3(theta, phi, lambda) = e^(i (phi + lambda) / 2) Rz(phi) Ry(theta) Rz(lambda)`; the
//! canonical gate `Can(a, b, c) = exp(i (a XX + b YY + c ZZ))`. Angles are in radians.
//!
//! Method (`tools/oracle/mirror.py` follows it): `h = t * 1/2`, `c = cos h`, `s = sin h` by
//! the `Float` trait (libm); `cis(x) = (cos x, sin x)`; products and sums in the order of the
//! formulas of each function doc.

use crate::complex::Complex;
use crate::error::{Error, check_entries, check_finite, check_unitary, no_nan_matrix};
use crate::float::Float;
use crate::linalg::{at, put};
use crate::types::{Mat2, Mat4};

/// `(cos(t/2), sin(t/2))`.
fn half<T: Float>(t: T) -> (T, T) {
    let h = t * T::HALF;
    (h.cos(), h.sin())
}

/// Builds the gate that turns one qubit about the X axis by an angle that you give. You need it
/// when you build a circuit from simple turns.
///
/// The rotation `Rx(theta) = exp(-i theta X / 2) = [[c, -i s], [-i s, c]]`, with
/// `c = cos(theta/2)`, `s = sin(theta/2)`.
///
/// # Usage
///
/// Build a one-qubit X rotation; use [`ry`] or [`rz`] for the other axes.
/// `theta` is any finite angle in radians, with no interval restriction.
/// The convention is `exp(-i theta X / 2)`: pass the full rotation angle, not
/// its half angle or a value in degrees. A pi rotation is `-i X`, not `X`.
///
/// Numeric policy: units are radians; the valid range is every finite angle. The
/// computation runs in the type `T` of the caller (`f32` or `f64`), with no
/// widening: an `f32` call has `f32` rounding in `cos` and `sin`.
/// Citation: the formula is the standard `exp(-i theta X / 2)`; the locator in a
/// source text is `missing` (the text was not read).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::rx;
/// let x = rx(core::f64::consts::PI).unwrap(); // -i X
/// assert!(x[0][0].re.abs() < 1e-16 && (x[0][1].im + 1.0).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// Use [`ry`] and [`rz`] for the other two axes. Use [`u3`]
/// for a general gate in one call. [`zxz_angles`](crate::zxz_angles) gives angles that use this
/// gate as the middle turn. The method is described in [Bloch
/// sphere](https://en.wikipedia.org/wiki/Bloch_sphere).
///
/// # See also
///
/// - [`ry`] — rotate about Y.
/// - [`rz`] — rotate about Z.
/// - [`zxz_angles`](crate::zxz_angles) — extract a sequence using X rotations.
///
/// # References
///
/// - Method: `docs/methods/gates.md#rx`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn rx<T: Float>(theta: T) -> Result<Mat2<T>, Error> {
    check_finite("theta", theta)?;
    let (c, s) = half(theta);
    let d = Complex::real(c);
    let o = Complex::new(T::ZERO, -s);
    Ok([[d, o], [o, d]])
}

/// Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it
/// when you build a circuit from simple turns.
///
/// The rotation `Ry(theta) = exp(-i theta Y / 2) = [[c, -s], [s, c]]`, with
/// `c = cos(theta/2)`, `s = sin(theta/2)`.
///
/// # Usage
///
/// Build a one-qubit Y rotation; use [`rx`] or [`rz`] for the other axes.
/// `theta` is any finite angle in radians, with no interval restriction.
/// The convention is `exp(-i theta Y / 2)`: pass the full rotation angle, not
/// its half angle or a value in degrees. Use [`u3`] when outer phases are needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::ry;
/// let y = ry(0.0_f32).unwrap();
/// assert!((y[0][0].re - 1.0).abs() <= 0.0 && y[1][0].re.abs() <= 0.0);
/// ```
///
/// # How it fits
///
/// Use [`rx`] and [`rz`] for the other two axes. Use [`u3`]
/// when you also need the outer phases. [`zyz_angles`](crate::zyz_angles) gives angles that use
/// this gate as the middle turn. The method is described in [Bloch
/// sphere](https://en.wikipedia.org/wiki/Bloch_sphere).
///
/// # See also
///
/// - [`rx`] — rotate about X.
/// - [`rz`] — rotate about Z.
/// - [`zyz_angles`](crate::zyz_angles) — extract a sequence using Y rotations.
///
/// # References
///
/// - Method: `docs/methods/gates.md#ry`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn ry<T: Float>(theta: T) -> Result<Mat2<T>, Error> {
    check_finite("theta", theta)?;
    let (c, s) = half(theta);
    Ok([
        [Complex::real(c), Complex::real(-s)],
        [Complex::real(s), Complex::real(c)],
    ])
}

/// Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it
/// when you build a circuit from simple turns.
///
/// The rotation `Rz(theta) = exp(-i theta Z / 2) = diag(e^(-i theta/2), e^(i theta/2))`, as
/// `diag((c, -s), (c, s))` with `c = cos(theta/2)`, `s = sin(theta/2)`.
///
/// # Usage
///
/// Build a one-qubit Z rotation; use [`rx`] or [`ry`] for the other axes.
/// `theta` is any finite angle in radians, with no interval restriction.
/// The convention is `exp(-i theta Z / 2)`: pass the full rotation angle, not
/// its half angle or a value in degrees. A pi rotation is `-i Z`, not `Z`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::rz;
/// let z = rz(core::f64::consts::PI).unwrap(); // -i Z
/// assert!((z[0][0].im + 1.0).abs() < 1e-16 && (z[1][1].im - 1.0).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// Use [`rx`] and [`ry`] for the other two axes. [`u3`] is two
/// of these turns around a Y turn, with a global phase. [`zyz_angles`](crate::zyz_angles) finds
/// the angles of such a chain. The method is described in [Bloch
/// sphere](https://en.wikipedia.org/wiki/Bloch_sphere).
///
/// # See also
///
/// - [`rx`] — rotate about X.
/// - [`ry`] — rotate about Y.
/// - [`u3`] — build a gate with two outer phases.
///
/// # References
///
/// - Method: `docs/methods/gates.md#rz`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn rz<T: Float>(theta: T) -> Result<Mat2<T>, Error> {
    check_finite("theta", theta)?;
    let (c, s) = half(theta);
    Ok([
        [Complex::new(c, -s), Complex::zero()],
        [Complex::zero(), Complex::new(c, s)],
    ])
}

/// Builds any one-qubit gate from three angles. You need it when a machine takes gates in the
/// form of three angles.
///
/// The gate `U3(theta, phi, lambda) = [[c, -e^(i lambda) s], [e^(i phi) s, e^(i (phi + lambda)) c]]`
/// with `c = cos(theta/2)`, `s = sin(theta/2)`; it equals
/// `e^(i (phi + lambda) / 2) Rz(phi) Ry(theta) Rz(lambda)`.
///
/// # Usage
///
/// Build a general one-qubit gate from `theta`, `phi`, and `lambda`, each any finite
/// angle in radians with no interval restriction. Use [`ry`] for a lone Y rotation.
/// U3 equals `e^(i (phi + lambda)/2) Rz(phi) Ry(theta) Rz(lambda)`; do not discard
/// that phase when comparing matrices. Supply angles in radians, not degrees.
/// The sum `phi + lambda` is rounded to the chosen float type.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"`, `"phi"` or `"lambda"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::u3;
/// let pi = core::f64::consts::PI;
/// let h = u3(pi / 2.0, 0.0, pi).unwrap(); // the Hadamard gate
/// assert!((h[1][1].re + 0.5_f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`u3_angles`](crate::u3_angles) is the inverse: it gives the three angles for a matrix. Use
/// [`ry`] when you need a lone Y turn. The method is described in [Euler
/// angles](https://en.wikipedia.org/wiki/Euler_angles).
///
/// # See also
///
/// - [`u3_angles`](crate::u3_angles) — extract the parameters and global phase.
/// - [`ry`] — build a Y rotation without outer phases.
///
/// # References
///
/// - Method: `docs/methods/gates.md#u3`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn u3<T: Float>(theta: T, phi: T, lambda: T) -> Result<Mat2<T>, Error> {
    check_finite("theta", theta)?;
    check_finite("phi", phi)?;
    check_finite("lambda", lambda)?;
    let (c, s) = half(theta);
    no_nan_matrix([
        [Complex::real(c), -Complex::cis(lambda).scale(s)],
        [
            Complex::cis(phi).scale(s),
            Complex::cis(phi + lambda).scale(c),
        ],
    ])
}

/// Builds the core part of a two-qubit gate from three numbers. You need it to make a test
/// gate, or to put back the core part after a KAK decomposition.
///
/// The canonical gate `Can(a, b, c) = exp(i (a XX + b YY + c ZZ))`.
///
/// # Usage
///
/// Build the nonlocal two-qubit factor of a KAK decomposition; use [`kron`]
/// for a product of independent one-qubit gates.
/// `a`, `b`, and `c` are any finite angles in radians; no chamber restriction applies.
/// The exponent is `+i (a XX + b YY + c ZZ)`, with neither the minus sign nor
/// half-angle factor of [`rx`]. The sums `a - b` and `a + b` are rounded to the
/// chosen float type; coordinates outside the chamber are accepted.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"a"`, `"b"` or `"c"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::canonical_gate;
/// let q = core::f64::consts::FRAC_PI_4;
/// let swap_like = canonical_gate(q, q, q).unwrap(); // e^(i pi/4) SWAP
/// assert!((swap_like[1][2].abs() - 1.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`kak_decompose`](crate::kak_decompose) splits a gate into this core part and one-qubit
/// gates, and [`weyl_coordinates`](crate::weyl_coordinates) gives its three numbers. Use
/// [`kron`] to put one-qubit gates around it. The method is described in [KAK
/// decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition).
///
/// # See also
///
/// - [`kak_decompose`](crate::kak_decompose) — extract canonical and local factors.
/// - [`weyl_coordinates`](crate::weyl_coordinates) — extract chamber coordinates.
/// - [`kron`] — combine independent one-qubit operators.
///
/// # References
///
/// - Method: `docs/methods/gates.md#canonical_gate`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn canonical_gate<T: Float>(a: T, b: T, c: T) -> Result<Mat4<T>, Error> {
    check_finite("a", a)?;
    check_finite("b", b)?;
    check_finite("c", c)?;
    let p = Complex::cis(c);
    let q = p.conj();
    let d = a - b;
    let s = a + b;
    let mut m = [[Complex::zero(); 4]; 4];
    let outer = p.scale(d.cos());
    let outer_x = p.mul_i().scale(d.sin());
    let inner = q.scale(s.cos());
    let inner_x = q.mul_i().scale(s.sin());
    put(&mut m, 0, 0, outer);
    put(&mut m, 3, 3, outer);
    put(&mut m, 0, 3, outer_x);
    put(&mut m, 3, 0, outer_x);
    put(&mut m, 1, 1, inner);
    put(&mut m, 2, 2, inner);
    put(&mut m, 1, 2, inner_x);
    put(&mut m, 2, 1, inner_x);
    no_nan_matrix(m)
}

/// Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two
/// gates act at the same time on two different qubits.
///
/// The Kronecker product `kron(a, b)[2p + r][2q + s] = a[p][q] b[r][s]` (the first factor acts
/// on the first, most significant qubit).
///
/// # Usage
///
/// Combine two one-qubit matrices into a two-qubit operator; use
/// [`kron_factor`](crate::kron_factor) to recover factors from a product operator.
/// `a` and `b` are row-major `2 x 2` matrices with finite entries; they need not
/// be unitary. The result uses basis index `2 q0 + q1`: `a` acts on the most
/// significant qubit. Reversing the factors changes which qubit each acts on.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"a"` or `"b"` for a NaN or infinite entry.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::Complex;
/// use ricemath_unitary::kron;
/// let x = [[Complex::zero(), Complex::one()], [Complex::one(), Complex::zero()]];
/// let id = [[Complex::one(), Complex::zero()], [Complex::zero(), Complex::one()]];
/// let xi = kron::<f64>(&x, &id).unwrap();
/// assert!((xi[2][0] - Complex::one()).abs() <= 0.0); // |00> -> |10>
/// assert!(xi[0][0].abs() <= 0.0);
/// ```
///
/// # How it fits
///
/// [`kron_factor`](crate::kron_factor) is the inverse for a gate that does not entangle.
/// [`canonical_gate`] builds the part that does entangle.
/// [`kron_batch`](crate::kron_batch) does many pairs in one call. The method is described in
/// [Kronecker product](https://en.wikipedia.org/wiki/Kronecker_product).
///
/// # See also
///
/// - [`kron_factor`](crate::kron_factor) — recover one-qubit factors.
/// - [`canonical_gate`] — build a nonlocal two-qubit gate.
///
/// # References
///
/// - Method: `docs/methods/gates.md#kron`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn kron<T: Float>(a: &Mat2<T>, b: &Mat2<T>) -> Result<Mat4<T>, Error> {
    check_entries("a", a)?;
    check_entries("b", b)?;
    let mut m = [[Complex::zero(); 4]; 4];
    for p in 0..2 {
        for q in 0..2 {
            for r in 0..2 {
                for s in 0..2 {
                    put(&mut m, 2 * p + r, 2 * q + s, at(a, p, q) * at(b, r, s));
                }
            }
        }
    }
    Ok(m)
}

/// The two-qubit rotation `c I - i s P P` with `c = cos(theta/2)`, `s = sin(theta/2)`. `signs` holds
/// the entries of `P P`: on the anti-diagonal (`X`, `Y`; row `i`, column `3 - i`) when `anti`,
/// else on the diagonal (`Z`).
fn pauli_pair<T: Float>(
    name: &'static str,
    theta: T,
    anti: bool,
    signs: [T; 4],
) -> Result<Mat4<T>, Error> {
    check_finite(name, theta)?;
    let (c, s) = half(theta);
    let mut m = [[Complex::zero(); 4]; 4];
    for (i, sign) in signs.iter().enumerate() {
        let j = if anti { 3 - i } else { i };
        if anti {
            put(&mut m, i, i, Complex::real(c));
            put(&mut m, i, j, Complex::new(T::ZERO, -(s * *sign)));
        } else {
            put(&mut m, i, i, Complex::new(c, -(s * *sign)));
        }
    }
    Ok(m)
}

/// The gate `Rxx(theta) = exp(-i theta XX / 2) = cos(theta/2) I - i sin(theta/2) kron(X, X)`.
///
/// # Usage
/// Pass an angle in radians to construct an XX interaction.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::gates::rxx;
/// let m = rxx(core::f64::consts::PI).unwrap(); // -i kron(X, X)
/// assert!((m[0][3].im + 1.0).abs() < 1e-15 && m[0][0].re.abs() < 1e-15);
/// ```
///
/// # See also
/// [`ryy`].
///
/// # References
///
/// - Method: `docs/methods/gates.md#rxx`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn rxx<T: Float>(theta: T) -> Result<Mat4<T>, Error> {
    pauli_pair("theta", theta, true, [T::ONE; 4])
}

/// The gate `Ryy(theta) = exp(-i theta YY / 2) = cos(theta/2) I - i sin(theta/2) kron(Y, Y)`.
///
/// # Usage
/// Pass an angle in radians to construct a YY interaction.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::gates::ryy;
/// let m = ryy(core::f64::consts::PI).unwrap(); // -i kron(Y, Y)
/// assert!((m[0][3].im - 1.0).abs() < 1e-15 && (m[1][2].im + 1.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`rxx`].
///
/// # References
///
/// - Method: `docs/methods/gates.md#ryy`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn ryy<T: Float>(theta: T) -> Result<Mat4<T>, Error> {
    pauli_pair("theta", theta, true, [-T::ONE, T::ONE, T::ONE, -T::ONE])
}

/// The gate `Rzz(theta) = exp(-i theta ZZ / 2) = cos(theta/2) I - i sin(theta/2) kron(Z, Z)`,
/// the diagonal `(c - i s, c + i s, c + i s, c - i s)`.
///
/// # Usage
/// Pass an angle in radians to construct a ZZ interaction.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::gates::rzz;
/// let m = rzz(0.0_f64).unwrap();
/// assert!((m[3][3].re - 1.0).abs() < 1e-15 && m[1][1].im.abs() < 1e-15);
/// ```
///
/// # See also
/// [`canonical_gate`].
///
/// # References
///
/// - Method: `docs/methods/gates.md#rzz`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn rzz<T: Float>(theta: T) -> Result<Mat4<T>, Error> {
    pauli_pair("theta", theta, false, [T::ONE, -T::ONE, -T::ONE, T::ONE])
}

/// The controlled phase `CPhase(phi) = diag(1, 1, 1, e^(i phi))`.
///
/// # Usage
/// Pass the phase in radians to construct a controlled phase gate.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"phi"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::gates::cphase;
/// let m = cphase(core::f64::consts::PI).unwrap(); // CZ
/// assert!((m[3][3].re + 1.0).abs() < 1e-15 && (m[0][0].re - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`controlled`].
///
/// # References
///
/// - Method: `docs/methods/gates.md#cphase`.
pub fn cphase<T: Float>(phi: T) -> Result<Mat4<T>, Error> {
    check_finite("phi", phi)?;
    let mut m = [[Complex::zero(); 4]; 4];
    put(&mut m, 0, 0, Complex::one());
    put(&mut m, 1, 1, Complex::one());
    put(&mut m, 2, 2, Complex::one());
    put(&mut m, 3, 3, Complex::cis(phi));
    Ok(m)
}

/// The gate `fSim(theta, phi)` with the rows `[1, 0, 0, 0]`, `[0, cos t, -i sin t, 0]`,
/// `[0, -i sin t, cos t, 0]`, `[0, 0, 0, e^(-i phi)]` (`t = theta`, no halving).
///
/// # Usage
/// Pass the exchange angle and conditional phase in radians.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` or `"phi"` for a NaN or infinite angle.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::gates::fsim;
/// let m = fsim(-core::f64::consts::FRAC_PI_2, 0.0).unwrap(); // iSWAP
/// assert!((m[1][2].im - 1.0).abs() < 1e-15 && m[1][1].re.abs() < 1e-15);
/// ```
///
/// # See also
/// [`cphase`].
///
/// # References
///
/// - Method: `docs/methods/gates.md#fsim`.
pub fn fsim<T: Float>(theta: T, phi: T) -> Result<Mat4<T>, Error> {
    check_finite("theta", theta)?;
    check_finite("phi", phi)?;
    let (c, s) = (theta.cos(), theta.sin());
    let off = Complex::new(T::ZERO, -s);
    let mut m = [[Complex::zero(); 4]; 4];
    put(&mut m, 0, 0, Complex::one());
    put(&mut m, 1, 1, Complex::real(c));
    put(&mut m, 2, 2, Complex::real(c));
    put(&mut m, 1, 2, off);
    put(&mut m, 2, 1, off);
    put(&mut m, 3, 3, Complex::cis(-phi));
    Ok(m)
}

/// The controlled gate `diag(I, u)` of a one-qubit operator: qubit 0 is the control.
///
/// # Usage
/// Pass a one-qubit unitary to construct its controlled two-qubit gate.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"u"` for a NaN or infinite entry or an operator that breaks the
/// unitarity rule (design point C4).
///
/// # Examples
///
/// ```
/// use ricemath_unitary::Complex;
/// use ricemath_unitary::gates::controlled;
/// let x = [[Complex::zero(), Complex::one()], [Complex::one(), Complex::zero()]];
/// let cnot = controlled(&x).unwrap();
/// assert_eq!(cnot[2][3], Complex::one());
/// assert_eq!(cnot[3][3], Complex::<f64>::zero());
/// ```
///
/// # See also
/// [`cphase`].
///
/// # References
///
/// - Method: `docs/methods/gates.md#controlled`.
pub fn controlled<T: Float>(u: &Mat2<T>) -> Result<Mat4<T>, Error> {
    check_unitary("u", u)?;
    let mut m = [[Complex::zero(); 4]; 4];
    put(&mut m, 0, 0, Complex::one());
    put(&mut m, 1, 1, Complex::one());
    for p in 0..2 {
        for q in 0..2 {
            put(&mut m, 2 + p, 2 + q, at(u, p, q));
        }
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::{canonical_gate, kron, rx, ry, rz, u3};
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;
    use crate::linalg::{defect, mul};

    #[test]
    fn rotations_are_unitary_and_compose() {
        let t = 0.7_f64;
        for g in [rx(t).unwrap(), ry(t).unwrap(), rz(t).unwrap()] {
            assert!(defect(&g) < 1e-15);
        }
        // U3(theta, phi, lambda) = e^(i (phi+lambda)/2) Rz(phi) Ry(theta) Rz(lambda).
        let (th, ph, la) = (0.4_f64, -1.1, 2.3);
        let prod = mul(&rz(ph).unwrap(), &mul(&ry(th).unwrap(), &rz(la).unwrap()));
        let u = u3(th, ph, la).unwrap();
        let w = Complex::cis(f64::midpoint(ph, la));
        for i in 0..2 {
            for j in 0..2 {
                assert!((u[i][j] - w * prod[i][j]).abs() < 1e-15);
            }
        }
    }

    #[test]
    fn canonical_and_kron() {
        let m = canonical_gate(0.3_f64, 0.2, -0.1).unwrap();
        assert!(defect(&m) < 1e-15);
        let i2 = [
            [Complex::one(), Complex::zero()],
            [Complex::zero(), Complex::one()],
        ];
        let k = kron(&i2, &rx(1.0_f32).unwrap()).unwrap();
        assert!(Float::abs(k[3][2].im + Float::sin(0.5_f32)) <= 0.0);
        assert!(matches!(
            rx(f64::NAN),
            Err(Error::InvalidInput { name: "theta", .. })
        ));
        assert!(matches!(
            canonical_gate(0.0, f32::INFINITY, 0.0),
            Err(Error::InvalidInput { name: "b", .. })
        ));
    }
}

#[cfg(test)]
mod pauli_pair_tests {
    use super::pauli_pair;

    // The public gates pass signs of +1 or -1 only. A sign of 2 shows that it is a factor.
    #[test]
    fn the_sign_multiplies_the_sine() {
        let want = -2.0 * libm::sin(0.5);
        for anti in [false, true] {
            let m = pauli_pair("t", 1.0_f64, anti, [2.0; 4]).unwrap();
            let j = if anti { 3 } else { 0 };
            assert_eq!(m[0][j].im.to_bits(), want.to_bits(), "anti = {anti}");
        }
    }
}
