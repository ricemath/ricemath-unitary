//! Given one-qubit inputs, ZSX and PSX angles replay the oracle and rebuild the circuit.
#[cfg(test)]
mod common;
use ricemath_unitary::euler_zyz::{psx_angles, zsx_angles};
use ricemath_unitary::{Complex, Error, Float, Mat2, gates};

fn angles<T: Float>(name: &str, u: &Mat2<T>) -> Result<[T; 4], Error> {
    match name {
        "zsx_angles" => zsx_angles(u),
        "psx_angles" => psx_angles(u),
        _ => panic!("unknown function {name}"),
    }
}
fn nums(text: &str) -> Vec<f64> {
    text.split(';').map(|s| s.parse().unwrap()).collect()
}
fn operator<T: Float>(name: &str, [a2, a1, a0, phase]: [T; 4]) -> Mat2<T> {
    let sx = [
        [
            Complex::new(T::HALF, T::HALF),
            Complex::new(T::HALF, -T::HALF),
        ],
        [
            Complex::new(T::HALF, -T::HALF),
            Complex::new(T::HALF, T::HALF),
        ],
    ];
    let z = |a| {
        if name == "zsx_angles" {
            gates::rz(a).unwrap()
        } else {
            [
                [Complex::one(), Complex::zero()],
                [Complex::zero(), Complex::cis(a)],
            ]
        }
    };
    common::mul2(
        &z(a2),
        &common::mul2(&sx, &common::mul2(&z(a1), &common::mul2(&sx, &z(a0)))),
    )
    .map(|r| r.map(|v| Complex::cis(phase) * v))
}
fn residual<T: Float>(u: &Mat2<T>, v: &Mat2<T>) -> f64 {
    u.iter()
        .flatten()
        .zip(v.iter().flatten())
        .map(|(a, b)| (*a - *b).abs().to_f64())
        .fold(0.0, f64::max)
}
fn replay<T: Float>(text: &str) {
    let (mut values, mut errors, mut xs) = ([0; 2], 0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let u = common::m2(&nums(f[2]).into_iter().map(T::from_f64).collect::<Vec<_>>());
        let got = angles(f[0], &u);
        if f[3] != "-" {
            assert!(
                matches!(got, Err(Error::InvalidInput { name: "u", .. })),
                "{line}"
            );
            errors += 1;
            continue;
        }
        let y = got.unwrap();
        let o = nums(f[4]);
        assert_eq!(o.len(), 4);
        let scale: f64 = f[5].parse().unwrap();
        let k: f64 = f[6].parse().unwrap();
        let bound = k * common::eps::<T>() * scale;
        for (a, b) in y.iter().zip(o) {
            assert!(
                common::within((a.to_f64() - b).abs(), bound),
                "{line}: {y:?}"
            );
            assert!(*a > -T::PI && *a <= T::PI, "{line}: {y:?}");
        }
        let rebuilt = operator(f[0], y);
        let p_bound = 128.0 * common::eps::<T>().max(f64::from(f32::EPSILON));
        assert!(residual(&u, &rebuilt) <= p_bound, "{line}: {y:?}");
        let x: f64 = f[7].parse().unwrap();
        // X is the independent numpy circuit residual; compare residuals with the angle bound.
        assert!(common::within(
            (residual(&u, &rebuilt) - x).abs(),
            8.0 * bound
        ));
        xs += 1;
        values[usize::from(f[0] == "psx_angles")] += 1;
        let z = zsx_angles(&u).unwrap();
        let p = psx_angles(&u).unwrap();
        assert!((z[1] - p[1]).abs().to_f64() <= 8.0 * common::eps::<T>());
    }
    assert!(values.iter().all(|n| *n >= 15));
    assert_eq!(errors, 6);
    assert_eq!(xs, values.iter().sum::<usize>());
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/euler_sx.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/euler_sx_f32.tsv"));
}
#[test]
fn endpoints_wraps_and_f32_agreement() {
    for name in ["zsx_angles", "psx_angles"] {
        for theta in [
            0.0,
            1e-7,
            0.3,
            1.7,
            core::f64::consts::PI - 1e-6,
            core::f64::consts::PI,
        ] {
            for phi in [-3.0, -0.7, 0.0, 2.9] {
                let u = gates::u3(theta, phi, 1.2)
                    .unwrap()
                    .map(|r| r.map(|v| Complex::cis(2.8) * v));
                let a = angles(name, &u).unwrap();
                assert!(residual(&u, &operator(name, a)) <= 128.0 * f64::EPSILON);
                let rounded =
                    u.map(|r| r.map(|v| Complex::new(f32::from_f64(v.re), f32::from_f64(v.im))));
                let b = angles(name, &rounded).unwrap();
                assert!(residual(&rounded, &operator(name, b)) <= 128.0 * f64::from(f32::EPSILON));
                // At poles and the outer-angle wrap, compare reconstructed circuits instead.
                if theta > 1e-5 && theta < core::f64::consts::PI - 1e-5 && phi.abs() > 1e-5 {
                    for (x, y) in a.into_iter().zip(b) {
                        let d = (x - f64::from(y)).abs();
                        assert!(
                            d.min((d - core::f64::consts::TAU).abs())
                                <= 256.0 * f64::from(f32::EPSILON)
                        );
                    }
                }
            }
        }
    }
}
