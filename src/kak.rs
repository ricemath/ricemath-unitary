//! The KAK (Cartan) decomposition of a two-qubit operator.
//!
//! The specification is in spec/kak.yaml and the tests are in tests/kak.rs.
//! It calls `crate::local::kron_factor`.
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

/// Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You
/// need it to build a two-qubit gate from the simple parts that a machine can do.
///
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
/// # How it fits
///
/// [`kron`] and [`canonical_gate`](crate::canonical_gate) put the parts back
/// together. [`weyl_coordinates`](crate::weyl_coordinates) gives only the coordinates.
/// [`kron_factor`](crate::kron_factor) does the last step for each side. The method is
/// described in [KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition).
///
/// # See also
///
/// - [`weyl_coordinates`](crate::weyl_coordinates) — extract only chamber coordinates.
/// - [`kron_factor`](crate::kron_factor) — factor a product operator.
/// - [`canonical_gate`](crate::canonical_gate) — build the nonlocal factor.
/// - [`kron`] — combine the local factors.
///
/// # References
///
/// - Method: `docs/methods/kak.md#kak_decompose`.
/// - Tucci, R. R. (2005), An introduction to Cartan's KAK decomposition for QC programmers; algorithm; not read.
/// - Vatan, F.; Williams, C. (2004), Optimal quantum circuits for general two-qubit gates; see-also; not read.
/// - Zhang, J.; Vala, J.; Sastry, S.; Whaley, K. B. (2003), Geometric theory of nonlocal two-qubit operations; see-also; not read.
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

/// Rotation angles for a three-CNOT realization of `Can(c)`.
///
/// # Usage
/// Pass finite canonical coordinates in radians (no chamber restriction).
/// Returns `[pi/2 - 2 c2, 2 c0 - pi/2, pi/2 - 2 c1]`.
/// The circuit equals `exp(-i pi/4) Can(c)`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"c"` for nonfinite coordinates.
///
/// # Examples
/// ```
/// use ricemath_unitary::kak::three_cnot_angles;
/// let t = three_cnot_angles([0.0_f64; 3]).unwrap();
/// assert!((t[1] + core::f64::consts::FRAC_PI_2).abs() <= f64::EPSILON);
/// ```
///
/// # See also
/// [`three_cnot_circuit`] evaluates the circuit; [`synthesize`] adds local factors.
///
/// # References
///
/// - Method: `docs/methods/kak.md#three_cnot_angles`.
/// - Vatan, F.; Williams, C. (2004), Optimal quantum circuits for general two-qubit gates; formula; not read.
pub fn three_cnot_angles<T: Float>(c: [T; 3]) -> Result<[T; 3], Error> {
    for v in c {
        crate::error::check_finite("c", v)?;
    }
    let [a, b, d] = c;
    Ok([
        T::FRAC_PI_2 - T::TWO * d,
        T::TWO * a - T::FRAC_PI_2,
        T::FRAC_PI_2 - T::TWO * b,
    ])
}

/// Evaluate the three-CNOT circuit as a row-major matrix.
///
/// # Usage
/// Angles are radians. Products act on column vectors, rightmost gate first:
/// `(I x Rz(pi/2)) CNOT21 (Rz(t1) x Ry(t2)) CNOT12
/// (I x Ry(t3)) CNOT21 (Rz(-pi/2) x I)`.
/// `CNOT12` controls the most significant qubit; `CNOT21` swaps its qubits.
/// For [`three_cnot_angles`], the result is `exp(-i pi/4) Can(c)`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"angles"` for nonfinite angles.
///
/// # Examples
/// ```
/// use ricemath_unitary::kak::{three_cnot_angles, three_cnot_circuit};
/// let u = three_cnot_circuit(three_cnot_angles([0.0_f32; 3]).unwrap()).unwrap();
/// assert!((u[0][0].norm_sqr() - 1.0).abs() < 8.0 * f32::EPSILON);
/// ```
///
/// # See also
/// [`three_cnot_angles`] maps coordinates to rotations; [`synthesize`] handles any unitary.
///
/// # References
///
/// - Method: `docs/methods/kak.md#three_cnot_circuit`.
/// - Vatan, F.; Williams, C. (2004), Optimal quantum circuits for general two-qubit gates; formula; not read.
pub fn three_cnot_circuit<T: Float>(angles: [T; 3]) -> Result<Mat4<T>, Error> {
    for v in angles {
        crate::error::check_finite("angles", v)?;
    }
    let [t1, t2, t3] = angles;
    let one = identity2();
    let c12 = crate::gates::controlled(&pauli(0))?;
    let mut c21 = c12;
    let swap = [0, 2, 1, 3];
    for (i, &p) in swap.iter().enumerate() {
        for (j, &q) in swap.iter().enumerate() {
            put(&mut c21, i, j, at(&c12, p, q));
        }
    }
    let mut u = kron(&one, &rz(T::FRAC_PI_2)?)?;
    for gate in [
        c21,
        kron(&rz(t1)?, &ry(t2)?)?,
        c12,
        kron(&one, &ry(t3)?)?,
        c21,
        kron(&rz(-T::FRAC_PI_2)?, &one)?,
    ] {
        u = mul(&u, &gate);
    }
    Ok(u)
}

/// Synthesize a two-qubit operator from its KAK factors and three CNOTs.
///
/// # Usage
/// Returns `exp(i phase) kron(a0,a1) circuit kron(b0,b1)` from [`kak_decompose`].
/// It equals the unitary polar factor of `u` up to the fixed phase `exp(-i pi/4)`.
/// Input acceptance and polishing follow [`kak_decompose`].
///
/// # Errors
/// Propagates [`kak_decompose`] errors, including [`Error::InvalidInput`] named `"u"`.
///
/// # Examples
/// ```
/// use ricemath_unitary::{canonical_gate, kak::synthesize};
/// let u = canonical_gate(0.4_f64, 0.2, -0.1).unwrap();
/// let v = synthesize(&u).unwrap();
/// assert!((v[0][0].abs() - u[0][0].abs()).abs() < 1e-13);
/// ```
///
/// # See also
/// [`three_cnot_circuit`] evaluates just the canonical circuit.
///
/// # References
///
/// - Method: `docs/methods/kak.md#synthesize`.
/// - Vatan, F.; Williams, C. (2004), Optimal quantum circuits for general two-qubit gates; formula; not read.
pub fn synthesize<T: Float>(u: &Mat4<T>) -> Result<Mat4<T>, Error> {
    let k = kak_decompose(u)?;
    let circuit = three_cnot_circuit(three_cnot_angles(k.c)?)?;
    let result = mul(&mul(&kron(&k.a0, &k.a1)?, &circuit), &kron(&k.b0, &k.b1)?);
    Ok(result.map(|row| row.map(|z| Complex::cis(k.phase) * z)))
}

#[cfg(test)]
mod mutation_tests {
    use super::{apply, factor};
    use crate::gates::canonical_gate;
    use crate::linalg::{identity, mul};
    use crate::{ChamberMove, Float, Mat4};

    fn close(a: &Mat4<f64>, b: &Mat4<f64>) {
        for (x, y) in a.iter().flatten().zip(b.iter().flatten()) {
            assert!((*x - *y).abs() < 2e-14);
        }
    }

    #[test]
    fn shift_powers_preserve_global_sign() {
        let id: Mat4<f64> = identity();
        for k in [0, 2, 4, -2] {
            let mut left = id;
            let mut right = id;
            apply(ChamberMove::Shift { axis: 0, k }, &mut left, &mut right).unwrap();
            let expected = if k % 4 == 0 {
                id
            } else {
                id.map(|row| row.map(|z| -z))
            };
            close(&right, &expected);
            close(&left, &id);
        }
    }

    #[test]
    fn swap_and_flip_rebuild_canonical_gate() {
        let old = canonical_gate(0.5_f64, 0.25, 0.125).unwrap();
        for (step, c) in [
            (ChamberMove::Swap { i: 0, j: 2 }, [0.125, 0.25, 0.5]),
            (ChamberMove::Flip { i: 0, j: 1 }, [-0.5, -0.25, 0.125]),
        ] {
            let mut left = identity();
            let mut right = identity();
            apply(step, &mut left, &mut right).unwrap();
            let gate = canonical_gate(c[0], c[1], c[2]).unwrap();
            close(&mul(&mul(&left, &gate), &right), &old);
        }
    }

    #[test]
    fn factor_phase_at_positive_endpoint() {
        let pi = core::f64::consts::PI;
        let e = factor(&identity::<f64, 4>(), pi).unwrap();
        assert_eq!(e.phase.to_bits(), pi.to_bits());
        let e = factor(&identity::<f64, 4>(), 1.5 * pi).unwrap();
        assert!(Float::abs(e.phase + pi * 0.5) < 1e-14);
    }
}
