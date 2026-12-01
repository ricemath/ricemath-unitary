//! Tests of the KAK decomposition: the replay of every fixture row (routes O and X, error
//! rows), and the route P properties of the factors (product, determinants, chamber).

#[cfg(test)]
mod common;

use common::Table;
use ricemath_unitary::gates::{canonical_gate, kron};
use ricemath_unitary::kak::kak_decompose;
use ricemath_unitary::weyl::weyl_coordinates;
use ricemath_unitary::{Complex, Error, Float, KakDecomposition, Mat2, Mat4};

fn replay_all<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("kak_decompose", |_, _, a| {
        kak_decompose(&common::m4(a)).map(|k| k.c.to_vec())
    });
    (r.rows, r.error_rows)
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), (21, 2));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), (21, 2));
}

/// `e^(i phase) kron(a0, a1) Can(c) kron(b0, b1)`.
fn rebuild<T: Float>(k: &KakDecomposition<T>) -> Mat4<T> {
    let left = kron(&k.a0, &k.a1).unwrap();
    let can = canonical_gate(k.c[0], k.c[1], k.c[2]).unwrap();
    let right = kron(&k.b0, &k.b1).unwrap();
    let w = Complex::cis(k.phase);
    common::mul4(&common::mul4(&left, &can), &right).map(|row| row.map(|z| w * z))
}

fn det2<T: Float>(m: &Mat2<T>) -> Complex<T> {
    m[0][0] * m[1][1] - m[0][1] * m[1][0]
}

/// Route P for one operator: product within `product_k eps + 2 defect(u)`, the four
/// determinants within `64 eps` of 1, the phase range, `c` in the chamber and equal to
/// `weyl_coordinates(u)`.
fn check<T: Float>(u: &Mat4<T>, product_k: f64, what: &str) -> KakDecomposition<T> {
    let eps = common::eps::<T>();
    let k = kak_decompose(u).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let bound = product_k * eps + 2.0 * common::defect4(u);
    let err = common::max_diff4(&rebuild(&k), u);
    assert!(
        err <= bound,
        "{what}: product error {err:e}, bound {bound:e}"
    );
    for m in [&k.a0, &k.a1, &k.b0, &k.b1] {
        let d = det2(m) - Complex::one();
        let size = d.re.to_f64().hypot(d.im.to_f64());
        assert!(size <= 64.0 * eps, "{what}: det error {size:e}");
    }
    let pi = T::PI.to_f64();
    let phase = k.phase.to_f64();
    assert!(phase > -pi && phase <= pi, "{what}: phase {phase}");
    let [c0, c1, c2] = k.c.map(Float::to_f64);
    let face = core::f64::consts::FRAC_PI_4 + 4096.0 * eps;
    // The snap step of `chamber` can leave c0 below c1 by rounding near the face pi/4.
    assert!(
        c0 <= face && c0 >= c1 - 8192.0 * eps && c1 >= c2.abs(),
        "{what}: chamber {c0} {c1} {c2}"
    );
    assert_eq!(k.c, weyl_coordinates(u).unwrap(), "{what}");
    k
}

fn rows_rebuild<T: Float>(product_k: f64) -> usize {
    let t = Table::read::<T>();
    let (f, e, ca) = (t.col("function"), t.col("error"), t.col("args"));
    let mut n = 0;
    for r in t
        .rows
        .iter()
        .filter(|r| r[f] == "kak_decompose" && r[e] == "-")
    {
        let u = common::m4(&common::args::<T>(&r[ca]));
        check(&u, product_k, &format!("{} {:?}", t.name, &r[..ca]));
        n += 1;
    }
    n
}

#[test]
fn every_value_row_rebuilds_f64() {
    assert_eq!(rows_rebuild::<f64>(256.0), 19);
}

#[test]
fn every_value_row_rebuilds_f32() {
    // 256 eps is inside the bound of 1024 eps that f32 must meet.
    assert_eq!(rows_rebuild::<f32>(256.0), 19);
}

/// A matrix with the entry `w[i]` in row `i`, column `column[i]`.
fn monomial<T: Float>(column: [usize; 4], w: [Complex<T>; 4]) -> Mat4<T> {
    let mut m = [[Complex::zero(); 4]; 4];
    for ((row, j), z) in m.iter_mut().zip(column).zip(w) {
        row[j] = z;
    }
    m
}

/// Identity, CNOT, `iSWAP` and SWAP with their coordinates in units of `pi/4`.
fn named<T: Float>() -> [(Mat4<T>, [f64; 3]); 4] {
    let (l, i) = (Complex::one(), Complex::new(T::ZERO, T::ONE));
    [
        (monomial([0, 1, 2, 3], [l; 4]), [0.0, 0.0, 0.0]),
        (monomial([0, 1, 3, 2], [l; 4]), [1.0, 0.0, 0.0]),
        (monomial([0, 2, 1, 3], [l, i, i, l]), [1.0, 1.0, 0.0]),
        (monomial([0, 2, 1, 3], [l; 4]), [1.0, 1.0, 1.0]),
    ]
}

fn named_gates<T: Float>(product_k: f64) {
    for (n, (u, want)) in named::<T>().iter().enumerate() {
        let k = check(u, product_k, &format!("named gate {n}"));
        for (got, w) in k.c.iter().zip(want) {
            let err = (got.to_f64() - w * core::f64::consts::FRAC_PI_4).abs();
            // The reference pi/4 is f64; in f32 its rounding is far inside 64 eps.
            assert!(err <= 64.0 * common::eps::<T>(), "gate {n}: {err:e}");
        }
    }
}

#[test]
fn named_gates_have_their_coordinates() {
    named_gates::<f64>(256.0);
    named_gates::<f32>(1024.0);
}

#[test]
fn a_nan_entry_is_invalid_input() {
    let mut u = named::<f64>()[0].0;
    u[2][1] = Complex::new(f64::NAN, 0.0);
    assert!(matches!(
        kak_decompose(&u),
        Err(Error::InvalidInput { name: "u", .. })
    ));
}
