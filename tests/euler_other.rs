//! Independent Euler oracle replay and reconstruction in three additional bases.
#[cfg(test)]
mod common;
use ricemath_unitary::euler_zxz::{xyx_angles, xzx_angles, yzy_angles};
use ricemath_unitary::gates::{rx, ry, rz};
use ricemath_unitary::{Complex, Error, EulerAngles, Float, Mat2};

fn angles<T: Float>(basis: &str, u: &Mat2<T>) -> Result<EulerAngles<T>, Error> {
    match basis {
        "xyx_angles" => xyx_angles(u),
        "xzx_angles" => xzx_angles(u),
        _ => yzy_angles(u),
    }
}
fn operator<T: Float>(basis: &str, e: EulerAngles<T>) -> Mat2<T> {
    let (a, b, c) = match basis {
        "xyx_angles" => (rx(e.phi), ry(e.theta), rx(e.lambda)),
        "xzx_angles" => (rx(e.phi), rz(e.theta), rx(e.lambda)),
        _ => (ry(e.phi), rz(e.theta), ry(e.lambda)),
    };
    common::mul2(&a.unwrap(), &common::mul2(&b.unwrap(), &c.unwrap()))
        .map(|r| r.map(|z| Complex::cis(e.phase) * z))
}
fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    let mut errors = 0;
    let mut xs = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let i = ["xyx_angles", "xzx_angles", "yzy_angles"]
            .iter()
            .position(|s| *s == f[0])
            .unwrap();
        counts[i] += 1;
        let u = common::m2(&common::args::<T>(f[2]));
        let got = angles(f[0], &u);
        if f[3] != "-" {
            assert!(
                matches!(got, Err(Error::InvalidInput { name: "u", .. })),
                "{line}"
            );
            errors += 1;
            continue;
        }
        let e = got.unwrap();
        let y = [e.theta, e.phi, e.lambda, e.phase].map(Float::to_f64);
        let o = common::nums(f[4]);
        let bound = common::num(f[5]) * common::num(f[6]) * common::eps::<T>();
        for (a, b) in y.iter().zip(&o) {
            assert!(common::within((a - b).abs(), bound), "{line}: {y:?}");
        }
        if f[7] != "-" {
            let x = common::num(f[7]);
            assert!(common::within((y[0] - x).abs(), bound + (o[0] - x).abs()));
            xs += 1;
        }
        assert!(e.theta >= T::ZERO && e.theta <= T::PI);
        for a in [e.phi, e.lambda, e.phase] {
            assert!(a > -T::PI && a <= T::PI);
        }
        let rebuilt = operator(f[0], e);
        for (a, b) in u.iter().flatten().zip(rebuilt.iter().flatten()) {
            assert!(
                (*a - *b).abs().to_f64() <= 128.0 * common::eps::<T>().max(f64::from(f32::EPSILON))
            );
        }
    }
    assert!(counts.iter().all(|n| *n >= 15));
    assert_eq!(errors, 9);
    assert!(xs >= 15);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/euler_other.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/euler_other_f32.tsv"));
}
#[test]
fn endpoints_and_f32_agreement() {
    for basis in ["xyx_angles", "xzx_angles", "yzy_angles"] {
        for theta in [
            0.0,
            1e-7,
            0.3,
            1.7,
            core::f64::consts::PI - 1e-6,
            core::f64::consts::PI,
        ] {
            let u = operator(
                basis,
                EulerAngles {
                    theta,
                    phi: -0.7,
                    lambda: 1.2,
                    phase: 0.4,
                },
            );
            let a = angles(basis, &u).unwrap();
            for (x, y) in u.iter().flatten().zip(operator(basis, a).iter().flatten()) {
                assert!((*x - *y).abs() <= 128.0 * f64::EPSILON);
            }
            let rounded =
                u.map(|r| r.map(|z| Complex::new(f32::from_f64(z.re), f32::from_f64(z.im))));
            let b = angles(basis, &rounded).unwrap();
            // At singularities compare rebuilt operators; the free angles are discontinuous.
            let rebuilt = operator(basis, b);
            for (x, y) in rounded.iter().flatten().zip(rebuilt.iter().flatten()) {
                assert!((*x - *y).abs() <= 128.0 * f32::EPSILON);
            }
            if theta > 1e-5 && theta < core::f64::consts::PI - 1e-5 {
                for (x, y) in [a.theta, a.phi, a.lambda, a.phase]
                    .into_iter()
                    .zip([b.theta, b.phi, b.lambda, b.phase])
                {
                    assert!((x - f64::from(y)).abs() <= 256.0 * f64::from(f32::EPSILON));
                }
            }
        }
        // C4 is checked before conjugation: this defect passes in the original basis.
        let u = [
            [Complex::new(1.0003, 0.0), Complex::new(0.0003, -0.0003)],
            [Complex::new(0.0003, 0.0003), Complex::new(1.0001, 0.0)],
        ];
        assert!(angles(basis, &u).is_ok());
        let u = if basis == "yzy_angles" {
            ry(0.8)
        } else {
            rx(0.8)
        }
        .unwrap();
        let e = angles(basis, &u).unwrap();
        assert!(e.theta.abs() <= 0.0);
        assert!((e.phi - e.lambda).abs() <= 0.0);
    }
}
