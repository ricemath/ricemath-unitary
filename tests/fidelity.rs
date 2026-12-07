//! Tests of the process fidelity, the average gate fidelity and the average gate infidelity.

#[cfg(test)]
mod common;

use ricemath_unitary::fidelity::{
    average_gate_fidelity, average_gate_infidelity, process_fidelity,
};
use ricemath_unitary::gates::{kron, rx, ry, rz};
use ricemath_unitary::{Complex, Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let p = common::replay::<T, _>("process_fidelity", |_, i, a| {
        let (u, v) = common::split(a, 2 * i[0] * i[0]);
        process_fidelity(i[0], &common::cm(u), &common::cm(v)).map(|x| vec![x])
    });
    let g = common::replay::<T, _>("average_gate_fidelity", |_, i, a| {
        let (u, v) = common::split(a, 2 * i[0] * i[0]);
        average_gate_fidelity(i[0], &common::cm(u), &common::cm(v)).map(|x| vec![x])
    });
    let n = common::replay::<T, _>("average_gate_infidelity", |_, i, a| {
        let (u, v) = common::split(a, 2 * i[0] * i[0]);
        average_gate_infidelity(i[0], &common::cm(u), &common::cm(v)).map(|x| vec![x])
    });
    [
        (p.rows, p.error_rows),
        (g.rows, g.error_rows),
        (n.rows, n.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(17, 4), (17, 4), (17, 4)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(17, 4), (17, 4), (17, 4)]);
}

fn eye<T: Float>(d: usize) -> Vec<Complex<T>> {
    let mut m = vec![Complex::zero(); d * d];
    for i in 0..d {
        m[i * d + i] = Complex::one();
    }
    m
}

fn row_major<T: Float, const N: usize>(m: &[[Complex<T>; N]; N]) -> Vec<Complex<T>> {
    m.iter().flat_map(|r| r.iter().copied()).collect()
}

fn phased<T: Float>(g: T, u: &[Complex<T>]) -> Vec<Complex<T>> {
    let w = Complex::cis(g);
    u.iter().map(|z| w * *z).collect()
}

/// `k` machine epsilons of `T`.
fn ticks<T: Float>(k: f64) -> f64 {
    k * T::EPSILON.to_f64()
}

fn pauli_x<T: Float>() -> Vec<Complex<T>> {
    vec![
        Complex::zero(),
        Complex::one(),
        Complex::one(),
        Complex::zero(),
    ]
}

fn pauli_z<T: Float>() -> Vec<Complex<T>> {
    vec![
        Complex::one(),
        Complex::zero(),
        Complex::zero(),
        Complex::new(-T::ONE, T::ZERO),
    ]
}

struct GatePair<T: Float> {
    d: usize,
    u: Vec<Complex<T>>,
    v: Vec<Complex<T>>,
}

fn gate_pair<T: Float>(d: usize, u: Vec<Complex<T>>, v: Vec<Complex<T>>) -> GatePair<T> {
    GatePair { d, u, v }
}

/// Four pairs: a near match, a moderate angle, an orthogonal pair, and two 4 by 4 gates.
fn pairs<T: Float>() -> [GatePair<T>; 4] {
    let near = row_major(&rz(T::from_f64(1e-6)).unwrap());
    let mid = row_major(&rz(T::from_f64(0.5)).unwrap());
    let left = {
        let p = rx(T::from_f64(0.25)).unwrap();
        let q = ry(T::from_f64(0.5)).unwrap();
        row_major(&kron(&p, &q).unwrap())
    };
    let right = {
        let p = rz(T::from_f64(0.5)).unwrap();
        let q = rx(T::from_f64(0.25)).unwrap();
        row_major(&kron(&p, &q).unwrap())
    };
    [
        gate_pair(2, eye::<T>(2), near),
        gate_pair(2, eye::<T>(2), mid),
        gate_pair(2, pauli_x(), pauli_z()),
        gate_pair(4, left, right),
    ]
}

/// Route P: `v = e^(i g) u` has both fidelities at 1 and infidelity at most `64 eps`.
fn global_phase<T: Float>() {
    let two = row_major(&rx(T::from_f64(0.5)).unwrap());
    let four = {
        let p = rx(T::from_f64(0.25)).unwrap();
        let q = ry(T::from_f64(0.5)).unwrap();
        row_major(&kron(&p, &q).unwrap())
    };
    let phases = [T::ZERO, T::from_f64(0.5), T::FRAC_PI_2];
    for (d, u) in [(2, two), (4, four)] {
        for g in phases {
            let v = phased(g, &u);
            let pro = process_fidelity(d, &u, &v).unwrap();
            let avg = average_gate_fidelity(d, &u, &v).unwrap();
            let inf = average_gate_infidelity(d, &u, &v).unwrap();
            let lim = ticks::<T>(64.0);
            assert!(
                common::within((pro.to_f64() - 1.0).abs(), lim),
                "process d={d} g={g} value={pro}"
            );
            assert!(
                common::within((avg.to_f64() - 1.0).abs(), lim),
                "average d={d} g={g} value={avg}"
            );
            assert!(
                common::within(inf.to_f64().abs(), lim),
                "infidelity d={d} g={g} value={inf}"
            );
        }
    }
}

#[test]
fn global_phase_fidelity_is_one() {
    global_phase::<f64>();
    global_phase::<f32>();
}

/// Route P: each fidelity is symmetric in the two operators, within `16 eps`.
fn symmetric<T: Float>() {
    let lim = ticks::<T>(16.0);
    for pair in pairs::<T>() {
        let (d, u, v) = (pair.d, &pair.u, &pair.v);
        let checks = [
            (
                process_fidelity(d, u, v).unwrap(),
                process_fidelity(d, v, u).unwrap(),
            ),
            (
                average_gate_fidelity(d, u, v).unwrap(),
                average_gate_fidelity(d, v, u).unwrap(),
            ),
            (
                average_gate_infidelity(d, u, v).unwrap(),
                average_gate_infidelity(d, v, u).unwrap(),
            ),
        ];
        for (left, right) in checks {
            assert!(
                common::within((left.to_f64() - right.to_f64()).abs(), lim),
                "d={d} left={left} right={right}"
            );
        }
    }
}

#[test]
fn fidelity_is_symmetric() {
    symmetric::<f64>();
    symmetric::<f32>();
}

/// Route P: `F_avg + infidelity` is within `64 eps` of 1.
fn sums_to_one<T: Float>() {
    let lim = ticks::<T>(64.0);
    for pair in pairs::<T>() {
        let avg = average_gate_fidelity(pair.d, &pair.u, &pair.v).unwrap();
        let inf = average_gate_infidelity(pair.d, &pair.u, &pair.v).unwrap();
        assert!(
            common::within(((avg + inf).to_f64() - 1.0).abs(), lim),
            "d={} average={avg} infidelity={inf}",
            pair.d
        );
    }
}

#[test]
fn average_fidelity_and_infidelity_sum_to_one() {
    sums_to_one::<f64>();
    sums_to_one::<f32>();
}

/// Route P: `0 <= F_pro <= F_avg <= 1`.
fn ordered<T: Float>() {
    for pair in pairs::<T>() {
        let pro = process_fidelity(pair.d, &pair.u, &pair.v).unwrap().to_f64();
        let avg = average_gate_fidelity(pair.d, &pair.u, &pair.v)
            .unwrap()
            .to_f64();
        assert!(pro >= 0.0, "d={} process={pro}", pair.d);
        assert!(pro <= avg, "d={} process={pro} average={avg}", pair.d);
        assert!(avg <= 1.0, "d={} average={avg}", pair.d);
    }
}

#[test]
fn fidelities_are_ordered() {
    ordered::<f64>();
    ordered::<f32>();
}

/// Route P: infidelity of `I` and `Rz(t)` matches `(2/3) sin(t/2)^2` within `64 eps` relative.
fn rz_closed_form<T: Float>(t: T) {
    let u = eye::<T>(2);
    let v = row_major(&rz(t).unwrap());
    let got = average_gate_infidelity(2, &u, &v).unwrap();
    let s = (t * T::HALF).sin();
    let want = (T::TWO / T::from_f64(3.0)) * (s * s);
    let err = (got.to_f64() - want.to_f64()).abs();
    let lim = ticks::<T>(64.0) * want.to_f64().abs();
    assert!(
        common::within(err, lim),
        "t={t} got={got} want={want} err={err} bound={lim}"
    );
}

#[test]
fn rz_infidelity_matches_closed_form() {
    rz_closed_form(1e-6_f64);
    rz_closed_form(0.5_f64);
    rz_closed_form(<f32 as Float>::from_f64(1e-6));
    rz_closed_form(<f32 as Float>::from_f64(0.5));
}

fn expect_invalid<T: Float>(got: Result<T, Error>, name: &str) {
    match got {
        Err(Error::InvalidInput { name: got_name, .. }) => assert_eq!(got_name, name),
        other => panic!("expected InvalidInput {name}, got {other:?}"),
    }
}

/// Route P: `d = 0` is `InvalidInput` `"d"`; a NaN entry is `"u"` or `"v"`.
fn rejects<T: Float>() {
    let id = eye::<T>(2);
    let mut bad_u = id.clone();
    bad_u[0] = Complex::new(T::NAN, T::ZERO);
    let mut bad_v = id.clone();
    bad_v[1] = Complex::new(T::ZERO, T::NAN);
    for (d, u, v, name) in [
        (0, id.clone(), id.clone(), "d"),
        (2, bad_u.clone(), id.clone(), "u"),
        (2, id.clone(), bad_v.clone(), "v"),
    ] {
        expect_invalid(process_fidelity(d, &u, &v), name);
        expect_invalid(average_gate_fidelity(d, &u, &v), name);
        expect_invalid(average_gate_infidelity(d, &u, &v), name);
    }
}

#[test]
fn bad_inputs_are_rejected() {
    rejects::<f64>();
    rejects::<f32>();
}

fn down(z: &[Complex<f64>]) -> Vec<Complex<f32>> {
    z.iter()
        .map(|c| {
            let re: f32 = Float::from_f64(c.re);
            let im: f32 = Float::from_f64(c.im);
            Complex::new(re, im)
        })
        .collect()
}

/// Route P: an `f32` value agrees with the `f64` value within `256 eps` of `f32`.
#[test]
fn f32_matches_f64() {
    let lim = 256.0 * <f32 as Float>::EPSILON.to_f64();
    for pair in pairs::<f64>() {
        let u32 = down(&pair.u);
        let v32 = down(&pair.v);
        let wide = [
            process_fidelity(pair.d, &pair.u, &pair.v).unwrap(),
            average_gate_fidelity(pair.d, &pair.u, &pair.v).unwrap(),
            average_gate_infidelity(pair.d, &pair.u, &pair.v).unwrap(),
        ];
        let narrow = [
            process_fidelity(pair.d, &u32, &v32).unwrap().to_f64(),
            average_gate_fidelity(pair.d, &u32, &v32).unwrap().to_f64(),
            average_gate_infidelity(pair.d, &u32, &v32)
                .unwrap()
                .to_f64(),
        ];
        for (a, b) in wide.into_iter().zip(narrow) {
            assert!(
                common::within((a - b).abs(), lim),
                "d={} f64={a} f32={b} bound={lim}",
                pair.d
            );
        }
    }
}

/// Independent wider evaluation of the residual definition on the supplied f32
/// entries. This reference does not call any fidelity or distance implementation.
fn residual_reference(d: usize, u: &[Complex<f32>], v: &[Complex<f32>]) -> f64 {
    let widen = |z: &Complex<f32>| Complex::new(f64::from(z.re), f64::from(z.im));
    let u: Vec<_> = u.iter().map(widen).collect();
    let v: Vec<_> = v.iter().map(widen).collect();
    let t = u
        .iter()
        .zip(&v)
        .fold(Complex::zero(), |s, (x, y)| s + x.conj() * *y);
    let a = t.abs();
    let w = t.conj().scale(1.0 / a);
    let d2: f64 = u
        .iter()
        .zip(&v)
        .map(|(x, y)| (*x - w * *y).norm_sqr())
        .sum();
    let n = f64::from(u32::try_from(d).unwrap());
    0.5 * d2 * (n + a) / (n * (n + 1.0))
}

/// Given rounded near-equal gates at several global phases and dimensions, when
/// infidelity is evaluated in either order, then its relative error remains small.
#[test]
fn near_equal_f32_phase_and_dimension_edges() {
    for d in [1, 2, 4, 16] {
        for phase in [0.0, 0.7, 1.5, 3.0] {
            for angle in [1e-6, 1e-4, 1e-3] {
                let mut u = eye::<f32>(d);
                let mut v = eye::<f32>(d);
                for i in 0..d {
                    // Alternating phases give a nonzero relative displacement;
                    // the one-dimensional case also exercises a radial residual.
                    let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
                    u[i * d + i] = Complex::cis(0.3);
                    v[i * d + i] = Complex::cis(0.3 + phase + sign * angle);
                    if d == 1 {
                        v[i * d + i] = v[i * d + i].scale(1.0 + 4.0 * f32::EPSILON);
                    }
                }
                let want = residual_reference(d, &u, &v);
                for (x, y) in [(&u, &v), (&v, &u)] {
                    let got = f64::from(average_gate_infidelity(d, x, y).unwrap());
                    let bound = 64.0 * f64::from(f32::EPSILON) * want;
                    assert!(
                        common::within((got - want).abs(), bound),
                        "d={d} phase={phase} angle={angle}: {got:e} vs {want:e}, bound {bound:e}"
                    );
                }
            }
        }
    }
}
