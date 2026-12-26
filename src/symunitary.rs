//! The eigen decomposition of a symmetric unitary `4 x 4` matrix: `m = O diag(e^(i phi)) O^T`
//! with a real orthogonal `O`.
//!
//! The specification is in spec/symunitary.yaml and the tests are in tests/symunitary.rs.
//! The modules weyl and kak call [`symmetric_unitary_eigen`] for `m = U_B^T U_B` (`U_B` the operator in the magic
//! basis).
//!
//! A symmetric unitary `m = A + i B` has real symmetric parts `A` and `B` that commute, so one
//! real orthogonal `O` makes both diagonal. The method is a joint Jacobi method on `A` and
//! `B` (design point C7 of `PLAN.md`; `tools/oracle/mirror.py` follows it step by step):
//!
//! 1. `A_ij = re m_ij`, `B_ij = im m_ij` from the lower triangle (`i >= j`) and mirrored;
//!    `O = I`; `n2 = sum_ij (A_ij^2 + B_ij^2)` (row-major order).
//! 2. A sweep visits the planes `(p, q)`, `p < q`, in row order: `(0,1), (0,2), (0,3), (1,2),
//!    (1,3), (2,3)`. A plane with `A_pq = 0` and `B_pq = 0` is skipped. Else, with
//!    `x1 = A_pp - A_qq`, `y1 = 2 A_pq`, `x2 = B_pp - B_qq`, `y2 = 2 B_pq`:
//!    `gxx = x1 x1 + x2 x2`, `gxy = x1 y1 + x2 y2`, `gyy = y1 y1 + y2 y2`,
//!    `t = atan2(-2 gxy, gxx - gyy) * 1/4`, `c = cos t`, `s = sin t`. The rotation `J` is the
//!    identity with `J_pp = c`, `J_pq = s`, `J_qp = -s`, `J_qq = c`. For `M` in `A`, `B`: the
//!    columns first, for each row `k`: `(u, v) = (M_kp, M_kq)`, `M_kp = c u - s v`,
//!    `M_kq = s u + c v`; then the rows, for each column `k`: `(u, v) = (M_pk, M_qk)`,
//!    `M_pk = c u - s v`, `M_qk = s u + c v`. `O` gets the column step only.
//! 3. Before each sweep: `off = sum_{i != j} (A_ij^2 + B_ij^2)`; stop when
//!    `off <= 64 eps^2 n2` (the off-diagonal norm at most `8 eps` times the norm). At most 32 sweeps, else [`Error::NoValue`].
//! 4. `phi_k = arg(A_kk + i B_kk)`; sort ascending by a stable insertion sort; the columns
//!    of `O` move with them. If `det O < 0`, column 0 of `O` changes sign.

use crate::complex::Complex;
use crate::error::{Error, check_symmetric, check_unitary, no_value};
use crate::float::Float;
use crate::linalg::{at, polish, put, rat, rdet4, rput};
use crate::types::{Mat4, RealMat4, SymmetricEigen};

/// The largest number of Jacobi sweeps.
const MAX_SWEEPS: usize = 32;

/// Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the
/// Weyl chamber point of a gate.
///
/// The phases and the orthogonal matrix of a symmetric unitary `4 x 4` matrix:
/// `m = O diag(e^(i phases)) O^T`, phases ascending in `[-pi, pi]`, `O` real orthogonal with
/// `det O = 1`.
///
/// The method reads the lower triangle of `m`, polishes the symmetric matrix of it to the
/// unitary polar factor (design point C6; the polish keeps it symmetric) and runs the joint
/// Jacobi method of the module doc. The phases are those of the polar factor of the
/// symmetric matrix of the lower triangle.
///
/// # Usage
///
/// Use it for a matrix that is both unitary and symmetric (`m = m^T`, not Hermitian), such as
/// `y^T y` of a magic-basis operator `y`. For a two-qubit gate's class use the Weyl
/// coordinates instead.
/// `m` is row-major `4 x 4`: finite, defect and asymmetry at most `2^-10`.
/// Phases are in radians. Columns of `O` for equal phases are not unique: do not compare them.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"m"` for a NaN or infinite entry, a matrix outside the unitarity
/// rule, or a matrix that is not symmetric (design point C4). [`Error::NoValue`] when the
/// polish or the Jacobi sweeps do not converge.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, symmetric_unitary_eigen};
/// let mut m = [[Complex::zero(); 4]; 4];
/// m[0][0] = Complex::new(0.0_f64, 1.0);
/// m[1][1] = Complex::one();
/// m[2][3] = Complex::one();
/// m[3][2] = Complex::one();
/// let e = symmetric_unitary_eigen(&m).unwrap();
/// // Eigenvalues 1, 1, i, -1: phases 0, 0, pi/2, pi.
/// assert!(e.phases[0].abs() < 1e-15 && e.phases[1].abs() < 1e-15);
/// assert!((e.phases[2] - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
/// assert!((e.phases[3] - core::f64::consts::PI).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Feed it the matrix y^T y, where y comes from [`magic_basis`](crate::magic_basis). Pass the
/// phases to [`weyl_chamber`](crate::weyl_chamber).
/// [`weyl_coordinates`](crate::weyl_coordinates) does all these steps for a gate. The method is
/// described in [Jacobi eigenvalue
/// algorithm](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm).
///
/// # See also
///
/// - [`magic_basis`](crate::magic_basis): gives the `y` from which `y^T y` is built.
/// - [`weyl_chamber`](crate::weyl_chamber): reduces the four phases to chamber coordinates.
/// - [`weyl_coordinates`](crate::weyl_coordinates): does all these steps from the gate.
///
/// # References
///
/// - Method: `docs/methods/symunitary.md#symmetric_unitary_eigen`.
/// - Cardoso, J.-F.; Souloumiac, A. (1996), Jacobi angles for simultaneous diagonalization; see-also; not read.
pub fn symmetric_unitary_eigen<T: Float>(m: &Mat4<T>) -> Result<SymmetricEigen<T>, Error> {
    check_unitary("m", m)?;
    check_symmetric("m", m)?;
    let mut s = *m;
    for i in 0..4 {
        for j in 0..i {
            put(&mut s, j, i, at(m, i, j));
        }
    }
    let p = polish(&s)?;
    joint(&p)
}

/// One Jacobi rotation of the plane `(p, q)` applied to `m` (columns, then rows when `rows`).
fn rotate<T: Float>(m: &mut RealMat4<T>, p: usize, q: usize, c: T, s: T, rows: bool) {
    for k in 0..4 {
        let (u, v) = (rat(m, k, p), rat(m, k, q));
        rput(m, k, p, c * u - s * v);
        rput(m, k, q, s * u + c * v);
    }
    if rows {
        for k in 0..4 {
            let (u, v) = (rat(m, p, k), rat(m, q, k));
            rput(m, p, k, c * u - s * v);
            rput(m, q, k, s * u + c * v);
        }
    }
}

/// `sum (A_ij^2 + B_ij^2)` over all entries (`diagonal = true`) or over `i != j`.
fn sum_sq<T: Float>(a: &RealMat4<T>, b: &RealMat4<T>, diagonal: bool) -> T {
    let mut s = T::ZERO;
    for i in 0..4 {
        for j in 0..4 {
            if diagonal || i != j {
                let (x, y) = (rat(a, i, j), rat(b, i, j));
                s = s + (x * x + y * y);
            }
        }
    }
    s
}

/// One sweep of step 2 of the module doc.
fn sweep<T: Float>(a: &mut RealMat4<T>, b: &mut RealMat4<T>, o: &mut RealMat4<T>) {
    for p in 0..3 {
        for q in (p + 1)..4 {
            let (apq, bpq) = (rat(a, p, q), rat(b, p, q));
            if apq == T::ZERO && bpq == T::ZERO {
                continue;
            }
            let (x1, y1) = (rat(a, p, p) - rat(a, q, q), T::TWO * apq);
            let (x2, y2) = (rat(b, p, p) - rat(b, q, q), T::TWO * bpq);
            let gxx = x1 * x1 + x2 * x2;
            let gxy = x1 * y1 + x2 * y2;
            let gyy = y1 * y1 + y2 * y2;
            let t = (-(T::TWO * gxy)).atan2(gxx - gyy) * T::from_f64(0.25);
            let (c, s) = (t.cos(), t.sin());
            rotate(a, p, q, c, s, true);
            rotate(b, p, q, c, s, true);
            rotate(o, p, q, c, s, false);
        }
    }
}

/// The joint Jacobi method of the module doc on a symmetric unitary matrix (lower triangle).
fn joint<T: Float>(m: &Mat4<T>) -> Result<SymmetricEigen<T>, Error> {
    let mut a = [[T::ZERO; 4]; 4];
    let mut b = [[T::ZERO; 4]; 4];
    let mut o = [[T::ZERO; 4]; 4];
    for i in 0..4 {
        rput(&mut o, i, i, T::ONE);
        for j in 0..=i {
            let z = at(m, i, j);
            rput(&mut a, i, j, z.re);
            rput(&mut a, j, i, z.re);
            rput(&mut b, i, j, z.im);
            rput(&mut b, j, i, z.im);
        }
    }
    let n2 = sum_sq(&a, &b, true);
    let tol = T::from_u32(64) * (T::EPSILON * T::EPSILON) * n2;
    let mut sweeps = 0;
    while sum_sq(&a, &b, false) > tol {
        if sweeps == MAX_SWEEPS {
            return Err(no_value("the Jacobi sweeps did not converge"));
        }
        sweep(&mut a, &mut b, &mut o);
        sweeps += 1;
    }
    let mut phases = [T::ZERO; 4];
    for (k, ph) in phases.iter_mut().enumerate() {
        *ph = Complex::new(rat(&a, k, k), rat(&b, k, k)).arg();
    }
    // Sort the column numbers first (stable insertion sort, ascending by phase), then copy each
    // column once. Swapping entries row by row was miscompiled on s390x at optimization level 2 and 3.
    let mut order = [0_usize, 1, 2, 3];
    for i in 1..4 {
        let mut j = i;
        while j > 0
            && phases.get(order.get(j - 1).copied().unwrap_or(0))
                > phases.get(order.get(j).copied().unwrap_or(0))
        {
            order.swap(j - 1, j);
            j -= 1;
        }
    }
    let (old_phases, old) = (phases, o);
    for (k, &from) in order.iter().enumerate() {
        if let Some(ph) = phases.get_mut(k) {
            *ph = old_phases.get(from).copied().unwrap_or(T::ZERO);
        }
        for i in 0..4 {
            rput(&mut o, i, k, rat(&old, i, from));
        }
    }
    if rdet4(&o) < T::ZERO {
        for row in &mut o {
            if let Some(x) = row.first_mut() {
                *x = -*x;
            }
        }
    }
    Ok(SymmetricEigen { phases, o })
}

#[cfg(test)]
mod tests {
    use super::symmetric_unitary_eigen;
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;
    use crate::linalg::{at, identity, put, rat, rdet4, rput};
    use crate::types::Mat4;

    #[test]
    fn noncommuting_parts_hit_sweep_limit() {
        extern crate std as test_std;
        let (sender, receiver) = test_std::sync::mpsc::channel();
        let worker = test_std::thread::spawn(move || {
            // A diagonal real part and an imaginary off-diagonal do not commute;
            // no real orthogonal basis can jointly diagonalize these parts.
            let mut m = [[Complex::zero(); 4]; 4];
            put(&mut m, 0, 0, Complex::one());
            put(&mut m, 0, 1, Complex::new(0.0, 1.0));
            put(&mut m, 1, 0, Complex::new(0.0, 1.0));
            sender.send(super::joint(&m)).unwrap();
        });
        let result = receiver
            .recv_timeout(core::time::Duration::from_secs(1))
            .unwrap();
        assert!(matches!(result, Err(Error::NoValue { .. })));
        worker.join().unwrap();
    }

    #[test]
    fn equal_phases_keep_column_order() {
        let e = super::joint(&identity::<f64, 4>()).unwrap();
        for (i, row) in e.o.iter().enumerate() {
            for (j, &x) in row.iter().enumerate() {
                assert_eq!(x.to_bits(), if i == j { 1.0_f64 } else { 0.0 }.to_bits());
            }
        }
    }

    // Input for the order test: m = O diag(e^(i phase)) O^T with a fixed real orthogonal O.
    fn build_input<T: Float>(phases: [f64; 4]) -> Mat4<T> {
        let mut o = identity::<T, 4>().map(|row| row.map(|z| z.re));
        for (p, q, theta) in [(0, 1, 0.4), (1, 2, 0.9), (2, 3, -0.6), (0, 3, 0.25)] {
            let (c, s) = (T::from_f64(libm::cos(theta)), T::from_f64(libm::sin(theta)));
            for i in 0..4 {
                let (a, b) = (rat(&o, i, p), rat(&o, i, q));
                rput(&mut o, i, p, c * a - s * b);
                rput(&mut o, i, q, s * a + c * b);
            }
        }
        let mut m = [[Complex::zero(); 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                let mut acc = Complex::zero();
                for (k, &phi) in phases.iter().enumerate() {
                    let w = Complex::cis(T::from_f64(phi));
                    let f = rat(&o, i, k) * rat(&o, j, k);
                    acc = Complex::new(acc.re + f * w.re, acc.im + f * w.im);
                }
                put(&mut m, i, j, acc);
            }
        }
        m
    }

    fn check_all_orders<T: Float>() {
        let base = [0.3_f64, -1.1, 2.0, -2.5];
        // Equal phases first, then the 24 orders of the four distinct phases.
        let mut inputs = [[0.7_f64; 4]; 25];
        let mut count = 1;
        let pick = |i: usize| base.get(i).copied().unwrap_or(0.0);
        for a in 0..4 {
            for b in 0..4 {
                for c in 0..4 {
                    for d in 0..4 {
                        let idx = [a, b, c, d];
                        let distinct = (0..4).all(|x| idx.iter().filter(|&&y| y == x).count() == 1);
                        if distinct {
                            if let Some(slot) = inputs.get_mut(count) {
                                *slot = [pick(a), pick(b), pick(c), pick(d)];
                            }
                            count += 1;
                        }
                    }
                }
            }
        }
        assert!(count >= 20);
        let tol = T::from_u32(16384) * T::EPSILON;
        for phases in inputs {
            let m = build_input::<T>(phases);
            let e = super::joint(&m).unwrap();
            let o = e.o;
            for i in 0..4 {
                for j in 0..4 {
                    let dot = (0..4).fold(T::ZERO, |s, k| s + rat(&o, k, i) * rat(&o, k, j));
                    let want = if i == j { T::ONE } else { T::ZERO };
                    assert!((dot - want).abs() <= tol, "orthogonality {i} {j}");
                }
            }
            assert!((rdet4(&o) - T::ONE).abs() <= tol, "determinant");
            for i in 0..4 {
                for j in 0..4 {
                    let mut acc: Complex<T> = Complex::zero();
                    for (k, &ph) in e.phases.iter().enumerate() {
                        let f = rat(&o, i, k) * rat(&o, j, k);
                        let w = Complex::cis(ph);
                        acc = Complex::new(acc.re + f * w.re, acc.im + f * w.im);
                    }
                    let z = at(&m, i, j);
                    assert!((acc.re - z.re).abs() <= tol, "rebuilt real {i} {j}");
                    assert!((acc.im - z.im).abs() <= tol, "rebuilt imag {i} {j}");
                }
            }
        }
    }

    #[test]
    fn all_phase_orders_rebuild_the_input_f32() {
        check_all_orders::<f32>();
    }

    #[test]
    fn all_phase_orders_rebuild_the_input_f64() {
        check_all_orders::<f64>();
    }

    #[test]
    fn exact_jacobi_tolerance_does_not_rotate() {
        // Four off-diagonal entries of 4 eps give off = 64 eps^2;
        // adding these squares to the unit diagonal rounds n2 to one.
        let mut m = [[Complex::zero(); 4]; 4];
        put(&mut m, 0, 0, Complex::one());
        for (i, j) in [(0, 1), (1, 0), (2, 3), (3, 2)] {
            put(&mut m, i, j, Complex::real(4.0 * f64::EPSILON));
        }
        let e = super::joint(&m).unwrap();
        assert!(Float::abs(e.o[0][0] - 1.0) <= 0.0);
    }

    #[test]
    fn diagonal_and_degenerate_inputs() {
        let id: Mat4<f64> = identity();
        let e = symmetric_unitary_eigen(&id).unwrap();
        assert!(e.phases.iter().all(|p| Float::abs(*p) <= 0.0));
        let mut m: Mat4<f32> = identity();
        put(&mut m, 1, 1, Complex::new(0.0, 1.0));
        put(&mut m, 2, 2, Complex::new(0.0, -1.0));
        let e = symmetric_unitary_eigen(&m).unwrap();
        assert!(Float::abs(e.phases[0] + core::f32::consts::FRAC_PI_2) <= 0.0);
        assert!(Float::abs(e.phases[3] - core::f32::consts::FRAC_PI_2) <= 0.0);
    }

    #[test]
    fn input_checks() {
        let mut m: Mat4<f64> = identity();
        put(&mut m, 0, 1, Complex::new(0.5, 0.0));
        assert!(matches!(
            symmetric_unitary_eigen(&m),
            Err(Error::InvalidInput { name: "m", .. })
        ));
    }
}
