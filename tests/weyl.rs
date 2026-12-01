//! Weyl coordinates: fixture replay and route P local equivalence properties.

#[cfg(test)]
mod common;

use ricemath_unitary::gates::{canonical_gate, kron, u3};
use ricemath_unitary::weyl::weyl_coordinates;
use ricemath_unitary::{Complex, Error, Float, Mat4};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("weyl_coordinates", |_, _, a| {
        weyl_coordinates(&common::m4(a)).map(|c| c.to_vec())
    });
    assert_eq!((r.rows, r.error_rows), (21, 2));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn assert_coordinates<T: Float>(u: &Mat4<T>, want: [T; 3], factor: usize) {
    let c = weyl_coordinates(u).unwrap();
    for (got, expected) in c.into_iter().zip(want) {
        assert!((got - expected).abs() <= T::from_usize(factor) * T::EPSILON);
    }
    assert!(c[0] <= T::FRAC_PI_4 + T::from_usize(4096) * T::EPSILON);
    assert!(c[0] >= c[1] && c[1] >= c[2].abs());
}

fn named_gates<T: Float>() -> [Mat4<T>; 5] {
    let (z, o) = (Complex::zero(), Complex::one());
    let i = Complex::new(T::ZERO, T::ONE);
    [
        [[o, z, z, z], [z, o, z, z], [z, z, o, z], [z, z, z, o]],
        [[o, z, z, z], [z, o, z, z], [z, z, z, o], [z, z, o, z]],
        [[o, z, z, z], [z, o, z, z], [z, z, o, z], [z, z, z, -o]],
        [[o, z, z, z], [z, z, i, z], [z, i, z, z], [z, z, z, o]],
        [[o, z, z, z], [z, z, o, z], [z, o, z, z], [z, z, z, o]],
    ]
}

fn named_points<T: Float>() {
    let (z, q) = (T::ZERO, T::FRAC_PI_4);
    let points = [[z, z, z], [q, z, z], [q, z, z], [q, q, z], [q, q, q]];
    for (u, c) in named_gates::<T>().into_iter().zip(points) {
        assert_coordinates(&u, c, 64);
    }
}

#[test]
fn named_gate_points() {
    named_points::<f64>();
    named_points::<f32>();
}

fn canonical_points<T: Float>() {
    for point in [
        [0.3, 0.2, 0.1],
        [0.7, 0.4, -0.2],
        [0.5, 0.5, 0.5],
        [0.6, 0.3, 0.0],
    ] {
        let c = point.map(T::from_f64);
        let u = canonical_gate(c[0], c[1], c[2]).unwrap();
        assert_coordinates(&u, c, 64);
    }
}

#[test]
fn canonical_gate_recovers_chamber_points() {
    canonical_points::<f64>();
    canonical_points::<f32>();
}

fn local_invariance<T: Float>() {
    let local = |t, p, l| u3(T::from_f64(t), T::from_f64(p), T::from_f64(l)).unwrap();
    let left = kron(&local(0.4, -0.7, 1.2), &local(1.1, 0.8, -0.3)).unwrap();
    let right = kron(&local(2.1, 0.2, -1.3), &local(0.6, -1.4, 0.9)).unwrap();
    for point in [[0.3, 0.2, 0.1], [0.7, 0.4, -0.2], [0.5, 0.5, 0.0]] {
        let c = point.map(T::from_f64);
        let u = canonical_gate(c[0], c[1], c[2]).unwrap();
        let transformed = common::mul4(&left, &common::mul4(&u, &right));
        assert_coordinates(&transformed, weyl_coordinates(&u).unwrap(), 256);
    }
}

#[test]
fn local_factors_preserve_coordinates() {
    local_invariance::<f64>();
    local_invariance::<f32>();
}

fn invalid_inputs<T: Float>() {
    let mut u = named_gates::<T>()[0];
    for value in [T::NAN, T::INFINITY, T::TWO] {
        u[0][0] = Complex::real(value);
        assert!(matches!(
            weyl_coordinates(&u),
            Err(Error::InvalidInput { name: "u", .. })
        ));
    }
}

#[test]
fn invalid_input_names_u() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
}

#[test]
fn f32_agrees_with_f64() {
    for point in [[0.3, 0.2, 0.1], [0.7, 0.4, -0.2], [0.5, 0.5, 0.0]] {
        let u = canonical_gate(point[0], point[1], point[2]).unwrap();
        let rounded = u.map(|row| {
            row.map(|z| Complex::new(f32::from_f64(z.re), f32::from_f64(z.im)))
        });
        let c64 = weyl_coordinates(&u).unwrap();
        let c32 = weyl_coordinates(&rounded).unwrap();
        for (a, b) in c32.into_iter().zip(c64) {
            assert!((f64::from(a) - b).abs() <= 1024.0 * f64::from(f32::EPSILON));
        }
    }
}
