//! temporary probe
use ricemath_unitary::*;
type M = [[Complex<f64>; 4]; 4];
fn mul(a: &M, b: &M) -> M {
    let mut m = [[Complex::zero(); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                m[i][j] = m[i][j] + a[i][k] * b[k][j];
            }
        }
    }
    m
}
#[test]
fn probe() {
    let z = Complex::<f64>::zero();
    let l = Complex::one();
    let i = Complex::new(0.0, 1.0);
    let ones = [
        [[l, z], [z, l]],
        [[z, l], [l, z]],
        [[z, -l], [l, z]],
        [[l, z], [z, -l]],
        [[l, z], [z, i]],
        [[z, i], [i, z]],
    ];
    let perms = [[0, 1, 2, 3], [0, 1, 3, 2], [0, 2, 1, 3], [1, 0, 3, 2], [0, 3, 2, 1]];
    let ph = [l, i, -l, -i];
    let mut gates: Vec<M> = vec![];
    for p in perms {
        for d in 0..4 {
            for e in 0..4 {
                let mut g = [[z; 4]; 4];
                for r in 0..4 {
                    g[r][p[r]] = l;
                }
                g[3][p[3]] = ph[d];
                g[2][p[2]] = ph[e];
                gates.push(g);
            }
        }
    }
    for a in 0..6 {
        for b in 0..6 {
            for (k, g) in gates.iter().enumerate() {
                let loc = kron(&ones[a], &ones[b]).unwrap();
                let u = mul(&loc, g);
                if let Ok(d) = kak_decompose(&u) {
                    println!("P {a} {b} {k} {:016x} {:?}", d.phase.to_bits(), d.phase);
                }
            }
        }
    }
}
