//! Gate matrices: the one-qubit rotations, the `U3` gate, the two-qubit canonical gate and the
//! Kronecker product of two one-qubit operators.
//!
//! Status: implemented in the seed (spec `spec/gates.yaml`). The tests of every row build
//! their operators with these functions.
//!
//! Conventions: `Rx(t) = exp(-i t X / 2)`, `Ry(t) = exp(-i t Y / 2)`, `Rz(t) = exp(-i t Z / 2)`;
//! `U3(theta, phi, lambda) = e^(i (phi + lambda) / 2) Rz(phi) Ry(theta) Rz(lambda)`; the
//! canonical gate `Can(a, b, c) = exp(i (a XX + b YY + c ZZ))`. Angles are in radians.
//!
//! Method (`tools/oracle/mirror.py` follows it): `h = t * 1/2`, `c = cos h`, `s = sin h` by
//! the `Float` trait (libm); `cis(x) = (cos x, sin x)`; products and sums in the order of the
//! formulas of each function doc.

use crate::complex::Complex;
use crate::error::{Error, check_entries, check_finite};
use crate::float::Float;
use crate::linalg::{at, put};
use crate::types::{Mat2, Mat4};

/// `(cos(t/2), sin(t/2))`.
fn half<T: Float>(t: T) -> (T, T) {
    let h = t * T::HALF;
    (h.cos(), h.sin())
}

/// The rotation `Rx(theta) = exp(-i theta X / 2) = [[c, -i s], [-i s, c]]`, with
/// `c = cos(theta/2)`, `s = sin(theta/2)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` for a NaN or infinite angle.
///
/// # Example
///
/// ```
/// use ricemath_unitary::gates::rx;
/// let x = rx(core::f64::consts::PI).unwrap(); // -i X
/// assert!(x[0][0].re.abs() < 1e-16 && (x[0][1].im + 1.0).abs() < 1e-16);
/// ```
pub fn rx<T: Float>(theta: T) -> Result<Mat2<T>, Error> {
    check_finite("theta", theta)?;
    let (c, s) = half(theta);
    let d = Complex::real(c);
    let o = Complex::new(T::ZERO, -s);
    Ok([[d, o], [o, d]])
}

/// The rotation `Ry(theta) = exp(-i theta Y / 2) = [[c, -s], [s, c]]`, with
/// `c = cos(theta/2)`, `s = sin(theta/2)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` for a NaN or infinite angle.
///
/// # Example
///
/// ```
/// use ricemath_unitary::gates::ry;
/// let y = ry(0.0_f32).unwrap();
/// assert!((y[0][0].re - 1.0).abs() <= 0.0 && y[1][0].re.abs() <= 0.0);
/// ```
pub fn ry<T: Float>(theta: T) -> Result<Mat2<T>, Error> {
    check_finite("theta", theta)?;
    let (c, s) = half(theta);
    Ok([
        [Complex::real(c), Complex::real(-s)],
        [Complex::real(s), Complex::real(c)],
    ])
}

/// The rotation `Rz(theta) = exp(-i theta Z / 2) = diag(e^(-i theta/2), e^(i theta/2))`, as
/// `diag((c, -s), (c, s))` with `c = cos(theta/2)`, `s = sin(theta/2)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"` for a NaN or infinite angle.
///
/// # Example
///
/// ```
/// use ricemath_unitary::gates::rz;
/// let z = rz(core::f64::consts::PI).unwrap(); // -i Z
/// assert!((z[0][0].im + 1.0).abs() < 1e-16 && (z[1][1].im - 1.0).abs() < 1e-16);
/// ```
pub fn rz<T: Float>(theta: T) -> Result<Mat2<T>, Error> {
    check_finite("theta", theta)?;
    let (c, s) = half(theta);
    Ok([
        [Complex::new(c, -s), Complex::zero()],
        [Complex::zero(), Complex::new(c, s)],
    ])
}

/// The gate `U3(theta, phi, lambda) = [[c, -e^(i lambda) s], [e^(i phi) s, e^(i (phi + lambda)) c]]`
/// with `c = cos(theta/2)`, `s = sin(theta/2)`; it equals
/// `e^(i (phi + lambda) / 2) Rz(phi) Ry(theta) Rz(lambda)`.
///
/// Entry `(1, 1)` is `cis(phi + lambda) * c` with the sum `phi + lambda` rounded to `T`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"theta"`, `"phi"` or `"lambda"` for a NaN or infinite angle.
///
/// # Example
///
/// ```
/// use ricemath_unitary::gates::u3;
/// let pi = core::f64::consts::PI;
/// let h = u3(pi / 2.0, 0.0, pi).unwrap(); // the Hadamard gate
/// assert!((h[1][1].re + 0.5_f64.sqrt()).abs() < 1e-15);
/// ```
pub fn u3<T: Float>(theta: T, phi: T, lambda: T) -> Result<Mat2<T>, Error> {
    check_finite("theta", theta)?;
    check_finite("phi", phi)?;
    check_finite("lambda", lambda)?;
    let (c, s) = half(theta);
    Ok([
        [Complex::real(c), -Complex::cis(lambda).scale(s)],
        [
            Complex::cis(phi).scale(s),
            Complex::cis(phi + lambda).scale(c),
        ],
    ])
}

/// The canonical gate `Can(a, b, c) = exp(i (a XX + b YY + c ZZ))`.
///
/// With `p = cis(c)`, `d = a - b` and `s = a + b` (rounded to `T`): entries `(0, 0)` and
/// `(3, 3)` are `p cos d`; `(0, 3)` and `(3, 0)` are `(i p) sin d`; `(1, 1)` and `(2, 2)` are
/// `conj(p) cos s`; `(1, 2)` and `(2, 1)` are `(i conj(p)) sin s`; the other entries are 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"a"`, `"b"` or `"c"` for a NaN or infinite angle.
///
/// # Example
///
/// ```
/// use ricemath_unitary::gates::canonical_gate;
/// let q = core::f64::consts::FRAC_PI_4;
/// let swap_like = canonical_gate(q, q, q).unwrap(); // e^(i pi/4) SWAP
/// assert!((swap_like[1][2].abs() - 1.0).abs() < 1e-15);
/// ```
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
    Ok(m)
}

/// The Kronecker product `kron(a, b)[2p + r][2q + s] = a[p][q] b[r][s]` (the first factor acts
/// on the first, most significant qubit).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"a"` or `"b"` for a NaN or infinite entry.
///
/// # Example
///
/// ```
/// use ricemath_unitary::Complex;
/// use ricemath_unitary::gates::kron;
/// let x = [[Complex::zero(), Complex::one()], [Complex::one(), Complex::zero()]];
/// let id = [[Complex::one(), Complex::zero()], [Complex::zero(), Complex::one()]];
/// let xi = kron(&x, &id).unwrap();
/// assert_eq!(xi[2][0], Complex::one()); // |00> -> |10>
/// assert_eq!(xi[0][0], Complex::<f64>::zero());
/// ```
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

/// The two-qubit rotation `exp(-i theta P P / 2) = c I - i s P P`, `c = cos(theta/2)`,
/// `s = sin(theta/2)`; `signs` are the entries of the anti-diagonal of `P P` (the rows 0 to 3
/// read as columns 3, 2, 1, 0) for `X`/`Y`, and `diag` those of the diagonal for `Z`.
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
pub fn rxx<T: Float>(theta: T) -> Result<Mat4<T>, Error> {
    pauli_pair("theta", theta, true, [T::ONE; 4])
}

/// The gate `Ryy(theta) = exp(-i theta YY / 2) = cos(theta/2) I - i sin(theta/2) kron(Y, Y)`.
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
pub fn ryy<T: Float>(theta: T) -> Result<Mat4<T>, Error> {
    pauli_pair("theta", theta, true, [-T::ONE, T::ONE, T::ONE, -T::ONE])
}

/// The gate `Rzz(theta) = exp(-i theta ZZ / 2) = cos(theta/2) I - i sin(theta/2) kron(Z, Z)`,
/// the diagonal `(c - i s, c + i s, c + i s, c - i s)`.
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
pub fn rzz<T: Float>(theta: T) -> Result<Mat4<T>, Error> {
    pauli_pair("theta", theta, false, [T::ONE, -T::ONE, -T::ONE, T::ONE])
}

/// The controlled phase `CPhase(phi) = diag(1, 1, 1, e^(i phi))`.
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
