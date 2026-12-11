//! Scratch.
use ricemath_unitary::distance::diamond_distance_one_qubit;
use ricemath_unitary::weyl::is_perfect_entangler;
use ricemath_unitary::Complex;

#[test]
fn scratch_pe() {
    let q = core::f64::consts::FRAC_PI_4;
    let mut h: u64 = 1469598103934665603;
    let n: i32 = 60;
    for i in 0..=n {
        for j in 0..=i {
            for k in -j..=j {
                let c0 = q * f64::from(i) / f64::from(n);
                let c1 = q * f64::from(j) / f64::from(n);
                let c2 = q * f64::from(k) / f64::from(n);
                let b = is_perfect_entangler([c0, c1, c2]).unwrap() as u64;
                h = (h ^ b).wrapping_mul(1099511628211);
            }
        }
    }
    println!("PE {h}");
}

#[test]
fn scratch_diamond() {
    let mut h: u64 = 1469598103934665603;
    let cases = [
        (0.3, 0.2, 0.1),
        (1e-3, 2e-3, 1e-3),
        (1e-6, 1e-6, 2e-6),
        (2.0, 1.0, 0.5),
        (3.0, 3.0, 3.0),
        (0.0, 1e-9, 0.0),
        (1.0, 0.0, 0.0),
        (0.7, 3.1, 1.7),
        (1e-7, 0.0, 0.0),
        (2.5, 0.0, 2.5),
    ];
    for (a, b, c) in cases {
        let (a, b, c): (f64, f64, f64) = (a, b, c);
        let z = Complex::<f64>::zero();
        let m = |x: f64| Complex::cis(x);
        let (cb, sb) = ((b / 2.0).cos(), (b / 2.0).sin());
        let v = [
            [m(-(a + c) / 2.0).scale(cb), -(m(-(a - c) / 2.0).scale(sb))],
            [m((a - c) / 2.0).scale(sb), m((a + c) / 2.0).scale(cb)],
        ];
        let g = m(0.37);
        let v = [[v[0][0] * g, v[0][1] * g], [v[1][0] * g, v[1][1] * g]];
        let i = [[Complex::one(), z], [z, Complex::one()]];
        let d = diamond_distance_one_qubit(&i, &v).unwrap();
        let d2 = diamond_distance_one_qubit(&v, &i).unwrap();
        let ct = (b / 2.0).cos() * ((a + c) / 2.0).cos(); let want = 2.0 * (1.0 - ct * ct).sqrt(); println!("D {a} {b} {c} {:e} {:e}", (d - want).abs() / want, (d2 - want).abs() / want);
        h = ((h ^ d.to_bits()).wrapping_mul(31) ^ d2.to_bits().rotate_left(7)).wrapping_mul(1099511628211);
    }
    println!("DH {h}");
}
