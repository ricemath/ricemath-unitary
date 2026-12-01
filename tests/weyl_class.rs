//! Replay of the CNOT count and perfect-entangler oracle rows, and route P.
#[cfg(test)]
mod common;
use core::f64::consts::FRAC_PI_4 as Q;
use ricemath_unitary::gates::{canonical_gate, kron, rx, ry, rz};
use ricemath_unitary::weyl::{
    cnot_count, cnot_count_from_weyl, is_perfect_entangler, weyl_coordinates,
};
use ricemath_unitary::{Complex, Error, Float, Mat4};

fn list<T: Float>(s: &str) -> Vec<T> {
    s.split(';')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
fn call<T: Float>(function: &str, args: &str, tol: &str) -> Result<u32, Error> {
    let a = list::<T>(args);
    let tol = || list::<T>(tol)[0];
    match function {
        "cnot_count" => {
            let mut u = [[Complex::zero(); 4]; 4];
            for (z, p) in u.iter_mut().flatten().zip(a.chunks(2)) {
                *z = Complex::new(p[0], p[1]);
            }
            cnot_count(&u, tol())
        }
        "cnot_count_from_weyl" => cnot_count_from_weyl([a[0], a[1], a[2]], tol()),
        _ => is_perfect_entangler([a[0], a[1], a[2]]).map(u32::from),
    }
}
fn replay<T: Float>(text: &str) {
    let mut rows = [0; 3];
    let mut errors = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let i = ["cnot_count", "cnot_count_from_weyl", "is_perfect_entangler"]
            .iter()
            .position(|s| *s == f[0])
            .unwrap();
        let got = call::<T>(f[0], f[2], f[3]);
        if f[4] == "-" {
            rows[i] += 1;
            assert_eq!(got, Ok(f[5].parse().unwrap()), "{line}");
        } else {
            errors += 1;
            let want = f[4].strip_prefix("InvalidInput:").unwrap();
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
        }
    }
    assert!(rows.iter().all(|n| *n >= 30), "{rows:?}");
    assert!(errors >= 10);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/weyl_class.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/weyl_class_f32.tsv"));
}

/// The permutation matrix that sends basis state `k` to `p[k]`.
fn permutation<T: Float>(p: [usize; 4]) -> Mat4<T> {
    let mut u = [[Complex::zero(); 4]; 4];
    for (k, r) in p.into_iter().enumerate() {
        u[r][k] = Complex::one();
    }
    u
}
fn named<T: Float>() {
    let can = |a: f64, b: f64| canonical_gate(T::from_f64(a), T::from_f64(b), T::ZERO).unwrap();
    let identity = permutation::<T>([0, 1, 2, 3]);
    let cnot = permutation::<T>([0, 1, 3, 2]);
    let swap = permutation::<T>([0, 2, 1, 3]);
    let mut cz = identity;
    cz[3][3] = -Complex::one();
    let local = kron(
        &rx(T::from_f64(0.7)).unwrap(),
        &common::mul2(
            &ry(T::from_f64(-1.1)).unwrap(),
            &rz(T::from_f64(0.4)).unwrap(),
        ),
    )
    .unwrap();
    let tol = T::from_f64(1024.0) * T::EPSILON;
    for (u, n) in [
        (identity, 0),
        (local, 0),
        (cnot, 1),
        (cz, 1),
        (can(Q, Q), 2),
        (swap, 3),
    ] {
        assert_eq!(cnot_count(&u, tol), Ok(n));
    }
    for (u, perfect) in [
        (cnot, true),
        (can(Q, Q), true),
        (can(Q, Q / 2.0), true),
        (swap, false),
        (identity, false),
    ] {
        let c = weyl_coordinates(&u).unwrap();
        assert_eq!(
            is_perfect_entangler(c),
            Ok(perfect),
            "{:?}",
            c.map(T::to_f64)
        );
    }
}
#[test]
fn named_gates() {
    named::<f64>();
    named::<f32>();
}
#[test]
fn tolerance_and_chamber_edges() {
    let q = Q;
    // A large tolerance moves a point to the lower count; the order of the rules holds.
    assert_eq!(cnot_count_from_weyl([0.1, 0.05, 0.01], 0.1), Ok(0));
    assert_eq!(cnot_count_from_weyl([q - 0.01, 0.01, 0.0], 0.02), Ok(1));
    assert_eq!(cnot_count_from_weyl([0.5, 0.3, -0.01], 0.02), Ok(2));
    // Inside the 4096 eps chamber band, and outside it.
    let e = 4096.0 * f64::EPSILON;
    assert!(is_perfect_entangler([q + e / 2.0, 0.1, 0.0]).is_ok());
    for c in [
        [q + 2.0 * e, 0.1, 0.0],
        [0.2, 0.2 + 2.0 * e, 0.0],
        [0.3, 0.2, -0.2 - 2.0 * e],
        [0.3, -0.1, 0.0],
    ] {
        assert!(matches!(
            is_perfect_entangler(c),
            Err(Error::InvalidInput { name: "c", .. })
        ));
    }
    // The first bad argument names the error.
    assert!(matches!(
        cnot_count_from_weyl([f64::NAN, 0.0, 0.0], -1.0),
        Err(Error::InvalidInput { name: "c", .. })
    ));
}
