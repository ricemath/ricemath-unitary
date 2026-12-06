//! Crate-internal matrix helpers: entry access without indexing, products, the adjoint, the
//! unitarity defect, the determinant of a `4 x 4` matrix, the unitary polish and the magic
//! basis.
//!
//! Design points C5 and C6 (`PLAN.md`). Lint standard v1 denies indexing in `src/`
//! (`clippy::indexing_slicing`), so entries are read with [`at`] and written with [`put`].
//! Every sum runs over the index in ascending order, from 0, in the order written here;
//! `tools/oracle/mirror.py` follows the same operations. A function row may call these
//! helpers.

use crate::complex::Complex;
use crate::error::{Error, no_value};
use crate::float::Float;
use crate::types::{Mat4, RealMat4};

/// Entry `(i, j)` of a square matrix (0 when out of range, which the callers exclude).
pub(crate) fn at<T: Float, const N: usize>(
    m: &[[Complex<T>; N]; N],
    i: usize,
    j: usize,
) -> Complex<T> {
    m.get(i).and_then(|r| r.get(j)).copied().unwrap_or_default()
}

/// Sets entry `(i, j)` of a square matrix (no effect when out of range).
pub(crate) fn put<T: Float, const N: usize>(
    m: &mut [[Complex<T>; N]; N],
    i: usize,
    j: usize,
    v: Complex<T>,
) {
    if let Some(x) = m.get_mut(i).and_then(|r| r.get_mut(j)) {
        *x = v;
    }
}

/// Entry `(i, j)` of a real `4 x 4` matrix (0 when out of range).
pub(crate) fn rat<T: Float>(m: &RealMat4<T>, i: usize, j: usize) -> T {
    m.get(i).and_then(|r| r.get(j)).copied().unwrap_or(T::ZERO)
}

/// Sets entry `(i, j)` of a real `4 x 4` matrix (no effect when out of range).
pub(crate) fn rput<T: Float>(m: &mut RealMat4<T>, i: usize, j: usize, v: T) {
    if let Some(x) = m.get_mut(i).and_then(|r| r.get_mut(j)) {
        *x = v;
    }
}

/// Entry `i` of a slice (0 when out of range).
pub(crate) fn sat<T: Float>(u: &[Complex<T>], i: usize) -> Complex<T> {
    u.get(i).copied().unwrap_or_default()
}

/// The identity matrix (for the unit tests).
#[cfg(test)]
pub(crate) fn identity<T: Float, const N: usize>() -> [[Complex<T>; N]; N] {
    let mut m = [[Complex::zero(); N]; N];
    for k in 0..N {
        put(&mut m, k, k, Complex::one());
    }
    m
}

/// The product `a b`: `(ab)_ij = sum_k a_ik b_kj`, `k` ascending.
pub(crate) fn mul<T: Float, const N: usize>(
    a: &[[Complex<T>; N]; N],
    b: &[[Complex<T>; N]; N],
) -> [[Complex<T>; N]; N] {
    let mut out = [[Complex::zero(); N]; N];
    for i in 0..N {
        for j in 0..N {
            let mut s = Complex::zero();
            for k in 0..N {
                s = s + at(a, i, k) * at(b, k, j);
            }
            put(&mut out, i, j, s);
        }
    }
    out
}

/// The adjoint (conjugate transpose).
pub(crate) fn adjoint<T: Float, const N: usize>(a: &[[Complex<T>; N]; N]) -> [[Complex<T>; N]; N] {
    let mut out = [[Complex::zero(); N]; N];
    for i in 0..N {
        for j in 0..N {
            put(&mut out, i, j, at(a, j, i).conj());
        }
    }
    out
}

/// `G = U^dagger U - I` with `G_ij = (sum_k conj(u_ki) u_kj) - delta_ij`, `k` ascending.
pub(crate) fn gram_minus_identity<T: Float, const N: usize>(
    u: &[[Complex<T>; N]; N],
) -> [[Complex<T>; N]; N] {
    let mut g = [[Complex::zero(); N]; N];
    for i in 0..N {
        for j in 0..N {
            let mut s = Complex::zero();
            for k in 0..N {
                s = s + at(u, k, i).conj() * at(u, k, j);
            }
            if i == j {
                s = s - Complex::one();
            }
            put(&mut g, i, j, s);
        }
    }
    g
}

/// The largest real or imaginary part, in magnitude, of the entries of a matrix (infinity
/// when an entry is NaN or infinite).
pub(crate) fn max_part<T: Float, const N: usize>(m: &[[Complex<T>; N]; N]) -> T {
    m.iter().flatten().fold(T::ZERO, |e, z| part(e, *z))
}

/// `max(e, |re z|, |im z|)`, or infinity when `z` is not finite.
fn part<T: Float>(e: T, z: Complex<T>) -> T {
    if z.is_finite() {
        e.max(z.re.abs()).max(z.im.abs())
    } else {
        T::INFINITY
    }
}

/// The unitarity defect: [`max_part`] of `U^dagger U - I` (design point C4).
pub(crate) fn defect<T: Float, const N: usize>(u: &[[Complex<T>; N]; N]) -> T {
    max_part(&gram_minus_identity(u))
}

/// The unitarity defect of a row-major `d x d` slice, with the sums of
/// [`gram_minus_identity`].
pub(crate) fn defect_slice<T: Float>(d: usize, u: &[Complex<T>]) -> T {
    let mut e = T::ZERO;
    for i in 0..d {
        for j in 0..d {
            let mut s = Complex::zero();
            for k in 0..d {
                s = s + sat(u, k * d + i).conj() * sat(u, k * d + j);
            }
            if i == j {
                s = s - Complex::one();
            }
            e = part(e, s);
        }
    }
    e
}

/// The `2 x 2` minor of rows `(0, 1)` or `(2, 3)` and columns `(j, k)`: `m_rj m_sk - m_rk m_sj`.
fn minor<T: Float>(m: &Mat4<T>, r: usize, j: usize, k: usize) -> Complex<T> {
    at(m, r, j) * at(m, r + 1, k) - at(m, r, k) * at(m, r + 1, j)
}

/// The determinant of a `4 x 4` matrix by the Laplace expansion over the rows `(0, 1)`:
/// `D(0,1) D'(2,3) - D(0,2) D'(1,3) + D(0,3) D'(1,2) + D(1,2) D'(0,3) - D(1,3) D'(0,2) +
/// D(2,3) D'(0,1)`, where `D(j,k)` is the minor of the rows `(0, 1)` and `D'(j,k)` the minor of
/// the rows `(2, 3)`, summed in this order.
pub(crate) fn det4<T: Float>(m: &Mat4<T>) -> Complex<T> {
    let top = |j, k| minor(m, 0, j, k);
    let low = |j, k| minor(m, 2, j, k);
    top(0, 1) * low(2, 3) - top(0, 2) * low(1, 3) + top(0, 3) * low(1, 2) + top(1, 2) * low(0, 3)
        - top(1, 3) * low(0, 2)
        + top(2, 3) * low(0, 1)
}

/// The determinant of a real `4 x 4` matrix, with the expansion of [`det4`].
pub(crate) fn rdet4<T: Float>(m: &RealMat4<T>) -> T {
    let mut c = [[Complex::zero(); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            put(&mut c, i, j, Complex::real(rat(m, i, j)));
        }
    }
    det4(&c).re
}

/// The largest number of polish steps.
const MAX_POLISH: usize = 8;

/// The unitary polish (design point C6): the Newton-Schulz iteration toward the unitary
/// polar factor of `x`.
///
/// `e = defect(x)`; while `e` is NaN or `e > 16 eps`: `G = gram_minus_identity(x)`, `x = x - (x G) / 2`
/// (the product by [`mul`], then each entry `x_ij - (xG)_ij * 1/2`), `e = defect(x)`. At most
/// 8 steps, else [`Error::NoValue`]. For an input inside the unitarity rule (defect at most
/// `2^-10`) 3 or 4 steps reach the stop.
pub(crate) fn polish<T: Float, const N: usize>(
    x: &[[Complex<T>; N]; N],
) -> Result<[[Complex<T>; N]; N], Error> {
    let stop = T::from_u32(16) * T::EPSILON;
    let mut x = *x;
    let mut e = defect(&x);
    let mut steps = 0;
    while e.is_nan() || e > stop {
        if steps == MAX_POLISH {
            return Err(no_value("the unitary polish did not converge"));
        }
        let g = gram_minus_identity(&x);
        let xg = mul(&x, &g);
        for i in 0..N {
            for j in 0..N {
                let v = at(&x, i, j) - at(&xg, i, j).scale(T::HALF);
                put(&mut x, i, j, v);
            }
        }
        e = defect(&x);
        steps += 1;
    }
    Ok(x)
}

/// The magic basis matrix times `sqrt(2)`: the columns are `|00> + |11>`,
/// `i (|01> + |10>)`, `|01> - |10>` and `i (|00> - |11>)`. Its entries are 0, 1, -1, `i` and
/// `-i`, so products with it are exact up to the additions.
pub(crate) fn magic_p<T: Float>() -> Mat4<T> {
    let o = Complex::zero();
    let one = Complex::one();
    let i = Complex::new(T::ZERO, T::ONE);
    [
        [one, o, o, i],
        [o, i, one, o],
        [o, i, -one, o],
        [one, o, o, -i],
    ]
}

/// `Q^dagger u Q` with `Q = P / sqrt(2)` ([`magic_p`]): `(P^dagger (u P))` by [`mul`] and
/// [`adjoint`], then each entry times `1/2` (exact).
pub(crate) fn to_magic<T: Float>(u: &Mat4<T>) -> Mat4<T> {
    let p = magic_p();
    let mut y = mul(&adjoint(&p), &mul(u, &p));
    for row in &mut y {
        for z in row.iter_mut() {
            *z = z.scale(T::HALF);
        }
    }
    y
}

/// `Q y Q^dagger` with `Q = P / sqrt(2)`: `(P (y P^dagger))` by [`mul`] and [`adjoint`], then
/// each entry times `1/2` (exact).
pub(crate) fn from_magic<T: Float>(y: &Mat4<T>) -> Mat4<T> {
    let p = magic_p();
    let mut u = mul(&p, &mul(y, &adjoint(&p)));
    for row in &mut u {
        for z in row.iter_mut() {
            *z = z.scale(T::HALF);
        }
    }
    u
}

#[cfg(test)]
mod tests {
    use super::{
        adjoint, at, defect, defect_slice, det4, from_magic, identity, magic_p, mul, polish, put,
        rat, rdet4, rput, sat, to_magic,
    };
    use crate::complex::Complex;
    use crate::float::Float;
    use crate::types::Mat4;

    #[test]
    fn polish_stops_when_defect_equals_the_tolerance() {
        // diag(1 + 8 eps, 1): the defect is exactly 16 eps, so no step is taken.
        let mut x = identity::<f64, 2>();
        put(&mut x, 0, 0, Complex::real(1.0 + 8.0 * f64::EPSILON));
        assert_eq!(defect(&x).to_bits(), (16.0 * f64::EPSILON).to_bits());
        let y = polish(&x).unwrap();
        assert_eq!(y, x);
    }

    fn c(re: f64, im: f64) -> Complex<f64> {
        Complex::new(re, im)
    }

    #[test]
    fn access_and_products() {
        let mut m = identity::<f64, 2>();
        put(&mut m, 0, 1, c(0.0, 2.0));
        put(&mut m, 5, 5, c(9.0, 9.0));
        assert_eq!(at(&m, 0, 1), c(0.0, 2.0));
        assert_eq!(at(&m, 7, 0), Complex::zero());
        let a = adjoint(&m);
        assert_eq!(at(&a, 1, 0), c(0.0, -2.0));
        let p = mul(&m, &a);
        assert_eq!(at(&p, 0, 0), c(5.0, 0.0));
        let mut r = [[0.0_f32; 4]; 4];
        rput(&mut r, 1, 2, 3.0);
        rput(&mut r, 9, 2, 3.0);
        assert!(Float::abs(rat(&r, 1, 2) - 3.0) <= 0.0 && rat(&r, 9, 9) <= 0.0);
        assert_eq!(sat(&[c(1.0, 1.0)], 3), Complex::zero());
    }

    #[test]
    fn determinants() {
        // A permutation matrix with one odd swap, times diag(1, 2, 3, i).
        let mut m: Mat4<f64> = [[Complex::zero(); 4]; 4];
        put(&mut m, 0, 1, c(1.0, 0.0));
        put(&mut m, 1, 0, c(2.0, 0.0));
        put(&mut m, 2, 2, c(3.0, 0.0));
        put(&mut m, 3, 3, c(0.0, 1.0));
        assert_eq!(det4(&m), c(0.0, -6.0));
        let r = [
            [2.0_f64, 0.0, 0.0, 0.0],
            [0.0, 3.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        assert!(Float::abs(rdet4(&r) + 6.0) <= 0.0);
    }

    #[test]
    fn polish_reaches_a_unitary_matrix() {
        let mut x: Mat4<f64> = identity();
        put(&mut x, 0, 1, c(3e-4, 1e-4));
        put(&mut x, 2, 2, c(1.0, -5e-4));
        assert!(defect(&x) > 1e-4);
        let y = polish(&x).unwrap();
        assert!(defect(&y) <= 16.0 * f64::EPSILON);
        let mut flat = [Complex::<f64>::zero(); 16];
        for (k, z) in y.iter().flatten().enumerate() {
            flat[k] = *z;
        }
        assert!(defect_slice(4, &flat) <= 16.0 * f64::EPSILON);
        let mut far: Mat4<f64> = identity();
        put(&mut far, 0, 0, c(40.0, 0.0));
        assert!(polish(&far).is_err());
    }

    #[test]
    fn magic_basis_is_unitary() {
        let p = magic_p::<f64>();
        let q = mul(&adjoint(&p), &p);
        for i in 0..4 {
            for j in 0..4 {
                let want = if i == j { 2.0 } else { 0.0 };
                assert_eq!(at(&q, i, j), c(want, 0.0));
            }
        }
        let id: Mat4<f64> = identity();
        assert_eq!(to_magic(&id), id);
        assert_eq!(from_magic(&id), id);
    }
}
