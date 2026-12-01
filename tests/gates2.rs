//! Tests of the two-qubit parametric gates (0.2): the replay of tests/data/gates2.tsv and its
//! f32 twin with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_unitary::gates::{canonical_gate, controlled, cphase, fsim, rxx, ryy, rzz};
use ricemath_unitary::{Complex, Error, Float, Mat4};

const DATA_F64: &str = include_str!("data/gates2.tsv");
const DATA_F32: &str = include_str!("data/gates2_f32.tsv");

type Row = Vec<String>;

/// The rows of one data file (comment lines dropped) with the column names.
fn parse(text: &str) -> (Vec<String>, Vec<Row>) {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let cols: Vec<String> = lines
        .next()
        .unwrap()
        .split('\t')
        .map(str::to_string)
        .collect();
    let rows = lines
        .map(|l| {
            let f: Vec<String> = l.split('\t').map(str::to_string).collect();
            assert_eq!(f.len(), cols.len(), "bad row {l:?}");
            f
        })
        .collect();
    (cols, rows)
}

/// The route O and X rules of the header: `max |y - o| <= k eps scale`; with an `x`,
/// `max |y - x| <= k eps scale + max |x - o|`. Returns (rows, error rows).
fn replay<T: Float, F: Fn(&[T]) -> Result<Vec<T>, Error>>(function: &str, f: F) -> (usize, usize) {
    let text = if T::MANTISSA_DIGITS == 53 {
        DATA_F64
    } else {
        DATA_F32
    };
    let (cols, rows) = parse(text);
    let col = |n: &str| cols.iter().position(|c| c == n).unwrap();
    let (cf, ca, ce, co, cs, ck, cx) = (
        col("function"),
        col("args"),
        col("error"),
        col("o"),
        col("scale"),
        col("k"),
        col("x"),
    );
    let (mut n, mut errors) = (0, 0);
    let mut failures = Vec::new();
    for r in rows.iter().filter(|r| r[cf] == function) {
        n += 1;
        let got = f(&common::args::<T>(&r[ca]));
        if r[ce] != "-" {
            errors += 1;
            let want = r[ce].strip_prefix("InvalidInput:").unwrap();
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == want) {
                failures.push(format!("{function} {}: want {}", r[ca], r[ce]));
            }
            continue;
        }
        let y: Vec<f64> = match got {
            Ok(v) => v.iter().map(|v| v.to_f64()).collect(),
            Err(e) => {
                failures.push(format!("{function} {}: error {e:?}", r[ca]));
                continue;
            }
        };
        let o = common::nums(&r[co]);
        let bound = common::num(&r[ck]) * common::eps::<T>() * common::num(&r[cs]);
        let diff = |a: &[f64], b: &[f64]| {
            assert_eq!(a.len(), b.len());
            a.iter()
                .zip(b)
                .fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()))
        };
        if !common::within(diff(&y, &o), bound) {
            failures.push(format!("{function} {}: route O {:e}", r[ca], diff(&y, &o)));
        }
        if r[cx] != "-" {
            let x = common::nums(&r[cx]);
            if !common::within(diff(&y, &x), bound + diff(&x, &o)) {
                failures.push(format!("{function} {}: route X {:e}", r[ca], diff(&y, &x)));
            }
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:#?}");
    (n, errors)
}

fn replay_all<T: Float>() {
    let fl4 = |m: Result<Mat4<T>, Error>| m.map(|m| common::flat4(&m));
    let rows = [
        replay::<T, _>("rxx", |a| fl4(rxx(a[0]))),
        replay::<T, _>("ryy", |a| fl4(ryy(a[0]))),
        replay::<T, _>("rzz", |a| fl4(rzz(a[0]))),
        replay::<T, _>("cphase", |a| fl4(cphase(a[0]))),
        replay::<T, _>("fsim", |a| fl4(fsim(a[0], a[1]))),
        replay::<T, _>("controlled", |a| fl4(controlled(&common::m2(a)))),
    ];
    for (name, (n, e)) in ["rxx", "ryy", "rzz", "cphase", "fsim", "controlled"]
        .iter()
        .zip(rows)
    {
        assert!(n >= 5 && e >= 1, "{name}: {n} rows, {e} error rows");
    }
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

const BOUND: f64 = 16.0 * f64::EPSILON;

/// Route P: `Rxx(t) = Can(-t/2, 0, 0)`, `Ryy(t) = Can(0, -t/2, 0)`, `Rzz(t) = Can(0, 0, -t/2)`.
#[test]
fn rotations_equal_canonical_gates() {
    for t in [0.0_f64, 0.3, -1.7, 3.0, 100.0] {
        let h = -t / 2.0;
        assert!(common::max_diff4(&rxx(t).unwrap(), &canonical_gate(h, 0.0, 0.0).unwrap()) < BOUND);
        assert!(common::max_diff4(&ryy(t).unwrap(), &canonical_gate(0.0, h, 0.0).unwrap()) < BOUND);
        assert!(common::max_diff4(&rzz(t).unwrap(), &canonical_gate(0.0, 0.0, h).unwrap()) < BOUND);
    }
}

/// Route P: `Rzz(a) Rzz(b) = Rzz(a + b)`.
#[test]
fn rzz_adds_angles() {
    for (a, b) in [(0.3_f64, 0.9), (-1.0, 2.5), (1e-7, 3.0)] {
        let p = common::mul4(&rzz(a).unwrap(), &rzz(b).unwrap());
        assert!(common::max_diff4(&p, &rzz(a + b).unwrap()) < BOUND);
    }
}

/// Route P: `controlled(X)` is CNOT; `fsim(-pi/2, 0)` is iSWAP; `cphase(pi)` is CZ.
#[test]
fn named_gates() {
    let (z, o, i) = (
        Complex::<f64>::zero(),
        Complex::one(),
        Complex::new(0.0, 1.0),
    );
    let x = [[z, o], [o, z]];
    let cnot = [[o, z, z, z], [z, o, z, z], [z, z, z, o], [z, z, o, z]];
    assert!(common::max_diff4(&controlled(&x).unwrap(), &cnot) < BOUND);
    let iswap = [[o, z, z, z], [z, z, i, z], [z, i, z, z], [z, z, z, o]];
    let got = fsim(-core::f64::consts::FRAC_PI_2, 0.0).unwrap();
    assert!(common::max_diff4(&got, &iswap) < BOUND);
    let cz = [[o, z, z, z], [z, o, z, z], [z, z, o, z], [z, z, z, -o]];
    assert!(common::max_diff4(&cphase(core::f64::consts::PI).unwrap(), &cz) < BOUND);
}

/// Route P: the defect of each result is at most 16 eps.
#[test]
fn results_are_unitary() {
    for t in [0.0_f64, 1e-7, 0.3, -3.0, 1e3] {
        let u = [
            rxx(t).unwrap(),
            ryy(t).unwrap(),
            rzz(t).unwrap(),
            cphase(t).unwrap(),
        ];
        for m in u
            .iter()
            .chain([&fsim(t, 0.7).unwrap(), &fsim(0.2, t).unwrap()])
        {
            assert!(common::defect4(m) <= BOUND, "t = {t}");
        }
    }
    let u = [
        [Complex::cis(0.4_f64), Complex::zero()],
        [Complex::zero(), Complex::cis(-1.0)],
    ];
    assert!(common::defect4(&controlled(&u).unwrap()) <= BOUND);
}

/// Error rows: angles by name, a non-unitary operator as `u`.
#[test]
fn invalid_inputs_by_name() {
    let bad = |e: Result<Mat4<f64>, Error>, n: &str| {
        assert!(matches!(e, Err(Error::InvalidInput { name, .. }) if name == n));
    };
    bad(rxx(f64::NAN), "theta");
    bad(ryy(f64::INFINITY), "theta");
    bad(rzz(f64::NEG_INFINITY), "theta");
    bad(cphase(f64::NAN), "phi");
    bad(fsim(f64::NAN, 0.0), "theta");
    bad(fsim(0.0, f64::INFINITY), "phi");
    let two = Complex::real(2.0);
    bad(
        controlled(&[[two, Complex::zero()], [Complex::zero(), two]]),
        "u",
    );
}
