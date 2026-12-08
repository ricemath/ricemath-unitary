//! probe
use core::f64::consts::{FRAC_1_SQRT_2 as R, FRAC_PI_4, PI};
use ricemath_unitary::distance::diamond_distance_one_qubit as dd;
use ricemath_unitary::euler_zyz::zsx_angles;
use ricemath_unitary::weyl::is_perfect_entangler as pe;
use ricemath_unitary::{Complex as C, average_gate_infidelity as agi, ry};

#[test]
fn probe() {
    let (o, l) = (C::<f64>::zero(), C::<f64>::one());
    let id = [[l, o], [o, l]];
    for k in 1..100 {
        let t = f64::from(k) / 32.0;
        let v = [[l, o], [o, C::cis(t)]];
        let want = 2.0 * libm::sin(t / 2.0);
        println!("D diag {k} {}", dd(&id, &v).unwrap() == want);
        let a = f64::from(k % 7) / 4.0;
        let r = dd(&ry(a).unwrap(), &ry(a + t).unwrap()).unwrap();
        println!("D ry {k} {}", r == want);
        let f = agi(2, &[l, o, o, l], &[l, o, o, C::cis(t)]).unwrap();
        println!("F diag {k} {:x}", f.to_bits());
    }
    for (n, z) in [(1, C::new(0.0, 1.0)), (2, -l)] {
        let f = agi(2, &[l, o, o, l], &[l, o, o, z]).unwrap();
        println!("F exact {n} {}", f == f64::from(n) / 3.0);
    }
    for (n, d) in [
        (0.6, [l, l, l, -l]),
        (0.3, [l, l, l, C::new(0.0, 1.0)]),
        (0.8, [l, l, -l, -l]),
    ] {
        let mut u = [o; 16];
        let mut v = [o; 16];
        for i in 0..4 {
            u[5 * i] = l;
            v[5 * i] = d[i];
        }
        println!("F4 {n} {}", agi(4, &u, &v).unwrap() == n);
    }
    let h = C::new(R, R);
    let i1 = C::new(0.0, 1.0);
    let ph = [l, h, i1, h * i1, -l, -h, -i1, h.conj()];
    for (i, x) in ph.iter().enumerate() {
        for (j, y) in ph.iter().enumerate() {
            for anti in [false, true] {
                let u = if anti {
                    [[o, *x], [*y, o]]
                } else {
                    [[*x, o], [o, *y]]
                };
                let e = zsx_angles(&u).unwrap();
                let k = (e[3] / FRAC_PI_4).round();
                println!("E {i} {j} {anti} {}", e[3] == k * FRAC_PI_4);
            }
        }
    }
    for k in 0..=16 {
        let t = f64::from(k) * PI / 64.0;
        for m in -40..=40 {
            let x = f64::from(m) * f64::EPSILON;
            let y = FRAC_PI_4 - t + x;
            for c in [
                [y, t, 0.0],
                [y, t, t],
                [y, t, -t],
                [FRAC_PI_4, t, y],
                [FRAC_PI_4, t, -y],
                [FRAC_PI_4 + x, t, FRAC_PI_4 - t],
                [FRAC_PI_4 + x, t, t - FRAC_PI_4],
                [t + x, FRAC_PI_4 - t, FRAC_PI_4 - t],
            ] {
                if let Ok(r) = pe(c) {
                    let b = c.map(f64::to_bits);
                    println!("W {k} {m} {b:x?} {r}");
                }
            }
        }
    }
}
