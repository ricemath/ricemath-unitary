//! probe
use core::f64::consts::PI;
use ricemath_unitary::euler_zyz::zsx_angles;
use ricemath_unitary::{Complex as C, average_gate_infidelity as agi};

#[test]
fn probe() {
    let (o, l) = (C::<f64>::zero(), C::<f64>::one());
    let units = [l, C::new(0.0, 1.0), -l, C::new(0.0, -1.0)];
    for d in 2..=16_usize {
        for n1 in 0..=d {
            for n2 in 0..=d - n1 {
                for n3 in 0..=d - n1 - n2 {
                    let counts = [d - n1 - n2 - n3, n1, n2, n3];
                    let mut u = vec![o; d * d];
                    let mut v = u.clone();
                    let mut k = 0;
                    for (z, c) in units.iter().zip(counts) {
                        for _ in 0..c {
                            u[k * (d + 1)] = l;
                            v[k * (d + 1)] = *z;
                            k += 1;
                        }
                    }
                    let m = counts[0] as f64 - counts[2] as f64;
                    let n = counts[1] as f64 - counts[3] as f64;
                    let df = d as f64;
                    let want = (df * df - m * m - n * n) / (df * (df + 1.0));
                    let got = agi(d, &u, &v).unwrap();
                    println!("F4 {d} {n1} {n2} {n3} {}", got == want);
                }
            }
        }
    }
    for i in 0..24_i32 {
        for j in 0..24_i32 {
            for anti in [false, true] {
                let x = C::cis(f64::from(i) * PI / 12.0);
                let y = C::cis(f64::from(j) * PI / 12.0);
                let m = if anti { [[o, x], [y, o]] } else { [[x, o], [o, y]] };
                let e = zsx_angles(&m).unwrap();
                let k = (e[3] * 24.0 / PI).round();
                println!("E {i} {j} {anti} {}", e[3] == k * PI / 24.0);
            }
        }
    }
}
