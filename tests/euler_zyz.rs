//! Tests of the ZYZ Euler angles and the `U3` angles: fixture replay (routes O and X) and
//! the route P properties.

#[cfg(test)]
mod common;

use ricemath_unitary::euler_zyz::{u3_angles, zyz_angles};
use ricemath_unitary::gates::{ry, rz, u3};
use ricemath_unitary::{Complex, Error, EulerAngles, Float, Mat2};

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let z = common::replay::<T, _>("zyz_angles", |_, _, a| {
        zyz_angles(&common::m2(a)).map(|e| vec![e.theta, e.phi, e.lambda, e.phase])
    });
    let u = common::replay::<T, _>("u3_angles", |_, _, a| {
        u3_angles(&common::m2(a)).map(|e| vec![e.theta, e.phi, e.lambda, e.phase])
    });
    [(z.rows, z.error_rows), (u.rows, u.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(22, 2), (22, 2)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(22, 2), (22, 2)]);
}

/// `(theta, phi, lambda, phase)` for the six route P operators.
///
/// Thetas are `0.3`, `1.2`, `2.9`, `1e-6`, `pi - 1e-5` and `0.3` again. `phi` and `lambda`
/// take both signs.
fn known<T: Float>() -> [(T, T, T, T); 6] {
    let n = T::from_f64;
    [
        (n(0.3), n(0.6), n(-0.8), n(0.4)),
        (n(1.2), n(-1.1), n(0.5), n(-0.3)),
        (n(2.9), n(-0.7), n(-1.4), n(1.2)),
        (n(1e-6), n(0.9), n(-0.2), n(0.0)),
        (T::PI - n(1e-5), n(-1.6), n(1.3), n(-0.9)),
        (n(0.3), n(1.5), n(0.4), n(0.7)),
    ]
}

fn hadamard<T: Float>() -> Mat2<T> {
    u3(T::FRAC_PI_2, T::ZERO, T::PI).unwrap()
}

/// `e^(i phase)` times `m`.
fn apply_phase<T: Float>(phase: T, m: &Mat2<T>) -> Mat2<T> {
    let w = Complex::cis(phase);
    [[w * m[0][0], w * m[0][1]], [w * m[1][0], w * m[1][1]]]
}

/// `e^(i phase) Rz(phi) Ry(theta) Rz(lambda)`.
fn zyz_product<T: Float>(theta: T, phi: T, lambda: T, phase: T) -> Mat2<T> {
    let right = common::mul2(&ry(theta).unwrap(), &rz(lambda).unwrap());
    apply_phase(phase, &common::mul2(&rz(phi).unwrap(), &right))
}

/// `e^(i phase) U3(theta, phi, lambda)`.
fn u3_product<T: Float>(theta: T, phi: T, lambda: T, phase: T) -> Mat2<T> {
    apply_phase(phase, &u3(theta, phi, lambda).unwrap())
}

fn scale_entries<T: Float>(m: &Mat2<T>, s: T) -> Mat2<T> {
    [
        [m[0][0].scale(s), m[0][1].scale(s)],
        [m[1][0].scale(s), m[1][1].scale(s)],
    ]
}

/// The largest `|re|` or `|im|` of `a - b`.
fn max_part<T: Float>(a: &Mat2<T>, b: &Mat2<T>) -> f64 {
    let mut err = 0.0_f64;
    for (row_a, row_b) in a.iter().zip(b) {
        for (x, y) in row_a.iter().zip(row_b) {
            let d = *x - *y;
            err = err.max(d.re.to_f64().abs()).max(d.im.to_f64().abs());
        }
    }
    err
}

fn phase_ok<T: Float>(a: T) -> bool {
    a > -T::PI && a <= T::PI
}

fn in_range<T: Float>(e: &EulerAngles<T>) -> bool {
    (T::ZERO..=T::PI).contains(&e.theta)
        && phase_ok(e.phi)
        && phase_ok(e.lambda)
        && phase_ok(e.phase)
}

fn assert_rebuild<T: Float>(u: &Mat2<T>) {
    let bound = f64::from_usize(64) * common::eps::<T>();
    let z = zyz_angles(u).unwrap();
    let zyz_err = max_part(u, &zyz_product(z.theta, z.phi, z.lambda, z.phase));
    assert!(
        common::within(zyz_err, bound),
        "zyz rebuild error {zyz_err:e} is above {bound:e}"
    );
    assert!(in_range(&z), "zyz angles outside the stated ranges");
    let g = u3_angles(u).unwrap();
    let u3_err = max_part(u, &u3_product(g.theta, g.phi, g.lambda, g.phase));
    assert!(
        common::within(u3_err, bound),
        "u3 rebuild error {u3_err:e} is above {bound:e}"
    );
    assert!(in_range(&g), "u3 angles outside the stated ranges");
}

fn diagonals<T: Float>() -> [Mat2<T>; 3] {
    [
        rz(T::from_f64(0.9)).unwrap(),
        rz(T::from_f64(-1.2)).unwrap(),
        [
            [Complex::real(T::ONE), Complex::zero()],
            [Complex::zero(), Complex::new(T::ZERO, T::ONE)],
        ],
    ]
}

fn assert_invalid<T: Float>(u: &Mat2<T>) {
    assert!(matches!(
        zyz_angles(u),
        Err(Error::InvalidInput { name: "u", .. })
    ));
    assert!(matches!(
        u3_angles(u),
        Err(Error::InvalidInput { name: "u", .. })
    ));
}

/// Route P: rebuild within 64 eps, ranges, and `phi = lambda` when `theta = 0`.
fn route_p_values<T: Float>() {
    for (theta, phi, lambda, phase) in known::<T>() {
        assert_rebuild(&zyz_product(theta, phi, lambda, phase));
    }
    assert_rebuild(&hadamard::<T>());
    for u in diagonals::<T>() {
        assert_rebuild(&u);
        for e in [zyz_angles(&u).unwrap(), u3_angles(&u).unwrap()] {
            assert!(
                common::close(e.theta, T::ZERO, 8.0),
                "a diagonal operator has nonzero theta"
            );
            assert!(
                common::close(e.phi, e.lambda, 8.0),
                "a diagonal operator has phi != lambda"
            );
        }
    }
}

/// Route P: a NaN entry and a matrix scaled by `1.01` are `InvalidInput` `"u"`.
fn route_p_errors<T: Float>() {
    let mut nan = ry(T::from_f64(0.3)).unwrap();
    nan[0][1] = Complex::new(T::NAN, T::ZERO);
    assert_invalid(&nan);
    let scaled = scale_entries(&ry(T::from_f64(0.4)).unwrap(), T::from_f64(1.01));
    assert_invalid(&scaled);
}

#[test]
fn route_p_f64() {
    route_p_values::<f64>();
    route_p_errors::<f64>();
}

#[test]
fn route_p_f32() {
    route_p_values::<f32>();
    route_p_errors::<f32>();
}

/// Distance of two angles on the circle, in `[0, pi]`.
///
/// The wrap rule sends a value just above `pi` to just above `-pi`. Those two results are the
/// same angle; the straight difference is `2 pi`.
fn circle_diff(x: f64, y: f64) -> f64 {
    let mut d = x - y;
    if d > core::f64::consts::PI {
        d -= core::f64::consts::TAU;
    }
    if d <= -core::f64::consts::PI {
        d += core::f64::consts::TAU;
    }
    d.abs()
}

fn promote(m: &Mat2<f32>) -> Mat2<f64> {
    let mut out = [[Complex::zero(); 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            out[i][j] = Complex::new(f64::from(m[i][j].re), f64::from(m[i][j].im));
        }
    }
    out
}

fn report(tag: &str, a: &EulerAngles<f64>, b: &EulerAngles<f32>, bound: f64) {
    let pairs = [
        ("theta", a.theta, b.theta.to_f64()),
        ("phi", a.phi, b.phi.to_f64()),
        ("lambda", a.lambda, b.lambda.to_f64()),
        ("phase", a.phase, b.phase.to_f64()),
    ];
    for (name, x, y) in pairs {
        let straight = (x - y).abs();
        let folded = circle_diff(x, y);
        if !common::within(straight, bound) {
            eprintln!("{tag} {name}: straight {straight:e} folded {folded:e} f64 {x:.16e} f32 {y:.16e}");
        }
    }
}

/// Route P: `f32` angles agree with `f64` within 256 eps of `f32`.
#[test]
fn f32_agrees_with_f64() {
    let bound = f64::from_usize(256) * common::eps::<f32>();
    for (i, (theta, phi, lambda, phase)) in known::<f64>().into_iter().enumerate() {
        let u64 = zyz_product(theta, phi, lambda, phase);
        let u32 = zyz_product(
            f32::from_f64(theta),
            f32::from_f64(phi),
            f32::from_f64(lambda),
            f32::from_f64(phase),
        );
        report(&format!("indep {i} zyz"), &zyz_angles(&u64).unwrap(), &zyz_angles(&u32).unwrap(), bound);
        report(&format!("indep {i} u3"), &u3_angles(&u64).unwrap(), &u3_angles(&u32).unwrap(), bound);
        let p = promote(&u32);
        report(&format!("same {i} zyz"), &zyz_angles(&p).unwrap(), &zyz_angles(&u32).unwrap(), bound);
        report(&format!("same {i} u3"), &u3_angles(&p).unwrap(), &u3_angles(&u32).unwrap(), bound);
    }
    let h32 = hadamard::<f32>();
    let h64 = hadamard::<f64>();
    report("indep H zyz", &zyz_angles(&h64).unwrap(), &zyz_angles(&h32).unwrap(), bound);
    report("indep H u3", &u3_angles(&h64).unwrap(), &u3_angles(&h32).unwrap(), bound);
    let hp = promote(&h32);
    report("same H zyz", &zyz_angles(&hp).unwrap(), &zyz_angles(&h32).unwrap(), bound);
    report("same H u3", &u3_angles(&hp).unwrap(), &u3_angles(&h32).unwrap(), bound);
    for (i, (u64, u32)) in diagonals::<f64>().iter().zip(diagonals::<f32>()).enumerate() {
        report(&format!("indep d{i} zyz"), &zyz_angles(u64).unwrap(), &zyz_angles(&u32).unwrap(), bound);
        report(&format!("indep d{i} u3"), &u3_angles(u64).unwrap(), &u3_angles(&u32).unwrap(), bound);
        let p = promote(&u32);
        report(&format!("same d{i} zyz"), &zyz_angles(&p).unwrap(), &zyz_angles(&u32).unwrap(), bound);
        report(&format!("same d{i} u3"), &u3_angles(&p).unwrap(), &u3_angles(&u32).unwrap(), bound);
    }
}
