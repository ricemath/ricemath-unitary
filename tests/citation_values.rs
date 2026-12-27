//! One value test for each group of functions whose citation names a place or a derivation.
use ricemath_unitary::distance::{diamond_distance_from_phases, diamond_distance_one_qubit};
use ricemath_unitary::fidelity::canonical_average_gate_infidelity;
use ricemath_unitary::gates::{canonical_gate, kron, rz, u3};
use ricemath_unitary::invariants::{locally_equivalent, makhlin_from_weyl, makhlin_invariants};
use ricemath_unitary::local::{
    operator_entanglement, operator_entanglement_from_weyl, operator_schmidt_from_weyl,
};
use ricemath_unitary::weyl::is_perfect_entangler;
use ricemath_unitary::{Complex, Mat4, average_gate_fidelity, average_gate_infidelity};

fn mul(a: &Mat4<f64>, b: &Mat4<f64>) -> Mat4<f64> {
    let mut m = [[Complex::new(0.0, 0.0); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                let (x, y) = (a[i][k], b[k][j]);
                m[i][j] = Complex::new(
                    m[i][j].re + x.re * y.re - x.im * y.im,
                    m[i][j].im + x.re * y.im + x.im * y.re,
                );
            }
        }
    }
    m
}

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} vs {b}");
}

/// Nielsen 2002, Eq. (3): `F = (d F_e + 1)/(d + 1)`, `F_e = abs(tr(U^dagger V))^2/d^2`.
#[test]
fn nielsen_average_fidelity_formula() {
    let one = Complex::new(1.0_f64, 0.0);
    let zero = Complex::new(0.0_f64, 0.0);
    let u = [one, zero, zero, one];
    let v = [one, zero, zero, Complex::new(0.0, 1.0)];
    // t = 1 + i, |t|^2 = 2, d = 2
    let fe = 2.0 / 4.0;
    near(
        average_gate_fidelity(2, &u, &v).unwrap(),
        (2.0 * fe + 1.0) / 3.0,
        1e-14,
    );
    near(
        average_gate_infidelity(2, &u, &v).unwrap(),
        2.0 * (1.0 - fe) / 3.0,
        1e-14,
    );
    // canonical gates, d = 4: 4 (1 - F_e)/5 with F_e = cos^2 dx for a difference (dx, 0, 0)
    let dx = 0.3_f64;
    let got = canonical_average_gate_infidelity([0.0; 3], [dx, 0.0, 0.0]).unwrap();
    near(got, 4.0 * (1.0 - dx.cos().powi(2)) / 5.0, 1e-14);
}

/// Zhang et al. 2003, Eqs. (28), (30): the paper's c is twice the c of `canonical_gate`.
#[test]
fn zhang_makhlin_invariants_formula() {
    let c = [0.21_f64, 0.13, 0.05];
    let p = c.map(|x| 2.0 * x);
    let (cs, sn) = (p.map(f64::cos), p.map(f64::sin));
    let g1re = cs[0].powi(2) * cs[1].powi(2) * cs[2].powi(2)
        - sn[0].powi(2) * sn[1].powi(2) * sn[2].powi(2);
    let g1im = 0.25 * (2.0 * p[0]).sin() * (2.0 * p[1]).sin() * (2.0 * p[2]).sin();
    let g2 = 4.0 * cs[0].powi(2) * cs[1].powi(2) * cs[2].powi(2)
        - 4.0 * sn[0].powi(2) * sn[1].powi(2) * sn[2].powi(2)
        - (2.0 * p[0]).cos() * (2.0 * p[1]).cos() * (2.0 * p[2]).cos();
    let u = canonical_gate(c[0], c[1], c[2]).unwrap();
    for g in [
        makhlin_invariants(&u).unwrap(),
        makhlin_from_weyl(c).unwrap(),
    ] {
        near(g[0], g1re, 1e-12);
        near(g[1], g1im, 1e-12);
        near(g[2], g2, 1e-12);
    }
    // local gates leave the invariants unchanged; another class differs
    let a = kron(&u3(0.4, 0.2, 0.9).unwrap(), &rz(1.1).unwrap()).unwrap();
    let b = kron(&rz(0.3).unwrap(), &u3(1.2, 0.5, 0.1).unwrap()).unwrap();
    let w = mul(&mul(&a, &u), &b);
    assert!(locally_equivalent(&u, &w, 1e-12).unwrap());
    let other = canonical_gate(0.4, 0.1, 0.05).unwrap();
    assert!(!locally_equivalent(&u, &other, 1e-6).unwrap());
}

/// Zhang et al. 2003, Theorem 1: zero in the convex hull of the eigenvalues of m(U).
#[test]
fn zhang_perfect_entangler_theorem() {
    // phases 2 l_k of Can(c): an arc below pi has no zero in the hull
    assert!(!is_perfect_entangler([0.1, 0.0, 0.0]).unwrap());
    assert!(is_perfect_entangler([core::f64::consts::FRAC_PI_4, 0.0, 0.0]).unwrap());
}

/// Derivation of the diamond distance: pure inputs, z in the hull of the eigenvalues.
#[test]
fn diamond_distance_derivation_values() {
    let w = 0.6_f64;
    // distance D from 0 to the chord between 1 and e^(i w), by a fine scan of the chord
    let mut d = f64::MAX;
    for k in 0..=100_000 {
        let q = f64::from(k) / 100_000.0;
        let z = Complex::new(q + (1.0 - q) * w.cos(), (1.0 - q) * w.sin());
        d = d.min(z.re.hypot(z.im));
    }
    let want = 2.0 * (1.0 - d * d).sqrt();
    near(diamond_distance_from_phases(&[0.0, w]).unwrap(), want, 1e-9);
    near(
        diamond_distance_from_phases(&[0.0, w]).unwrap(),
        2.0 * (w / 2.0).sin(),
        1e-14,
    );
    near(
        diamond_distance_from_phases(&[0.0, 2.1, 4.2]).unwrap(),
        2.0,
        1e-14,
    );
    // one qubit: V = rz(t) U gives eigenphases +-t/2 up to a common phase, arc t
    let u = rz(0.0_f64).unwrap();
    let v = rz(0.8_f64).unwrap();
    near(
        diamond_distance_one_qubit(&u, &v).unwrap(),
        2.0 * (0.4_f64).sin(),
        1e-14,
    );
}

/// Derivation of the operator Schmidt coefficients: the Pauli expansion of Can(c).
#[test]
fn operator_schmidt_derivation_values() {
    let c = [0.37_f64, 0.22, 0.11];
    let u = canonical_gate(c[0], c[1], c[2]).unwrap();
    let e = |i: usize, j: usize| u[i][j];
    let g = [
        Complex::new(
            (e(0, 0).re + e(1, 1).re + e(2, 2).re + e(3, 3).re) / 4.0,
            (e(0, 0).im + e(1, 1).im + e(2, 2).im + e(3, 3).im) / 4.0,
        ),
        Complex::new(
            (e(3, 0).re + e(2, 1).re + e(1, 2).re + e(0, 3).re) / 4.0,
            (e(3, 0).im + e(2, 1).im + e(1, 2).im + e(0, 3).im) / 4.0,
        ),
        Complex::new(
            (-e(0, 3).re - e(3, 0).re + e(2, 1).re + e(1, 2).re) / 4.0,
            (-e(0, 3).im - e(3, 0).im + e(2, 1).im + e(1, 2).im) / 4.0,
        ),
        Complex::new(
            (e(0, 0).re - e(1, 1).re - e(2, 2).re + e(3, 3).re) / 4.0,
            (e(0, 0).im - e(1, 1).im - e(2, 2).im + e(3, 3).im) / 4.0,
        ),
    ];
    let mut m: Vec<f64> = g.iter().map(|z| z.re.hypot(z.im)).collect();
    m.sort_by(|a, b| b.total_cmp(a));
    let s = operator_schmidt_from_weyl(c).unwrap();
    for (x, y) in m.iter().zip(s) {
        near(*x, y, 1e-13);
    }
    let want = 1.0 - m.iter().map(|x| x.powi(4)).sum::<f64>();
    near(operator_entanglement_from_weyl(c).unwrap(), want, 1e-13);
    near(operator_entanglement(&u).unwrap(), want, 1e-12);
}
