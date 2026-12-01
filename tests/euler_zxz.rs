//! ZXZ replay checks and route P reconstruction, range, and input properties.

#[cfg(test)]
mod common;

use ricemath_unitary::euler_zxz::zxz_angles;
use ricemath_unitary::gates::{rx, rz};
use ricemath_unitary::{Complex, Error, Float, Mat2};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("zxz_angles", |_, _, a| {
        zxz_angles(&common::m2(a)).map(|e| vec![e.theta, e.phi, e.lambda, e.phase])
    });
    assert_eq!((r.rows, r.error_rows), (22, 2));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn operator<T: Float>(theta: T, phi: T, lambda: T, phase: T) -> Mat2<T> {
    let m = common::mul2(
        &rz(phi).unwrap(),
        &common::mul2(&rx(theta).unwrap(), &rz(lambda).unwrap()),
    );
    m.map(|row| row.map(|z| Complex::cis(phase) * z))
}

fn check_rebuild<T: Float>(u: &Mat2<T>) {
    let e = zxz_angles(u).unwrap();
    assert!(e.theta >= T::ZERO && e.theta <= T::PI);
    for a in [e.phi, e.lambda, e.phase] {
        assert!(a > -T::PI && a <= T::PI, "angle out of range: {a}");
    }
    let rebuilt = operator(e.theta, e.phi, e.lambda, e.phase);
    for (a, b) in u.iter().flatten().zip(rebuilt.iter().flatten()) {
        assert!((*a - *b).abs() <= T::from_usize(64) * T::EPSILON);
    }
}

fn reconstruction<T: Float>() {
    for (t, p, l, a) in [
        (0.3, -1.1, 2.3, 0.2),
        (1.2, 2.4, -0.7, -0.4),
        (2.9, -2.0, -1.7, 2.6),
        (1e-6, 1.5, -2.5, -2.8),
        (core::f64::consts::PI - 1e-5, -0.4, 0.8, 1.1),
        (0.7, 2.8, 2.9, -1.9),
    ] {
        check_rebuild(&operator(
            T::from_f64(t),
            T::from_f64(p),
            T::from_f64(l),
            T::from_f64(a),
        ));
    }
    let h = T::ONE / T::TWO.sqrt();
    check_rebuild(&[
        [Complex::real(h), Complex::real(h)],
        [Complex::real(h), Complex::real(-h)],
    ]);
    // Sweep both wrap directions and global phases near their range endpoints.
    for p in [-3.0, -1.0, 1.0, 3.0] {
        for l in [-3.0, -1.0, 1.0, 3.0] {
            for a in [-3.0, -1.0, 1.0, 3.0] {
                check_rebuild(&operator(
                    T::from_f64(0.8),
                    T::from_f64(p),
                    T::from_f64(l),
                    T::from_f64(a),
                ));
            }
        }
    }
}

#[test]
fn angles_rebuild_and_stay_in_range() {
    reconstruction::<f64>();
    reconstruction::<f32>();
}

fn endpoints<T: Float>() {
    let z = Complex::<T>::zero();
    let o = Complex::one();
    for u in [
        [[o, z], [z, o]],
        [[o, z], [z, -o]],
        [[z, o], [o, z]],
        [[z, -o.mul_i()], [o.mul_i(), z]],
    ] {
        check_rebuild(&u);
    }
    for p in [-2.4, 0.0, 1.7] {
        let u = rz(T::from_f64(p)).unwrap();
        let e = zxz_angles(&u).unwrap();
        assert!(e.theta.abs() <= T::ZERO);
        assert!((e.phi - e.lambda).abs() <= T::ZERO);
        check_rebuild(&u);
    }
}

#[test]
fn exact_endpoints_and_diagonal_convention() {
    endpoints::<f64>();
    endpoints::<f32>();
}

fn invalid_inputs<T: Float>() {
    let u = rx(T::from_f64(0.3)).unwrap();
    let scaled = u.map(|row| row.map(|z| z.scale(T::from_f64(1.01))));
    let mut nan = u;
    nan[0][0].re = T::NAN;
    for bad in [nan, scaled] {
        assert!(matches!(
            zxz_angles(&bad),
            Err(Error::InvalidInput { name: "u", .. })
        ));
    }
}

#[test]
fn rejects_nan_and_nonunitary_input() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
}

#[test]
fn f32_agrees_with_f64() {
    for t in [0.0, 0.3, 1.2, 2.9, 1e-6, core::f64::consts::PI - 1e-5] {
        let u = operator(t, -1.1, 2.3, 0.4);
        let rounded =
            u.map(|row| row.map(|z| Complex::new(f32::from_f64(z.re), f32::from_f64(z.im))));
        let a = zxz_angles(&u).unwrap();
        let b = zxz_angles(&rounded).unwrap();
        for (x, y) in [a.theta, a.phi, a.lambda, a.phase]
            .into_iter()
            .zip([b.theta, b.phi, b.lambda, b.phase])
        {
            assert!((x - f64::from(y)).abs() <= 256.0 * f64::from(f32::EPSILON));
        }
    }
}
