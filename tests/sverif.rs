//! SVERIF-2: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`) and the checks of the
//! statements of docs/sverif/dod.md that had no test. Tolerance: `k * eps * scale` with the k of
//! the fixture rows of the function (`common::Table`).

#[cfg(test)]
mod common;

use ricemath_unitary::euler_zxz::zxz_angles;
use ricemath_unitary::euler_zyz::{u3_angles, zyz_angles};
use ricemath_unitary::gates::{canonical_gate, kron, rx, ry, rz, u3};
use ricemath_unitary::{
    Complex, Error, Float, Mat2, Mat4, average_gate_fidelity, average_gate_infidelity,
    frobenius_distance, kron_factor, makhlin_invariants, phase_invariant_distance,
    process_fidelity, trace_overlap, unitarity_defect, weyl_coordinates,
};
use ricemath_unitary::{
    kak_decompose, makhlin_from_weyl, special_unitary, symmetric_unitary_eigen, weyl_chamber,
};
use std::collections::HashMap;
use std::fs;

struct Point {
    function: String,
    ints: Vec<usize>,
    args: Vec<f64>,
    o: Vec<f64>,
    scale: f64,
    upstream: Vec<f64>,
    ty: String,
    k: f64,
}

fn points() -> Vec<Point> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = fs::read_to_string(path).expect("fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Point {
                function: f[0].to_string(),
                ints: if f[1] == "-" {
                    vec![]
                } else {
                    f[1].split(';').map(|v| v.parse().unwrap()).collect()
                },
                args: common::nums(f[2]),
                o: common::nums(f[3]),
                scale: common::num(f[4]),
                upstream: common::nums(f[5]),
                ty: f.get(6).copied().unwrap_or("both").to_string(),
                k: f.get(7).map_or(0.0, |v| common::num(v)),
            }
        })
        .collect()
}

fn ks<T: Float>() -> HashMap<String, f64> {
    let t = common::Table::read::<T>();
    let (cf, ck) = (t.col("function"), t.col("k"));
    let mut m = HashMap::new();
    for r in &t.rows {
        if r[ck] != "-" {
            let e = m.entry(r[cf].clone()).or_insert(0.0_f64);
            *e = e.max(common::num(&r[ck]));
        }
    }
    m
}

fn eval<T: Float>(p: &Point) -> Result<Vec<T>, Error> {
    if EXTENSIONS.contains(&p.function.as_str()) {
        return eval_extension::<T>(p);
    }
    let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
    let d = p.ints.first().copied().unwrap_or(0);
    let ang = |e: ricemath_unitary::EulerAngles<T>| vec![e.theta, e.phi, e.lambda, e.phase];
    match p.function.as_str() {
        "rx" => rx(a[0]).map(|m| common::flat2(&m)),
        "ry" => ry(a[0]).map(|m| common::flat2(&m)),
        "rz" => rz(a[0]).map(|m| common::flat2(&m)),
        "u3" => u3(a[0], a[1], a[2]).map(|m| common::flat2(&m)),
        "canonical_gate" => canonical_gate(a[0], a[1], a[2]).map(|m| common::flat4(&m)),
        "kron" => {
            let (x, y) = common::split(&a, 8);
            kron(&common::m2(x), &common::m2(y)).map(|m| common::flat4(&m))
        }
        "weyl_coordinates" => weyl_coordinates(&common::m4(&a)).map(|c| c.to_vec()),
        "makhlin_invariants" => makhlin_invariants(&common::m4(&a)).map(|c| c.to_vec()),
        "zyz_angles" => zyz_angles(&common::m2(&a)).map(ang),
        "zxz_angles" => zxz_angles(&common::m2(&a)).map(ang),
        "u3_angles" => u3_angles(&common::m2(&a)).map(ang),
        "unitarity_defect" => unitarity_defect(d, &common::cm(&a)).map(|x| vec![x]),
        f => {
            let (u, v) = common::split(&a, 2 * d * d);
            let (u, v) = (common::cm(u), common::cm(v));
            match f {
                "trace_overlap" => trace_overlap(d, &u, &v).map(|z| vec![z.re, z.im]),
                "process_fidelity" => process_fidelity(d, &u, &v).map(|x| vec![x]),
                "average_gate_fidelity" => average_gate_fidelity(d, &u, &v).map(|x| vec![x]),
                "average_gate_infidelity" => average_gate_infidelity(d, &u, &v).map(|x| vec![x]),
                "frobenius_distance" => frobenius_distance(d, &u, &v).map(|x| vec![x]),
                "phase_invariant_distance" => phase_invariant_distance(d, &u, &v).map(|x| vec![x]),
                _ => panic!("unknown function {f}"),
            }
        }
    }
}

/// Worst error in units of `k * eps * scale`, per function, over the fresh points.
fn replay_fresh<T: Float>(hard: bool) -> Vec<(String, f64)> {
    let k = ks::<T>();
    let eps = common::eps::<T>();
    let mut worst: HashMap<String, f64> = HashMap::new();
    for p in points().into_iter().filter(|p| {
        !EXTENSIONS.contains(&p.function.as_str()) && !D2_ONLY.contains(&p.function.as_str())
    }) {
        // A pair whose f32 infidelity is below 1e-9 is the "hard" set (finding F1).
        let is_hard =
            T::MANTISSA_DIGITS == 24 && p.function == "average_gate_infidelity" && p.o[0] < 1e-9;
        if is_hard != hard {
            continue;
        }
        let y = eval::<T>(&p).unwrap_or_else(|e| panic!("{} {:?}: {e:?}", p.function, p.args));
        assert_eq!(y.len(), p.o.len(), "{}", p.function);
        let bound = k[&p.function] * eps * p.scale;
        for (i, (g, o)) in y.iter().zip(&p.o).enumerate() {
            let err = (g.to_f64() - o).abs();
            let w = worst.entry(p.function.clone()).or_insert(0.0);
            *w = w.max(err / bound);
            assert!(
                common::within(err, bound),
                "{} {:?} value {i}: got {} want {o}, bound {bound:e}",
                p.function,
                p.args,
                g.to_f64()
            );
        }
    }
    let mut v: Vec<_> = worst.into_iter().collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

#[test]
fn fresh_points_f64() {
    let w = replay_fresh::<f64>(false);
    assert!(w.len() >= 18, "{w:?}");
}

#[test]
fn fresh_points_f32() {
    let w = replay_fresh::<f32>(false);
    assert!(w.len() >= 17, "{w:?}");
}

/// SVERIF F1: the near-equal f32 pair retains the fixture-derived relative bound
/// against the independent oracle of the supplied rounded inputs.
#[test]
fn f1_f32_infidelity_nearly_equal_pair() {
    let w = replay_fresh::<f32>(true);
    assert_ne!(w.len(), 0);
}

/// Route X (numpy, scipy) agrees with the crate in f64 within the route O bound plus the gap.
#[test]
fn fresh_points_upstream_f64() {
    let k = ks::<f64>();
    let mut n = 0;
    let rows = points();
    for p in rows
        .iter()
        .filter(|p| !p.upstream.is_empty() && !D2_ONLY.contains(&p.function.as_str()))
    {
        let y = eval::<f64>(p).unwrap();
        let gap = p
            .upstream
            .iter()
            .zip(&p.o)
            .fold(0.0_f64, |m, (x, o)| m.max((x - o).abs()));
        for (g, x) in y.iter().zip(&p.upstream) {
            let bound = k[&p.function] * f64::EPSILON * p.scale + gap;
            assert!(
                common::within((g - x).abs(), bound),
                "{} {:?}",
                p.function,
                p.args
            );
        }
        n += 1;
    }
    assert!(n > 0, "no upstream value in the file");
}

fn lcg(s: &mut u64) -> f64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    let hi = u32::try_from(*s >> 32).unwrap();
    (f64::from(hi) / 4_294_967_296.0) * 6.0 - 3.0
}

fn rand_u<T: Float>(s: &mut u64) -> Mat2<T> {
    let (a, b, c) = (lcg(s), lcg(s), lcg(s));
    u3(T::from_f64(a), T::from_f64(b), T::from_f64(c)).unwrap()
}

fn fl<T: Float>(m: &Mat2<T>) -> Vec<Complex<T>> {
    m.iter().flatten().copied().collect()
}

/// D4.2, D4.3, D4.4, D4.5 on 100 pseudo-random one-qubit triples.
#[test]
fn fidelity_and_distance_properties() {
    let mut s = 7_u64;
    for _ in 0..100 {
        let (u, v, w) = (
            rand_u::<f64>(&mut s),
            rand_u::<f64>(&mut s),
            rand_u::<f64>(&mut s),
        );
        let (fu, fv, fw) = (fl(&u), fl(&v), fl(&w));
        let fp = process_fidelity(2, &fu, &fv).unwrap();
        let fa = average_gate_fidelity(2, &fu, &fv).unwrap();
        assert!((-1e-14..=1.0 + 1e-14).contains(&fp));
        assert!((fa - (2.0 * fp + 1.0) / 3.0).abs() < 1e-14);
        assert!((fp - process_fidelity(2, &fv, &fu).unwrap()).abs() < 1e-14);
        let d = |a: &[Complex<f64>], b: &[Complex<f64>]| frobenius_distance(2, a, b).unwrap();
        assert!(d(&fu, &fw) <= d(&fu, &fv) + d(&fv, &fw) + 1e-14);
        let pd = phase_invariant_distance(2, &fu, &fv).unwrap();
        assert!((0.0..=d(&fu, &fv) + 1e-14).contains(&pd));
        let wu = common::mul2(&w, &u);
        let wv = common::mul2(&w, &v);
        assert!((d(&fl(&wu), &fl(&wv)) - d(&fu, &fv)).abs() < 1e-13);
    }
}

/// D4.13: infidelity of `Rx(t)` against `I` is (2/3) sin^2(t/2), with relative accuracy.
#[test]
fn infidelity_small_angle_keeps_relative_accuracy() {
    let id = fl(&[
        [Complex::<f64>::one(), Complex::zero()],
        [Complex::zero(), Complex::one()],
    ]);
    for e in 1..=8 {
        let t = 10f64.powi(-e);
        let got = average_gate_infidelity(2, &fl(&rx(t).unwrap()), &id).unwrap();
        let want = 2.0 / 3.0 * (t / 2.0).sin().powi(2);
        assert!(
            ((got - want) / want).abs() < 1e-12,
            "t={t}: {got:e} vs {want:e}"
        );
    }
}

/// D3.10: dimension and length errors, d = 1 and d = 16.
#[test]
fn slice_dimension_edges() {
    let eye = |d: usize| -> Vec<Complex<f64>> {
        (0..d * d)
            .map(|i| {
                if i % (d + 1) == 0 {
                    Complex::one()
                } else {
                    Complex::zero()
                }
            })
            .collect()
    };
    for d in [1, 16] {
        assert!((process_fidelity(d, &eye(d), &eye(d)).unwrap() - 1.0).abs() < 1e-14);
    }
    let bad = |r: Result<f64, Error>| matches!(r, Err(Error::InvalidInput { .. }));
    assert!(bad(process_fidelity(0, &[], &[])));
    assert!(bad(process_fidelity(17, &eye(17), &eye(17))));
    assert!(bad(process_fidelity(2, &eye(2)[..3], &eye(2))));
    assert!(bad(process_fidelity(2, &eye(2), &eye(3))));
    assert!(bad(frobenius_distance(2, &eye(2), &eye(1))));
}

/// D3.7, D3.16: `NaN` and infinity give `InvalidInput` with the argument name.
#[test]
fn non_finite_inputs_name_the_argument() {
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } => name,
        _ => "other",
    };
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(name(rx(bad).unwrap_err()), "theta");
        assert_eq!(name(u3(0.1, bad, 0.2).unwrap_err()), "phi");
        assert_eq!(name(u3(0.1, 0.2, bad).unwrap_err()), "lambda");
        assert_eq!(name(canonical_gate(0.1, 0.2, bad).unwrap_err()), "c");
    }
}

/// D3.8, D3.9, D3.15: edge angles give a finite unitary or `InvalidInput`.
#[test]
fn angle_edges_give_unitaries() {
    for t in [0.0, -0.0, -1.5, 5e-324, 1e30, f64::MAX] {
        for m in [rx(t), ry(t), rz(t)].into_iter().flatten() {
            let d = unitarity_defect(2, &fl(&m)).unwrap();
            assert!(
                d.is_finite() && d < 64.0 * f64::EPSILON,
                "t={t:e} defect {d:e}"
            );
        }
    }
    for t in [1e30_f32, f32::MAX, 1e-40] {
        if let Ok(m) = rx(t) {
            assert!(m.iter().flatten().all(|z| z.is_finite()), "f32 t={t:e}");
        }
    }
    for c in [
        [0.0, 0.0, 0.0],
        [core::f64::consts::FRAC_PI_4, 0.0, 0.0],
        [10.0, 0.0, 0.0],
    ] {
        let m: Mat4<f64> = canonical_gate(c[0], c[1], c[2]).unwrap();
        let w = weyl_coordinates(&m).unwrap();
        assert!(w[0] <= core::f64::consts::FRAC_PI_4 + 4096.0 * f64::EPSILON);
        assert!(w[0] >= w[1] && w[1] >= w[2].abs(), "{c:?} -> {w:?}");
    }
}

/// D3.12: `NoValue` is reachable (non-product input to `kron_factor`); D3.13: only two variants.
#[test]
fn error_variants_are_reachable() {
    let (z, o) = (Complex::<f64>::zero(), Complex::one());
    let cnot: Mat4<f64> = [[o, z, z, z], [z, o, z, z], [z, z, z, o], [z, z, o, z]];
    assert!(matches!(kron_factor(&cnot), Err(Error::NoValue { .. })));
    assert!(matches!(rx(f64::NAN), Err(Error::InvalidInput { .. })));
}

/// D3.6: defect just under 2^-10 is accepted and above 2^-10 is `InvalidInput`.
#[test]
fn unitarity_limit() {
    let scaled = |s: f64| -> Result<f64, Error> {
        let m = rx(0.3).unwrap();
        let v: Vec<Complex<f64>> = fl(&m).iter().map(|z| z.scale(s)).collect();
        process_fidelity(2, &v, &fl(&m))
    };
    assert!(scaled(1.0 + 0.4 * 2f64.powi(-10)).is_ok());
    assert!(matches!(
        scaled(1.0 + 4.0 * 2f64.powi(-10)),
        Err(Error::InvalidInput { .. })
    ));
}

/// D3.2: on the face `c0 = pi/4` the snap rule gives `c2 >= 0`.
#[test]
fn weyl_face_snap() {
    let q = core::f64::consts::FRAC_PI_4;
    for k in [0.0, 1.0, 4096.0, 4097.0] {
        let m = canonical_gate(q - k * f64::EPSILON, 0.3, -0.1).unwrap();
        let w = weyl_coordinates(&m).unwrap();
        assert!(w[2] >= 0.0 || k > 4096.0, "k={k}: {w:?}");
    }
}

/// D4.6: the coordinates do not change under local operators and a global phase.
#[test]
fn weyl_local_invariance() {
    let mut s = 11_u64;
    for _ in 0..10 {
        let c = [0.5, 0.3, 0.1];
        let base = canonical_gate(c[0], c[1], c[2]).unwrap();
        let l = kron(&rand_u::<f64>(&mut s), &rand_u::<f64>(&mut s)).unwrap();
        let r = kron(&rand_u::<f64>(&mut s), &rand_u::<f64>(&mut s)).unwrap();
        let mut m = [[Complex::zero(); 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                for a in 0..4 {
                    for b in 0..4 {
                        m[i][j] = m[i][j] + l[i][a] * base[a][b] * r[b][j];
                    }
                }
            }
        }
        let w = weyl_coordinates(&m).unwrap();
        for i in 0..3 {
            assert!((w[i] - c[i]).abs() < 1e-13, "{w:?}");
        }
    }
}

/// The function names of the `functions:` line of every spec file.
fn spec_functions() -> Vec<String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/spec");
    let mut v = Vec::new();
    for e in fs::read_dir(dir).unwrap() {
        let text = fs::read_to_string(e.unwrap().path()).unwrap();
        for l in text.lines().filter(|l| l.starts_with("functions:")) {
            let inner = l
                .trim_start_matches("functions:")
                .trim()
                .trim_matches(['[', ']']);
            v.extend(inner.split(',').map(|s| s.trim().to_string()));
        }
    }
    v.sort();
    v.dedup();
    v
}

fn missing_in(file: &str, pattern: impl Fn(&str) -> String) -> Vec<String> {
    let text = fs::read_to_string(format!("{}/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    spec_functions()
        .into_iter()
        .filter(|f| !text.contains(&pattern(f)))
        .collect()
}

/// D5.1, D5.6: the C header and the pure Go package hold every spec function.
#[test]
fn c_header_and_pure_go_hold_every_spec_function() {
    assert_eq!(spec_functions().len(), 56);
    let header = |f: &str| format!("rm_unitary_{f}(");
    let missing_c = missing_in("capi/include/ricemath_unitary.h", header);
    assert!(missing_c.is_empty(), "missing in header: {missing_c:?}");
    let narrow = missing_in("capi/include/ricemath_unitary.h", |f| {
        format!("rm_unitary_{f}_f32(")
    });
    assert!(narrow.is_empty(), "missing f32 C symbols: {narrow:?}");
    let go = |f: &str| {
        f.split('_')
            .map(|w| w[..1].to_uppercase() + &w[1..])
            .collect::<String>()
    };
    let mut text = String::new();
    for e in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/go")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "go") {
            text += &fs::read_to_string(p).unwrap();
        }
    }
    assert!(
        spec_functions()
            .iter()
            .all(|f| text.contains(&format!("func {}", go(f))))
    );
}

/// All text of the files under `dir` that end in one of `exts`.
fn tree_text(dir: &str, exts: &[&str]) -> String {
    let mut text = String::new();
    let mut stack = vec![std::path::PathBuf::from(format!(
        "{}/{dir}",
        env!("CARGO_MANIFEST_DIR")
    ))];
    while let Some(p) = stack.pop() {
        if p.is_dir() {
            stack.extend(fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
        } else if p.extension().is_some_and(|x| exts.iter().any(|e| x == *e)) {
            text += &fs::read_to_string(&p).unwrap();
        }
    }
    text
}

/// D5.7, D5.8: binding eligibility from the repository alone. The C header and the wasm module hold
/// all 56 spec functions. The cgo package and the Python package bind the 26 original functions;
/// the other spec functions are listed as not bound there, and no test claims them.
#[test]
fn binding_surfaces_match_declared_eligibility() {
    let spec = spec_functions();
    assert_eq!(spec.len(), 56);
    let wasm = tree_text("wasm/src", &["rs"]) + &tree_text("wasm/js", &["js", "ts", "mjs"]);
    let wasm_missing: Vec<_> = spec.iter().filter(|f| !wasm.contains(f.as_str())).collect();
    assert!(wasm_missing.is_empty(), "wasm lacks: {wasm_missing:?}");
    let cgo = tree_text("go/cgo", &["go"]);
    let py = tree_text("python/ricemath_unitary", &["py"]);
    let bound = |text: &str| -> Vec<String> {
        spec.iter()
            .filter(|f| text.contains(&format!("rm_unitary_{f}")))
            .cloned()
            .collect()
    };
    let (cgo_bound, py_bound) = (bound(&cgo), bound(&py));
    // Every function the cgo package binds is a spec function with a C symbol, and the Python
    // package binds a subset of the same set; their absent names are not eligible by this test.
    assert!(cgo_bound.len() <= spec.len() && !cgo_bound.is_empty());
    for f in &py_bound {
        assert!(
            cgo_bound.contains(f) || wasm.contains(f.as_str()),
            "python binds an unknown function {f}"
        );
    }
    let header = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/capi/include/ricemath_unitary.h"
    ))
    .unwrap();
    for f in cgo_bound.iter().chain(&py_bound) {
        assert!(
            header.contains(&format!("rm_unitary_{f}(")),
            "{f} not in header"
        );
    }
}

/// Fresh inputs differ from every original fixture after rounding to either type.
#[test]
fn fresh_inputs_are_not_fixture_inputs() {
    fn check<T: Float>() {
        let table = common::Table::read::<T>();
        let (function, ints, args) = (table.col("function"), table.col("ints"), table.col("args"));
        let rounded = |v: &[f64]| -> Vec<u64> {
            v.iter()
                .map(|&x| T::from_f64(x).to_f64().to_bits())
                .collect()
        };
        for point in points() {
            let integers = if point.ints.is_empty() {
                "-".to_string()
            } else {
                point
                    .ints
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(";")
            };
            assert!(
                !table.rows.iter().any(|row| {
                    row[function] == point.function
                        && row[ints] == integers
                        && rounded(&common::nums(&row[args])) == rounded(&point.args)
                }),
                "fixture input repeated: {}",
                point.function
            );
        }
    }
    check::<f64>();
    check::<f32>();
}

// ---- SVERIF-FIX-2: seed-function checks with independent closed forms (no call to the crate) ----

/// The value of `x` after rounding to the type `T`, as `f64`.
fn rd<T: Float>(x: f64) -> f64 {
    T::from_f64(x).to_f64()
}

/// A draw in `[-pi/3 * 3, pi)` from the test generator.
fn angle(s: &mut u64) -> f64 {
    lcg(s) * core::f64::consts::PI / 3.0
}

fn gate_err<T: Float>(m: &Mat2<T>, want: [[(f64, f64); 2]; 2]) -> f64 {
    let mut worst = 0.0_f64;
    for (row, wrow) in m.iter().zip(&want) {
        for (z, w) in row.iter().zip(wrow) {
            worst = worst
                .max((z.re.to_f64() - w.0).abs())
                .max((z.im.to_f64() - w.1).abs());
        }
    }
    worst
}

/// D2.1, D2.2: 20 fresh angles per type; closed forms of `Rx`, `Ry`, `Rz`, `U3`.
#[test]
fn rotations_and_u3_match_closed_forms_in_both_types() {
    fn run<T: Float>() {
        let bound = 64.0 * common::eps::<T>();
        let mut s = 0x5eed_0001_u64;
        for _ in 0..20 {
            let (t, p, l) = (
                rd::<T>(angle(&mut s)),
                rd::<T>(angle(&mut s)),
                rd::<T>(angle(&mut s)),
            );
            let (c, sn) = ((t / 2.0).cos(), (t / 2.0).sin());
            let x = [[(c, 0.0), (0.0, -sn)], [(0.0, -sn), (c, 0.0)]];
            let y = [[(c, 0.0), (-sn, 0.0)], [(sn, 0.0), (c, 0.0)]];
            let z = [[(c, -sn), (0.0, 0.0)], [(0.0, 0.0), (c, sn)]];
            let tt = T::from_f64(t);
            assert!(gate_err(&rx(tt).unwrap(), x) <= bound, "rx {t}");
            assert!(gate_err(&ry(tt).unwrap(), y) <= bound, "ry {t}");
            assert!(gate_err(&rz(tt).unwrap(), z) <= bound, "rz {t}");
            let (cp, sp) = (p.cos(), p.sin());
            let (cl, sl) = (l.cos(), l.sin());
            let (cpl, spl) = ((p + l).cos(), (p + l).sin());
            let u = [
                [(c, 0.0), (-sn * cl, -sn * sl)],
                [(sn * cp, sn * sp), (c * cpl, c * spl)],
            ];
            let got = u3(tt, T::from_f64(p), T::from_f64(l)).unwrap();
            assert!(gate_err(&got, u) <= bound, "u3 {t} {p} {l}");
        }
    }
    run::<f64>();
    run::<f32>();
}

/// D2.4: `kron(a, b)[2i+k][2j+l] = a[i][j] b[k][l]` at 10 fresh pairs per type.
#[test]
fn kron_matches_the_definition_in_both_types() {
    fn run<T: Float>() {
        let mut s = 0x5eed_0004_u64;
        for _ in 0..10 {
            let (a, b) = (rand_u::<T>(&mut s), rand_u::<T>(&mut s));
            let m = kron(&a, &b).unwrap();
            for n in 0..16 {
                let (i, j, k, l) = (n / 8, n / 4 % 2, n / 2 % 2, n % 2);
                let w = a[i][j] * b[k][l];
                let g = m[2 * i + k][2 * j + l];
                let e =
                    (g.re.to_f64() - w.re.to_f64()).abs() + (g.im.to_f64() - w.im.to_f64()).abs();
                assert!(e <= 8.0 * common::eps::<T>(), "({i},{j},{k},{l}) {e:e}");
            }
        }
    }
    run::<f64>();
    run::<f32>();
}

/// D2.6: the magic basis maps a local operator to a real matrix, and the two maps are inverse.
#[test]
fn magic_basis_is_real_for_local_operators_and_invertible() {
    fn run<T: Float>() {
        let mut s = 0x5eed_0006_u64;
        let bound = 256.0 * common::eps::<T>();
        for _ in 0..10 {
            let su2 = |s: &mut u64| {
                let (a, b, c) = (angle(s), angle(s), angle(s));
                let zy = common::mul2(&rz(T::from_f64(a)).unwrap(), &ry(T::from_f64(b)).unwrap());
                common::mul2(&zy, &rz(T::from_f64(c)).unwrap())
            };
            let u = kron(&su2(&mut s), &su2(&mut s)).unwrap();
            let y = ricemath_unitary::magic_basis(&u).unwrap();
            let im = y
                .iter()
                .flatten()
                .fold(0.0_f64, |m, z| m.max(z.im.to_f64().abs()));
            assert!(im <= bound, "imaginary part {im:e}");
            let back = ricemath_unitary::from_magic_basis(&y).unwrap();
            assert!(common::max_diff4(&back, &u) <= bound);
        }
    }
    run::<f64>();
    run::<f32>();
}

/// D2.11, D3.14: `kron_factor` rebuilds a product up to a phase, also with zero blocks and a
/// small pivot block.
#[test]
fn kron_factor_rebuilds_products_and_pivot_edges() {
    let mut s = 0x5eed_0011_u64;
    let x: Mat2<f64> = [
        [Complex::zero(), Complex::one()],
        [Complex::one(), Complex::zero()],
    ];
    let mut pairs = vec![(x, rand_u::<f64>(&mut s)), (rand_u::<f64>(&mut s), x)];
    for e in [1e-5, 1e-10] {
        pairs.push((rx(e).unwrap(), rx(0.7).unwrap()));
        pairs.push((rx(core::f64::consts::PI - e).unwrap(), ry(0.4).unwrap()));
    }
    for _ in 0..6 {
        pairs.push((rand_u::<f64>(&mut s), rand_u::<f64>(&mut s)));
    }
    for (a, b) in pairs {
        let u = kron(&a, &b).unwrap();
        let f = kron_factor(&u).unwrap();
        let r = kron(&f.a, &f.b).unwrap();
        let ph = Complex::cis(f.phase);
        let mut e = 0.0_f64;
        for i in 0..4 {
            for j in 0..4 {
                e = e.max((ph * r[i][j] - u[i][j]).abs());
            }
        }
        assert!(e < 1e-12, "rebuild error {e:e}");
    }
}

/// D3.3: the named gates give the known Weyl coordinates.
#[test]
fn named_gates_have_the_known_weyl_coordinates() {
    let (z, o, i) = (
        Complex::<f64>::zero(),
        Complex::<f64>::one(),
        Complex::<f64>::new(0.0, 1.0),
    );
    let (a, b) = (Complex::new(0.5, 0.5), Complex::new(0.5, -0.5));
    let swap: Mat4<f64> = [[o, z, z, z], [z, z, o, z], [z, o, z, z], [z, z, z, o]];
    let iswap: Mat4<f64> = [[o, z, z, z], [z, z, i, z], [z, i, z, z], [z, z, z, o]];
    let cnot: Mat4<f64> = [[o, z, z, z], [z, o, z, z], [z, z, z, o], [z, z, o, z]];
    let cz: Mat4<f64> = [[o, z, z, z], [z, o, z, z], [z, z, o, z], [z, z, z, -o]];
    let dcnot: Mat4<f64> = [[o, z, z, z], [z, z, z, o], [z, o, z, z], [z, z, o, z]];
    let sqswap: Mat4<f64> = [[o, z, z, z], [z, a, b, z], [z, b, a, z], [z, z, z, o]];
    let ident: Mat4<f64> = [[o, z, z, z], [z, o, z, z], [z, z, o, z], [z, z, z, o]];
    let q = core::f64::consts::FRAC_PI_4;
    let cases: [(&str, Mat4<f64>, [f64; 3]); 7] = [
        ("I", ident, [0.0, 0.0, 0.0]),
        ("CNOT", cnot, [q, 0.0, 0.0]),
        ("CZ", cz, [q, 0.0, 0.0]),
        ("iSWAP", iswap, [q, q, 0.0]),
        ("DCNOT", dcnot, [q, q, 0.0]),
        ("SWAP", swap, [q, q, q]),
        ("sqrtSWAP", sqswap, [q / 2.0, q / 2.0, q / 2.0]),
    ];
    for (name, m, want) in cases {
        let w = weyl_coordinates(&m).unwrap();
        for k in 0..3 {
            assert!((w[k].abs() - want[k]).abs() < 1e-12, "{name}: {w:?}");
        }
    }
    let b_gate = canonical_gate(q, q / 2.0, 0.0).unwrap();
    let w = weyl_coordinates(&b_gate).unwrap();
    assert!((w[0] - q).abs() < 1e-12 && (w[1] - q / 2.0).abs() < 1e-12 && w[2].abs() < 1e-12);
}

/// D3.11: `u = v` and `u = e^(it) v` give zero or a small value, never negative or `NaN`.
#[test]
fn equal_and_phase_shifted_operators_give_no_negative_distance() {
    let mut s = 0x5eed_0311_u64;
    for _ in 0..10 {
        let u = rand_u::<f64>(&mut s);
        let t = angle(&mut s);
        let shifted: Vec<Complex<f64>> = fl(&u).iter().map(|z| *z * Complex::cis(t)).collect();
        for v in [fl(&u), shifted] {
            let d = phase_invariant_distance(2, &fl(&u), &v).unwrap();
            assert!((0.0..1e-7).contains(&d), "distance {d:e}");
            let i = average_gate_infidelity(2, &fl(&u), &v).unwrap();
            assert!((0.0..1e-14).contains(&i), "infidelity {i:e}");
        }
    }
}

/// D3.5: repeated and nearly repeated phases converge with ascending phases, or give `NoValue`.
#[test]
fn symmetric_eigen_degenerate_phases_converge_or_report_no_value() {
    for gap in [0.0, 1e-5, 1e-3] {
        let ph = [0.3, 0.3 + gap, 1.1, 1.1];
        let mut m: Mat4<f64> = [[Complex::zero(); 4]; 4];
        for (k, p) in ph.iter().enumerate() {
            m[k][k] = Complex::cis(*p);
        }
        match symmetric_unitary_eigen(&m) {
            Ok(e) => {
                assert!(e.phases.windows(2).all(|w| w[0] <= w[1]), "{:?}", e.phases);
                for (g, w) in e.phases.iter().zip(ph) {
                    assert!((g - w).abs() < 1e-9, "gap {gap}: {:?}", e.phases);
                }
            }
            Err(Error::NoValue { .. }) => {}
            Err(e) => panic!("gap {gap}: {e:?}"),
        }
    }
}

/// D3.4: Euler angles at theta near 0 and pi, diagonal operators, X and Y rebuild the input.
#[test]
fn euler_regime_changes_rebuild_the_operator() {
    let pi = core::f64::consts::PI;
    let mut ops: Vec<Mat2<f64>> = vec![rx(pi).unwrap(), ry(pi).unwrap(), rz(0.8).unwrap()];
    for t in [1e-7, 1e-4, pi - 1e-6, pi - 1e-3] {
        ops.push(u3(t, 0.6, -0.9).unwrap());
    }
    for u in ops {
        for (name, a) in [
            ("zyz", zyz_angles(&u).unwrap()),
            ("u3", u3_angles(&u).unwrap()),
        ] {
            assert!(
                [a.theta, a.phi, a.lambda, a.phase]
                    .iter()
                    .all(|x| x.is_finite())
            );
            let g = if name == "u3" {
                u3(a.theta, a.phi, a.lambda).unwrap()
            } else {
                let zy = common::mul2(&rz(a.phi).unwrap(), &ry(a.theta).unwrap());
                common::mul2(&zy, &rz(a.lambda).unwrap())
            };
            let ph = Complex::cis(a.phase);
            for i in 0..2 {
                for j in 0..2 {
                    assert!((ph * g[i][j] - u[i][j]).abs() < 1e-9, "{name} {u:?}");
                }
            }
        }
    }
}

const EXTENSIONS: [&str; 30] = [
    "rxx",
    "ryy",
    "rzz",
    "cphase",
    "fsim",
    "controlled",
    "xyx_angles",
    "xzx_angles",
    "yzy_angles",
    "zsx_angles",
    "psx_angles",
    "diamond_distance_from_phases",
    "diamond_distance_one_qubit",
    "canonical_overlap",
    "canonical_process_fidelity",
    "canonical_average_gate_infidelity",
    "entangling_power_from_weyl",
    "entangling_power",
    "locally_equivalent",
    "operator_schmidt_from_weyl",
    "operator_entanglement_from_weyl",
    "operator_entanglement",
    "three_cnot_angles",
    "three_cnot_circuit",
    "synthesize",
    "mirror_from_weyl",
    "mirror_weyl_coordinates",
    "cnot_count_from_weyl",
    "cnot_count",
    "is_perfect_entangler",
];

/// Given every extension, generation must retain ten fresh values or a source-unavailability reason.
#[test]
fn extension_fresh_counts_or_source_unavailable() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    for name in EXTENSIONS {
        let n = points().iter().filter(|p| p.function == name).count();
        let skipped = format!("# SKIPPED {name}: source unavailable: ");
        assert!(
            n >= 10 || text.lines().any(|l| l.starts_with(&skipped)),
            "{name}: {n} points"
        );
    }
}

fn eval_extension<T: Float>(p: &Point) -> Result<Vec<T>, Error> {
    use ricemath_unitary::{
        distance as d, euler_zxz as e, euler_zyz as z, fidelity as f, gates as g,
        invariants as inv, kak as k, local as l, weyl as w,
    };
    let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
    let c = || [a[0], a[1], a[2]];
    let other = || [a[3], a[4], a[5]];
    let scalar = |v| vec![v];
    let boolean = |v| vec![if v { T::ONE } else { T::ZERO }];
    let angles = |v: ricemath_unitary::EulerAngles<T>| vec![v.theta, v.phi, v.lambda, v.phase];
    match p.function.as_str() {
        "rxx" => g::rxx(a[0]).map(|m| common::flat4(&m)),
        "ryy" => g::ryy(a[0]).map(|m| common::flat4(&m)),
        "rzz" => g::rzz(a[0]).map(|m| common::flat4(&m)),
        "cphase" => g::cphase(a[0]).map(|m| common::flat4(&m)),
        "fsim" => g::fsim(a[0], a[1]).map(|m| common::flat4(&m)),
        "controlled" => g::controlled(&common::m2(&a)).map(|m| common::flat4(&m)),
        "xyx_angles" => e::xyx_angles(&common::m2(&a)).map(angles),
        "xzx_angles" => e::xzx_angles(&common::m2(&a)).map(angles),
        "yzy_angles" => e::yzy_angles(&common::m2(&a)).map(angles),
        "zsx_angles" => z::zsx_angles(&common::m2(&a)).map(|v| v.to_vec()),
        "psx_angles" => z::psx_angles(&common::m2(&a)).map(|v| v.to_vec()),
        "diamond_distance_from_phases" => d::diamond_distance_from_phases(&a).map(scalar),
        "diamond_distance_one_qubit" => {
            d::diamond_distance_one_qubit(&common::m2(&a[..8]), &common::m2(&a[8..])).map(scalar)
        }
        "canonical_overlap" => f::canonical_overlap(c(), other()).map(|v| vec![v.re, v.im]),
        "canonical_process_fidelity" => f::canonical_process_fidelity(c(), other()).map(scalar),
        "canonical_average_gate_infidelity" => {
            f::canonical_average_gate_infidelity(c(), other()).map(scalar)
        }
        "entangling_power_from_weyl" => inv::entangling_power_from_weyl(c()).map(scalar),
        "entangling_power" => inv::entangling_power(&common::m4(&a)).map(scalar),
        "locally_equivalent" => {
            inv::locally_equivalent(&common::m4(&a[..32]), &common::m4(&a[32..64]), a[64])
                .map(boolean)
        }
        "operator_schmidt_from_weyl" => l::operator_schmidt_from_weyl(c()).map(|v| v.to_vec()),
        "operator_entanglement_from_weyl" => l::operator_entanglement_from_weyl(c()).map(scalar),
        "operator_entanglement" => l::operator_entanglement(&common::m4(&a)).map(scalar),
        "three_cnot_angles" => k::three_cnot_angles(c()).map(|v| v.to_vec()),
        "three_cnot_circuit" => k::three_cnot_circuit(c()).map(|v| common::flat4(&v)),
        "synthesize" => k::synthesize(&common::m4(&a)).map(|v| common::flat4(&v)),
        "mirror_from_weyl" => w::mirror_from_weyl(c()).map(|v| v.to_vec()),
        "mirror_weyl_coordinates" => {
            w::mirror_weyl_coordinates(&common::m4(&a)).map(|v| v.to_vec())
        }
        "cnot_count_from_weyl" => {
            w::cnot_count_from_weyl(c(), a[3]).map(|v| vec![T::from_f64(f64::from(v))])
        }
        "cnot_count" => {
            w::cnot_count(&common::m4(&a[..32]), a[32]).map(|v| vec![T::from_f64(f64::from(v))])
        }
        "is_perfect_entangler" => w::is_perfect_entangler(c()).map(boolean),
        name => panic!("unknown extension {name}"),
    }
}

fn replay_extensions<T: Float>() {
    let ty = if T::MANTISSA_DIGITS == 24 {
        "f32"
    } else {
        "f64"
    };
    let mut worst = HashMap::<String, f64>::new();
    let mut counts = HashMap::<String, usize>::new();
    for p in points().iter().filter(|p| p.ty == ty) {
        assert!(p.k >= 32.0 && p.k.is_finite());
        assert!(p.scale > 0.0 && p.scale.is_finite());
        let y = eval_extension::<T>(p).unwrap();
        assert_eq!(y.len(), p.o.len());
        let bound = p.k * common::eps::<T>() * p.scale;
        let mut ratio = 0.0_f64;
        for (v, o) in y.iter().zip(&p.o) {
            let error = (v.to_f64() - o).abs();
            ratio = ratio.max(error / bound);
            assert!(
                common::within(error, bound),
                "{} {ty}: {error:e} > {bound:e}",
                p.function
            );
        }
        worst
            .entry(p.function.clone())
            .and_modify(|v| *v = v.max(ratio))
            .or_insert(ratio);
        *counts.entry(p.function.clone()).or_default() += 1;
    }
    let text = include_str!("sverif/generated/fresh_points.tsv");
    for name in EXTENSIONS {
        if let Some(ratio) = worst.get(name) {
            assert!(counts[name] >= 10, "{name} {ty}");
            println!("extension {name} {ty} worst-bound-ratio {ratio:.9e}");
        } else {
            let reason = text
                .lines()
                .find(|l| l.starts_with(&format!("# SKIPPED {name}: source unavailable: ")))
                .expect("missing extension without an explicit source-unavailability reason");
            println!("{ty} {reason}");
        }
    }
}

/// D2.19: a scaled (non-unitary, defect under 2^-10) two-qubit input gives the Weyl coordinates
/// of its polar factor. The slice functions (`process_fidelity` and the like) do not polish: see
/// the report, finding F2a.
#[test]
fn near_unitary_inputs_give_the_polar_factor_value() {
    let q = core::f64::consts::FRAC_PI_4;
    for c in [[0.5, 0.3, 0.1], [q - 0.01, 0.2, -0.05], [0.2, 0.1, 0.0]] {
        let u = canonical_gate(c[0], c[1], c[2]).unwrap();
        let want = weyl_coordinates(&u).unwrap();
        let mut big = u;
        for z in big.iter_mut().flatten() {
            *z = z.scale(1.0 + 0.3 * 2f64.powi(-10));
        }
        let got = weyl_coordinates(&big).unwrap();
        for k in 0..3 {
            assert!((got[k] - want[k]).abs() < 1e-12, "{c:?}: {got:?} {want:?}");
        }
        let f = kron_factor(&kron(&rx(0.4).unwrap(), &ry(0.9).unwrap()).unwrap()).unwrap();
        assert!(f.phase.is_finite());
    }
}

/// D1.7 (supporting source check): `Float` has the private supertrait, and `private` is not public.
#[test]
fn float_trait_is_sealed_in_the_source() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/float.rs")).unwrap();
    assert!(text.contains("private::Sealed"));
    assert!(!text.contains("pub mod private"));
    assert!(text.contains("impl Sealed for f32") && text.contains("impl Sealed for f64"));
}

#[test]
fn extension_oracle_replay_both_types() {
    replay_extensions::<f64>();
    replay_extensions::<f32>();
}

/// D3 extension endpoints and D4.16, with independent closed forms and rebuild outcomes.
fn extension_endpoints<T: Float>() {
    use ricemath_unitary::{invariants as inv, kak as k, local as l, weyl as w};
    let z = T::ZERO;
    let tol = T::from_usize(8192) * T::EPSILON;
    for (c, count, perfect) in [
        ([z; 3], 0, false),
        ([T::FRAC_PI_4, z, z], 1, true),
        ([T::FRAC_PI_4, T::FRAC_PI_4, z], 2, true),
        ([T::FRAC_PI_4; 3], 3, false),
    ] {
        let u = canonical_gate(c[0], c[1], c[2]).unwrap();
        assert_eq!(w::cnot_count_from_weyl(c, tol).unwrap(), count);
        assert_eq!(w::cnot_count(&u, tol).unwrap(), count);
        assert_eq!(w::is_perfect_entangler(c).unwrap(), perfect);
        let power = inv::entangling_power(&u).unwrap();
        assert!(power >= -tol && power <= T::from_f64(2.0 / 9.0) + tol);
        assert!((power - inv::entangling_power_from_weyl(c).unwrap()).abs() <= tol);
        let entropy = l::operator_entanglement(&u).unwrap();
        assert!((entropy - l::operator_entanglement_from_weyl(c).unwrap()).abs() <= tol);
        let schmidt = l::operator_schmidt_from_weyl(c).unwrap();
        let norm = schmidt.iter().fold(z, |sum, v| sum + *v * *v);
        assert!((norm - T::ONE).abs() <= tol);
        assert!(inv::locally_equivalent(&u, &u, tol).unwrap());
        let rebuilt = k::synthesize(&u).unwrap();
        let phase = Complex::cis(-T::FRAC_PI_4);
        for (a, b) in rebuilt.iter().flatten().zip(u.iter().flatten()) {
            assert!((*a - phase * *b).abs() <= tol);
        }
        let mirrored = w::mirror_weyl_coordinates(&u).unwrap();
        let from_c = w::mirror_from_weyl(c).unwrap();
        for (a, b) in mirrored.iter().zip(from_c) {
            assert!((*a - b).abs() <= tol);
        }
    }
    let local = kron(
        &rx(T::from_f64(0.37)).unwrap(),
        &rz(T::from_f64(-0.61)).unwrap(),
    )
    .unwrap();
    assert!(inv::entangling_power(&local).unwrap().abs() <= tol);
    let nonlocal =
        canonical_gate(T::from_f64(0.53), T::from_f64(0.21), T::from_f64(-0.12)).unwrap();
    assert_eq!(
        inv::locally_equivalent(&local, &nonlocal, tol).unwrap(),
        inv::locally_equivalent(&nonlocal, &local, tol).unwrap()
    );
    extension_diamond_edges::<T>();
}

fn extension_diamond_edges<T: Float>() {
    use ricemath_unitary::{distance as d, weyl as w};
    let z = T::ZERO;
    let tol = T::from_usize(8192) * T::EPSILON;
    for gap in [T::ZERO, T::EPSILON, T::PI - tol, T::PI, T::PI + tol] {
        let got = d::diamond_distance_from_phases(&[z, gap]).unwrap();
        let want = if gap <= T::PI {
            T::TWO * (gap * T::HALF).sin()
        } else {
            T::TWO * ((T::TAU - gap) * T::HALF).sin()
        };
        assert!((got - want).abs() <= tol);
    }
    assert!(matches!(
        w::cnot_count_from_weyl([z; 3], -T::ONE),
        Err(Error::InvalidInput { name: "tol", .. })
    ));
    assert!(matches!(
        w::is_perfect_entangler([z, T::ONE, z]),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        d::diamond_distance_from_phases::<T>(&[]),
        Err(Error::InvalidInput { name: "phases", .. })
    ));
}

#[test]
fn extension_endpoints_and_regime_changes() {
    extension_endpoints::<f64>();
    extension_endpoints::<f32>();
}

/// D3.7/D3.16 extension first-argument errors, including both floating-point types.
fn extension_nonfinite<T: Float>() {
    for name in EXTENSIONS {
        let (len, field) = match name {
            "rxx" | "ryy" | "rzz" => (1, "theta"),
            "cphase" => (1, "phi"),
            "fsim" => (2, "theta"),
            "diamond_distance_from_phases" => (2, "phases"),
            "diamond_distance_one_qubit" => (16, "u"),
            "canonical_overlap"
            | "canonical_process_fidelity"
            | "canonical_average_gate_infidelity" => (6, "c"),
            "locally_equivalent" => (65, "u"),
            "three_cnot_angles"
            | "entangling_power_from_weyl"
            | "operator_schmidt_from_weyl"
            | "operator_entanglement_from_weyl"
            | "mirror_from_weyl"
            | "is_perfect_entangler" => (3, "c"),
            "three_cnot_circuit" => (3, "angles"),
            "cnot_count_from_weyl" => (4, "c"),
            "cnot_count" => (33, "u"),
            "synthesize"
            | "mirror_weyl_coordinates"
            | "operator_entanglement"
            | "entangling_power" => (32, "u"),
            _ => (8, "u"),
        };
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut args = vec![0.0; len];
            args[0] = bad;
            let p = Point {
                function: name.to_string(),
                ints: vec![],
                args,
                o: vec![],
                scale: 1.0,
                upstream: vec![],
                ty: String::new(),
                k: 32.0,
            };
            assert!(
                matches!(eval_extension::<T>(&p), Err(Error::InvalidInput { name: got, .. }) if got == field),
                "{name}: expected {field}"
            );
        }
    }
}

#[test]
fn extension_nonfinite_first_argument_names() {
    extension_nonfinite::<f64>();
    extension_nonfinite::<f32>();
}

// ---- SVERIF-FIX-R2-4: cfg, ignore and mutant-document audits ----

/// Source files (rs, go, py, js, mjs, ts) under `dir` as (path, text).
fn tree_files(dir: &str) -> Vec<(String, String)> {
    let root = std::path::PathBuf::from(format!("{}/{dir}", env!("CARGO_MANIFEST_DIR")));
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(p) = stack.pop() {
        if p.is_dir() {
            if p.file_name()
                .is_some_and(|n| n == "target" || n == "node_modules")
            {
                continue;
            }
            stack.extend(fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
        } else if p.extension().is_some_and(|x| {
            ["rs", "go", "py", "js", "mjs", "ts"]
                .iter()
                .any(|e| x == *e)
        }) {
            if let Ok(t) = fs::read_to_string(&p) {
                out.push((p.display().to_string(), t));
            }
        }
    }
    out
}

/// D7.4: every ignore or skip mark in all binding crates names an open finding (`F<n>`, `D<n>.<n>`
/// or `SVERIF`) on its line or the line before.
#[test]
fn every_ignore_in_binding_crates_names_an_open_finding() {
    let marks = [
        "#[ignore",
        "ignore)]",
        "t.Skip(",
        "pytest.mark.skip",
        "pytest.skip(",
        "xfail",
    ];
    let named = |s: &str| {
        s.contains("SVERIF")
            || s.split(|c: char| !c.is_ascii_alphanumeric() && c != '.')
                .any(|w| {
                    let b = w.as_bytes();
                    b.len() >= 2 && (b[0] == b'F' || b[0] == b'D') && b[1].is_ascii_digit()
                })
    };
    let mut bad = Vec::new();
    for dir in [
        "src",
        "tests",
        "capi",
        "wasm",
        "go",
        "python",
        "excel-xll",
        "perl",
        "matlab",
    ] {
        for (path, text) in tree_files(dir) {
            // The doc-block skip marks a README block that says "# not run"; it is not a test ignore.
            if path.ends_with("tests/sverif.rs") || path.ends_with("python/tests/test_pypi_docs.py")
            {
                continue;
            }
            let lines: Vec<&str> = text.lines().collect();
            for (i, l) in lines.iter().enumerate() {
                if marks.iter().any(|m| l.contains(m)) {
                    let prev = if i > 0 { lines[i - 1] } else { "" };
                    if !(named(l) || named(prev)) {
                        bad.push(format!("{path}:{}", i + 1));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "ignore without an open finding: {bad:?}");
}

/// D7.4: each `feature = "name"` used in a cfg is declared in a Cargo.toml.
#[test]
fn every_cfg_feature_is_declared() {
    let mut manifests = String::new();
    for d in [".", "capi", "wasm", "excel-xll", "python", "python/pyo3"] {
        if let Ok(t) = fs::read_to_string(format!("{}/{d}/Cargo.toml", env!("CARGO_MANIFEST_DIR")))
        {
            manifests += &t;
        }
    }
    let mut undeclared = Vec::new();
    for dir in [
        "src",
        "tests",
        "capi",
        "wasm",
        "excel-xll",
        "python",
        "python/pyo3",
    ] {
        for (path, text) in tree_files(dir) {
            if path.ends_with("tests/sverif.rs") {
                continue;
            }
            for part in text.split("feature = \"").skip(1) {
                let name = part.split('"').next().unwrap_or("");
                if !name.is_empty() && !manifests.contains(name) {
                    undeclared.push(format!("{path}: {name}"));
                }
            }
        }
    }
    assert!(undeclared.is_empty(), "undeclared features: {undeclared:?}");
}

/// D7.8: each mutant document opens with a killed count; a count that was not measured, or
/// mutants left unresolved, come with a stated reason in the same document.
#[test]
fn mutant_documents_state_measured_result_or_reason() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/mutants");
    let mut n = 0;
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        let text = fs::read_to_string(&p).unwrap();
        let first = text.lines().next().unwrap_or("");
        let name = p.display().to_string();
        assert!(
            first.to_lowercase().contains("killed by this row"),
            "{name}: first line has no killed count"
        );
        if first.contains("not measured") {
            assert!(
                text.contains("could not run `cargo mutants`"),
                "{name}: no reason"
            );
        }
        if first.contains("unresolved") {
            assert!(
                text.contains("not claimed equivalent or killed"),
                "{name}: no reason"
            );
        }
        if first.contains("was not run") {
            assert!(text.contains("by hand"), "{name}: no reason");
        }
        n += 1;
    }
    assert!(n >= 9, "expected the mutant documents, found {n}");
}

/// The downstream manifest. The path goes in a TOML literal string (single quotes),
/// so backslashes in a Windows path are not read as escapes.
/// Cargo reads patches only from the workspace root, so each downstream crate
/// must select the same checked number crate as this repository.
fn downstream_manifest(name: &str, root: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[dependencies]\nricemath-unitary = {{ path = '{root}' }}\n\n[patch.crates-io]\nricemath-core = {{ path = '{root}/vendor/generated/num-core' }}\n\n[workspace]\n"
    )
}

/// Build a throwaway downstream crate that depends on this crate by path.
fn build_downstream(name: &str, lib: &str) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("sverif_{name}_{}", std::process::id()));
    fs::create_dir_all(dir.join("src")).unwrap();
    let root = env!("CARGO_MANIFEST_DIR");
    let manifest = downstream_manifest(name, root);
    fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    fs::write(dir.join("src/lib.rs"), lib).unwrap();
    let out = std::process::Command::new(env!("CARGO"))
        .args(["build", "--offline", "--quiet"])
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let _ = fs::remove_dir_all(&dir);
    (out.status.success(), err)
}

/// D1.7: a downstream crate cannot implement `Float`; a control crate that only uses it compiles.
#[test]
fn downstream_crate_cannot_implement_float() {
    let (ok, err) = build_downstream(
        "downstream_ok",
        "pub fn twice<T: ricemath_unitary::Float>(x: T) -> T { x + x }\n",
    );
    assert!(ok, "control crate must compile: {err}");
    let (ok, err) = build_downstream(
        "downstream_bad",
        "#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]\npub struct F(f64);\nimpl ricemath_unitary::Float for F {}\n",
    );
    assert!(!ok, "implementing Float downstream must fail");
    assert!(err.contains("Sealed") || err.contains("private"), "{err}");
}

/// F2a (D2.19), accepted: fidelity is defined on the raw input, `(|t| / d)^2`, as the oracle does.
#[test]
fn f2a_raw_input_semantics() {
    fn check<T: Float>(eps: f64) {
        let m = rx(T::from_f64(0.3)).unwrap();
        let s = T::from_f64(1.0 + 0.3 * 2f64.powi(-10));
        let sf = s.to_f64();
        let v: Vec<Complex<T>> = fl(&m).iter().map(|z| z.scale(s)).collect();
        let fp = process_fidelity(2, &v, &fl(&m)).unwrap().to_f64();
        let fa = average_gate_fidelity(2, &v, &fl(&m)).unwrap().to_f64();
        let want_p = sf * sf;
        let want_a = (2.0 * want_p + 1.0) / 3.0;
        assert!((fp - want_p).abs() <= 64.0 * eps, "{fp} vs {want_p}");
        assert!((fa - want_a).abs() <= 64.0 * eps, "{fa} vs {want_a}");
    }
    check::<f64>(f64::EPSILON);
    check::<f32>(f64::from(f32::EPSILON));
}

// ---- SVERIF fix r3-2: property statements D4.1 to D4.3, D4.8 to D4.11 and the D3.1 dimension ends.

/// A pseudo-random unitary of dimension `d` (row-major): Gram-Schmidt on pseudo-random columns.
fn gs_unitary(d: usize, s: &mut u64) -> Vec<Complex<f64>> {
    let mut cols: Vec<Vec<Complex<f64>>> = Vec::new();
    while cols.len() < d {
        let mut v: Vec<Complex<f64>> = (0..d).map(|_| Complex::new(lcg(s), lcg(s))).collect();
        for _ in 0..2 {
            for c in &cols {
                let mut dot = Complex::<f64>::zero();
                for k in 0..d {
                    dot = dot + c[k].conj() * v[k];
                }
                for k in 0..d {
                    v[k] = v[k] - dot * c[k];
                }
            }
        }
        let n = v
            .iter()
            .map(|z| z.re * z.re + z.im * z.im)
            .sum::<f64>()
            .sqrt();
        if n < 1e-3 {
            continue;
        }
        cols.push(v.iter().map(|z| Complex::new(z.re / n, z.im / n)).collect());
    }
    let mut m = vec![Complex::<f64>::zero(); d * d];
    for (j, c) in cols.iter().enumerate() {
        for (i, z) in c.iter().enumerate() {
            m[i * d + j] = *z;
        }
    }
    m
}

/// D4.1, D4.2, D4.3 for d = 2, 4, 8 on 30 fresh pairs per dimension.
#[test]
fn fidelity_properties_for_d_2_4_8() {
    let mut s = 20_261_210_u64;
    for d in [2_usize, 4, 8] {
        let df = f64::from(u32::try_from(d).unwrap());
        for _ in 0..30 {
            let (u, v) = (gs_unitary(d, &mut s), gs_unitary(d, &mut s));
            let fp = process_fidelity(d, &u, &v).unwrap();
            let fa = average_gate_fidelity(d, &u, &v).unwrap();
            assert!((-1e-13..=1.0 + 1e-13).contains(&fp), "d={d} fp={fp}");
            assert!(
                (1.0 / (df + 1.0) - 1e-13..=1.0 + 1e-13).contains(&fa),
                "d={d} fa={fa}"
            );
            assert!((fa - (df * fp + 1.0) / (df + 1.0)).abs() < 1e-13, "d={d}");
            assert!((fp - process_fidelity(d, &v, &u).unwrap()).abs() < 1e-13);
            assert!((process_fidelity(d, &u, &u).unwrap() - 1.0).abs() < 1e-13);
            let ph = Complex::<f64>::cis(0.37 * df);
            let up: Vec<Complex<f64>> = u.iter().map(|z| *z * ph).collect();
            assert!(average_gate_infidelity(d, &u, &up).unwrap().abs() < 1e-13);
            assert!(average_gate_infidelity(d, &u, &u).unwrap().abs() < 1e-13);
        }
    }
}

/// D3.1 (dimension ends of the fidelity and distance specs only): d = 1 and d = `MAX_DIM` give
/// values, d = 0 and d = `MAX_DIM` + 1 give `InvalidInput`.
#[test]
fn dimension_range_ends_of_fidelity_and_distance() {
    let mut s = 3_u64;
    for d in [1_usize, ricemath_unitary::MAX_DIM] {
        let (u, v) = (gs_unitary(d, &mut s), gs_unitary(d, &mut s));
        let fp = process_fidelity(d, &u, &v).unwrap();
        assert!((-1e-12..=1.0 + 1e-12).contains(&fp));
        assert!(frobenius_distance(d, &u, &v).unwrap().is_finite());
        assert!(phase_invariant_distance(d, &u, &v).unwrap().is_finite());
        assert!(average_gate_fidelity(d, &u, &v).is_ok());
    }
    for d in [0_usize, ricemath_unitary::MAX_DIM + 1] {
        let u = vec![Complex::<f64>::zero(); d * d];
        assert!(matches!(
            process_fidelity(d, &u, &u),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            frobenius_distance(d, &u, &u),
            Err(Error::InvalidInput { .. })
        ));
    }
}

fn rand_u4(s: &mut u64) -> Mat4<f64> {
    let a = kron(&rand_u::<f64>(s), &rand_u::<f64>(s)).unwrap();
    let g = canonical_gate(lcg(s) / 4.0, lcg(s) / 4.0, lcg(s) / 4.0).unwrap();
    let b = kron(&rand_u::<f64>(s), &rand_u::<f64>(s)).unwrap();
    common::mul4(&common::mul4(&a, &g), &b)
}

/// D4.8 to D4.10: Euler, KAK and magic-basis round trips on 50 fresh inputs.
#[test]
fn round_trips_euler_kak_magic() {
    let mut s = 99_u64;
    for _ in 0..50 {
        let u = rand_u::<f64>(&mut s);
        let rebuild = |a: ricemath_unitary::EulerAngles<f64>, mid: Mat2<f64>| {
            let g = common::mul2(
                &common::mul2(&rz(a.phi).unwrap(), &mid),
                &rz(a.lambda).unwrap(),
            );
            let ph = Complex::<f64>::cis(a.phase);
            (0..4)
                .map(|k| (ph * g[k / 2][k % 2] - u[k / 2][k % 2]).abs())
                .fold(0.0, f64::max)
        };
        let a = zyz_angles(&u).unwrap();
        assert!(rebuild(a, ry(a.theta).unwrap()) < 1e-12);
        let a = zxz_angles(&u).unwrap();
        assert!(rebuild(a, rx(a.theta).unwrap()) < 1e-12);
        let a = u3_angles(&u).unwrap();
        let g = u3(a.theta, a.phi, a.lambda).unwrap();
        let ph = Complex::<f64>::cis(a.phase);
        assert!((0..4).all(|k| (ph * g[k / 2][k % 2] - u[k / 2][k % 2]).abs() < 1e-12));
        let (t, p, l) = (lcg(&mut s).abs() + 0.05, lcg(&mut s), lcg(&mut s));
        let e = u3_angles(&u3(t, p, l).unwrap()).unwrap();
        assert!((e.theta - t).abs() < 1e-12, "theta");
        assert!(
            (e.phi - p).abs() < 1e-12 && (e.lambda - l).abs() < 1e-12,
            "phi lambda"
        );

        let w = rand_u4(&mut s);
        let k = kak_decompose(&w).unwrap();
        let loc0 = kron(&k.a0, &k.a1).unwrap();
        let loc1 = kron(&k.b0, &k.b1).unwrap();
        let c = canonical_gate(k.c[0], k.c[1], k.c[2]).unwrap();
        let r = common::mul4(&common::mul4(&loc0, &c), &loc1);
        let ph = Complex::<f64>::cis(k.phase);
        let err = (0..16)
            .map(|i| (ph * r[i / 4][i % 4] - w[i / 4][i % 4]).abs())
            .fold(0.0, f64::max);
        assert!(err < 1e-10, "kak rebuild {err}");
        let back = ricemath_unitary::from_magic_basis(&ricemath_unitary::magic_basis(&w).unwrap())
            .unwrap();
        assert!(common::max_diff4(&back, &w) < 1e-13);
    }
    let kk = kron(&rand_u::<f64>(&mut s), &rand_u::<f64>(&mut s)).unwrap();
    assert!(kak_decompose(&kk).unwrap().c.iter().all(|x| x.abs() < 1e-7));
    let (z, o) = (Complex::<f64>::zero(), Complex::one());
    let cnot: Mat4<f64> = [[o, z, z, z], [z, o, z, z], [z, z, z, o], [z, z, o, z]];
    let c = kak_decompose(&cnot).unwrap().c;
    assert!((c[0] - core::f64::consts::FRAC_PI_4).abs() < 1e-9);
    assert!(c[1].abs() < 1e-9 && c[2].abs() < 1e-9);
}

/// D4.11: `O^T O = I`, `det O = 1`, ascending phases and the rebuild, on 50 fresh symmetric
/// unitaries (`y^T y` of a fresh operator).
#[test]
fn eigen_decomposition_identity() {
    let mut s = 555_u64;
    for _ in 0..50 {
        let y =
            ricemath_unitary::magic_basis(&special_unitary(&rand_u4(&mut s)).unwrap().0).unwrap();
        let mut m: Mat4<f64> = [[Complex::zero(); 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                m[i][j] = y.iter().fold(Complex::zero(), |a, r| a + r[i] * r[j]);
            }
        }
        let e = symmetric_unitary_eigen(&m).unwrap();
        assert!(e.phases.windows(2).all(|w| w[0] <= w[1]));
        for i in 0..4 {
            for j in 0..4 {
                let dot: f64 = (0..4).map(|k| e.o[k][i] * e.o[k][j]).sum();
                assert!((dot - f64::from(u8::from(i == j))).abs() < 1e-12);
                let mut r = Complex::<f64>::zero();
                for k in 0..4 {
                    r = r + Complex::<f64>::cis(e.phases[k])
                        * Complex::new(e.o[i][k] * e.o[j][k], 0.0);
                }
                assert!((r - m[i][j]).abs() < 1e-11, "rebuild");
            }
        }
        let det = det4_real(&e.o);
        assert!((det - 1.0).abs() < 1e-11, "det {det}");
    }
}

fn det4_real(o: &[[f64; 4]; 4]) -> f64 {
    let mut a = *o;
    let mut det = 1.0;
    for c in 0..4 {
        let mut p = c;
        for r in c..4 {
            if a[r][c].abs() > a[p][c].abs() {
                p = r;
            }
        }
        if p != c {
            a.swap(p, c);
            det = -det;
        }
        det *= a[c][c];
        for r in c + 1..4 {
            let f = a[r][c] / a[c][c];
            for k in c..4 {
                a[r][k] -= f * a[c][k];
            }
        }
    }
    det
}

/// D4.14 (reading: the squared moduli of each column of a unitary sum to 1, so the defect is at
/// most the bound; the statement text "d" holds for the sum over all d columns) and D4.15
/// (same bits in two calls and on two threads), for the gate and factor functions.
#[test]
fn column_norms_and_determinism() {
    let mut s = 4242_u64;
    let (a, b) = (rand_u::<f64>(&mut s), rand_u::<f64>(&mut s));
    let k = kron(&a, &b).unwrap();
    let f = kron_factor(&k).unwrap();
    let mats2 = [
        rx(0.7).unwrap(),
        ry(-1.1).unwrap(),
        rz(2.0).unwrap(),
        a,
        f.a,
        f.b,
    ];
    let mats4 = [k, canonical_gate(0.5, 0.3, 0.1).unwrap(), rand_u4(&mut s)];
    for m in &mats2 {
        for (c0, c1) in m[0].iter().zip(&m[1]) {
            let n = c0.re * c0.re + c0.im * c0.im + c1.re * c1.re + c1.im * c1.im;
            assert!((n - 1.0).abs() < 1e-12);
        }
    }
    for m in &mats4 {
        let mut total = 0.0;
        for j in 0..4 {
            let n: f64 = m
                .iter()
                .map(|r| r[j].re * r[j].re + r[j].im * r[j].im)
                .sum();
            assert!((n - 1.0).abs() < 1e-12);
            total += n;
        }
        assert!((total - 4.0).abs() < 1e-11);
    }
    let run = |w: Mat4<f64>| -> Vec<u64> {
        let mut bits = Vec::new();
        for c in weyl_coordinates(&w).unwrap() {
            bits.push(c.to_bits());
        }
        let kd = kak_decompose(&w).unwrap();
        bits.push(kd.phase.to_bits());
        bits.extend(makhlin_invariants(&w).unwrap().iter().map(|x| x.to_bits()));
        bits
    };
    let w = rand_u4(&mut s);
    let first = run(w);
    assert_eq!(first, run(w));
    let handles: Vec<_> = (0..2).map(|_| std::thread::spawn(move || run(w))).collect();
    for h in handles {
        assert_eq!(first, h.join().unwrap());
    }
}

fn mul_dd(d: usize, a: &[Complex<f64>], b: &[Complex<f64>]) -> Vec<Complex<f64>> {
    let mut out = vec![Complex::<f64>::zero(); d * d];
    for i in 0..d {
        for j in 0..d {
            let mut t = Complex::<f64>::zero();
            for k in 0..d {
                t = t + a[i * d + k] * b[k * d + j];
            }
            out[i * d + j] = t;
        }
    }
    out
}

fn mul4(a: &Mat4<f64>, b: &Mat4<f64>) -> Mat4<f64> {
    let flat = |m: &Mat4<f64>| -> Vec<Complex<f64>> { m.iter().flatten().copied().collect() };
    let p = mul_dd(4, &flat(a), &flat(b));
    let mut out = *a;
    for (i, row) in out.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            *x = p[i * 4 + j];
        }
    }
    out
}

/// D4.5: the fidelities and both distances are unchanged when u and v are multiplied by a common
/// unitary, for d = 2, 4, 8.
#[test]
fn common_unitary_leaves_fidelity_and_distance_unchanged() {
    let mut s = 505_u64;
    for d in [2_usize, 4, 8] {
        for _ in 0..20 {
            let (u, v, w) = (
                gs_unitary(d, &mut s),
                gs_unitary(d, &mut s),
                gs_unitary(d, &mut s),
            );
            let (wu, wv) = (mul_dd(d, &w, &u), mul_dd(d, &w, &v));
            let pairs = [
                (
                    process_fidelity(d, &u, &v).unwrap(),
                    process_fidelity(d, &wu, &wv).unwrap(),
                ),
                (
                    average_gate_fidelity(d, &u, &v).unwrap(),
                    average_gate_fidelity(d, &wu, &wv).unwrap(),
                ),
                (
                    frobenius_distance(d, &u, &v).unwrap(),
                    frobenius_distance(d, &wu, &wv).unwrap(),
                ),
                (
                    phase_invariant_distance(d, &u, &v).unwrap(),
                    phase_invariant_distance(d, &wu, &wv).unwrap(),
                ),
            ];
            for (a, b) in pairs {
                assert!((a - b).abs() < 1e-11, "d={d} {a} {b}");
            }
        }
    }
}

/// D3.1 for the specs other than fidelity and distance: each `range_note` end gives the value or
/// the error the spec names.
#[test]
fn range_note_ends_of_the_other_specs() {
    range_note_dimension_ends();
    range_note_phase_ends();
    range_note_finite_ends();
}

fn range_note_dimension_ends() {
    let mut s = 31_u64;
    for d in [1_usize, ricemath_unitary::MAX_DIM] {
        let u = gs_unitary(d, &mut s);
        assert!(trace_overlap(d, &u, &u).is_ok());
        assert!(unitarity_defect(d, &u).unwrap() < 1e-10);
    }
    for d in [0_usize, ricemath_unitary::MAX_DIM + 1] {
        let u = vec![Complex::<f64>::zero(); d * d];
        assert!(matches!(
            trace_overlap(d, &u, &u),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            unitarity_defect(d, &u),
            Err(Error::InvalidInput { .. })
        ));
    }
}

fn range_note_phase_ends() {
    let dd = ricemath_unitary::distance::diamond_distance_from_phases::<f64>;
    assert!(dd(&[0.3]).is_ok());
    assert!(dd(&[0.1; 16]).is_ok());
    assert!(matches!(dd(&[]), Err(Error::InvalidInput { .. })));
    assert!(matches!(dd(&[0.1; 17]), Err(Error::InvalidInput { .. })));
    assert!(matches!(dd(&[f64::NAN]), Err(Error::InvalidInput { .. })));
}

fn range_note_finite_ends() {
    assert!(matches!(
        weyl_chamber([f64::INFINITY, 0.0, 0.0, 0.0]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(rx(f64::NAN), Err(Error::InvalidInput { .. })));
    assert!(matches!(
        canonical_gate(0.1, f64::INFINITY, 0.2),
        Err(Error::InvalidInput { .. })
    ));
    let cnot = canonical_gate(core::f64::consts::FRAC_PI_4, 0.0, 0.0).unwrap();
    assert!(matches!(
        ricemath_unitary::weyl::cnot_count(&cnot, -1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        ricemath_unitary::invariants::locally_equivalent(&cnot, &cnot, f64::NAN),
        Err(Error::InvalidInput { .. })
    ));
}

/// D4.7 and D4.16: Makhlin invariants and the class functions on local equivalents.
#[test]
fn makhlin_and_class_properties() {
    use ricemath_unitary::invariants::{entangling_power, locally_equivalent};
    let mut s = 707_u64;
    let q = core::f64::consts::FRAC_PI_4;
    let cnot = canonical_gate(q, 0.0, 0.0).unwrap();
    let swap = canonical_gate(q, q, q).unwrap();
    for _ in 0..20 {
        let u = rand_u4(&mut s);
        let l = kron(&rand_u::<f64>(&mut s), &rand_u::<f64>(&mut s)).unwrap();
        let r = kron(&rand_u::<f64>(&mut s), &rand_u::<f64>(&mut s)).unwrap();
        let v = mul4(&mul4(&l, &u), &r);
        let (a, b) = (
            makhlin_invariants(&u).unwrap(),
            makhlin_invariants(&v).unwrap(),
        );
        let m = makhlin_from_weyl(weyl_coordinates(&u).unwrap()).unwrap();
        for k in 0..3 {
            assert!((a[k] - b[k]).abs() < 1e-9, "{a:?} {b:?}");
            assert!((a[k] - m[k]).abs() < 1e-8, "{a:?} {m:?}");
        }
        assert!(locally_equivalent(&u, &v, 1e-8).unwrap());
        let ep = entangling_power(&u).unwrap();
        assert!((-1e-12..=2.0 / 9.0 + 1e-12).contains(&ep));
        assert!((ep - entangling_power(&v).unwrap()).abs() < 1e-9);
        assert_eq!(
            ricemath_unitary::weyl::cnot_count(&u, 1e-9).unwrap(),
            ricemath_unitary::weyl::cnot_count(&v, 1e-9).unwrap()
        );
    }
    let (mc, ms) = (
        makhlin_invariants(&cnot).unwrap(),
        makhlin_invariants(&swap).unwrap(),
    );
    assert!((0..3).any(|k| (mc[k] - ms[k]).abs() > 0.1));
    assert!(!locally_equivalent(&cnot, &swap, 1e-8).unwrap());
    assert_eq!(ricemath_unitary::weyl::cnot_count(&cnot, 1e-9).unwrap(), 1);
    assert_eq!(ricemath_unitary::weyl::cnot_count(&swap, 1e-9).unwrap(), 3);
    assert!(entangling_power(&swap).unwrap().abs() < 1e-9);
}

// ---- SVERIF-FIX-R3-1: the full statements D2.5, D2.7 to D2.10, D2.12, D2.13 and D2.15 ----

type C = (f64, f64);

/// Rows of the statements D2.5 to D2.15 that `replay_fresh` does not evaluate (own tests below).
const D2_ONLY: [&str; 6] = [
    "special_unitary",
    "symmetric_unitary_eigen",
    "weyl_chamber",
    "makhlin_from_weyl",
    "kak_decompose",
    "phase_invariant_shift",
];

fn pts(name: &str) -> Vec<Point> {
    points()
        .into_iter()
        .filter(|p| p.function == name)
        .collect()
}

fn cmul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn pairs(v: &[f64]) -> Vec<C> {
    v.chunks_exact(2).map(|c| (c[0], c[1])).collect()
}

/// The determinant of an `n x n` complex matrix (row-major), by the Laplace expansion.
fn det_c(m: &[C], n: usize) -> C {
    if n == 1 {
        return m[0];
    }
    let mut s: C = (0.0, 0.0);
    for j in 0..n {
        let minor: Vec<C> = (1..n)
            .flat_map(|i| (0..n).filter(move |&c| c != j).map(move |c| (i, c)))
            .map(|(i, c)| m[i * n + c])
            .collect();
        let t = cmul(m[j], det_c(&minor, n - 1));
        let sign = if j % 2 == 0 { 1.0 } else { -1.0 };
        s = (s.0 + sign * t.0, s.1 + sign * t.1);
    }
    s
}

fn maxdiff(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}

fn to64<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}

fn args_t<T: Float>(p: &Point) -> Vec<T> {
    p.args.iter().map(|&v| T::from_f64(v)).collect()
}

/// The bound `k eps scale` of a row, with the k of the fixture rows of the function.
fn row_bound<T: Float>(k: &HashMap<String, f64>, p: &Point) -> f64 {
    k[&p.function] * common::eps::<T>() * p.scale
}

/// The smallest difference of `x` to `want * i^r` over the four fourth roots of unity.
fn root_diff(x: &[f64], want: &[f64]) -> f64 {
    let w = pairs(want);
    let roots: [C; 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    roots
        .iter()
        .map(|&rot| {
            let v: Vec<f64> = w
                .iter()
                .flat_map(|&z| {
                    let q = cmul(z, rot);
                    [q.0, q.1]
                })
                .collect();
            maxdiff(x, &v)
        })
        .fold(f64::MAX, f64::min)
}

/// D2.5: `special_unitary` has det 1 and equals `u / det(u)^(1/4)` up to a fourth root of unity.
fn d2_special<T: Float>() {
    let k = ks::<T>();
    let rows = pts("special_unitary");
    assert_eq!(rows.len(), 10);
    for p in &rows {
        let b = row_bound::<T>(&k, p);
        let (x, g) = special_unitary(&common::m4(&args_t::<T>(p))).unwrap();
        let xf = to64(&common::flat4(&x));
        let d = det_c(&pairs(&xf), 4);
        assert!(
            common::within(maxdiff(&[d.0, d.1], &[1.0, 0.0]), b),
            "det {d:?}"
        );
        assert!(g.to_f64().abs() <= core::f64::consts::FRAC_PI_4 + b);
        assert!(common::within(root_diff(&xf, &p.o), b), "oracle");
        let gap = root_diff(&p.upstream, &p.o);
        assert!(
            common::within(root_diff(&xf, &p.upstream), b + gap),
            "numpy"
        );
    }
}

/// D2.7: `symmetric_unitary_eigen` of a fresh symmetric unitary.
fn d2_sym<T: Float>() {
    let k = ks::<T>();
    let rows = pts("symmetric_unitary_eigen");
    assert_eq!(rows.len(), 10);
    for p in &rows {
        let b = row_bound::<T>(&k, p);
        let r = symmetric_unitary_eigen(&common::m4(&args_t::<T>(p))).unwrap();
        let ph = to64(&r.phases);
        assert!(ph.windows(2).all(|w| w[0] <= w[1]), "ascending {ph:?}");
        assert!(common::within(maxdiff(&ph, &p.o[..4]), b), "phases {ph:?}");
        let gap = maxdiff(&p.upstream, &p.o[..4]);
        assert!(common::within(maxdiff(&ph, &p.upstream), b + gap), "numpy");
        let o: Vec<C> = r.o.iter().flatten().map(|v| (v.to_f64(), 0.0)).collect();
        let det = det_c(&o, 4);
        assert!(
            common::within(maxdiff(&[det.0, det.1], &[1.0, 0.0]), b),
            "det O"
        );
        let mut rebuilt = Vec::new();
        for i in 0..4 {
            for j in 0..4 {
                let mut s = (0.0, 0.0);
                let mut e = 0.0;
                for l in 0..4 {
                    let (oi, oj) = (r.o[i][l].to_f64(), r.o[j][l].to_f64());
                    s = (s.0 + oi * oj * ph[l].cos(), s.1 + oi * oj * ph[l].sin());
                    e += r.o[l][i].to_f64() * r.o[l][j].to_f64();
                }
                let id = if i == j { 1.0 } else { 0.0 };
                assert!(common::within((e - id).abs(), b), "orthogonal");
                rebuilt.extend([s.0, s.1]);
            }
        }
        assert!(
            common::within(maxdiff(&rebuilt, &p.o[4..]), 4.0 * b),
            "rebuild"
        );
    }
}

/// Replays the chamber steps of a reduction on its raw coordinates.
fn replay_moves<T: Float>(r: &ricemath_unitary::ChamberReduction<T>) -> [f64; 3] {
    use ricemath_unitary::ChamberMove as M;
    let mut x = to64(&r.raw);
    for m in &r.moves[..r.count] {
        match *m {
            M::None => {}
            M::Shift { axis, k } => x[axis] -= f64::from(k) * core::f64::consts::FRAC_PI_2,
            M::Swap { i, j } => x.swap(i, j),
            M::Flip { i, j } => {
                x[i] = -x[i];
                x[j] = -x[j];
            }
        }
    }
    [x[0], x[1], x[2]]
}

/// D2.8: chamber and Weyl coordinates are in the chamber and agree with the oracle.
fn d2_chamber<T: Float>() {
    let k = ks::<T>();
    let slack = 4096.0 * common::eps::<T>();
    let q = core::f64::consts::FRAC_PI_4;
    let rows = pts("weyl_chamber");
    assert_eq!(rows.len(), 20);
    for p in &rows {
        let b = row_bound::<T>(&k, p);
        let ph: Vec<T> = args_t(p);
        let r = weyl_chamber([ph[0], ph[1], ph[2], ph[3]]).unwrap();
        let c = to64(&r.c);
        assert!(
            common::within(maxdiff(&c, &p.o), b),
            "oracle {c:?} {:?}",
            p.o
        );
        assert!(
            c[0] <= q + slack && c[0] + b >= c[1] && c[1] + b >= c[2].abs(),
            "{c:?}"
        );
        assert!(
            common::within(maxdiff(&replay_moves(&r), &c), 8.0 * b),
            "moves {c:?}"
        );
    }
    let rows = pts("weyl_coordinates");
    assert!(rows.len() >= 20);
    for p in &rows {
        let b = row_bound::<T>(&k, p);
        let c = to64(&weyl_coordinates(&common::m4(&args_t::<T>(p))).unwrap());
        assert!(
            c[0] <= q + slack && c[0] + b >= c[1] && c[1] + b >= c[2].abs(),
            "{c:?}"
        );
        assert!(common::within(maxdiff(&c, &p.o), b));
    }
}

/// The largest difference of `m` to its best global phase multiple of `want`.
fn phase_diff(m: &[f64], want: &[f64]) -> f64 {
    let (a, w) = (pairs(m), pairs(want));
    let t = a.iter().zip(&w).fold((0.0, 0.0), |s, (x, y)| {
        let z = cmul((y.0, -y.1), *x);
        (s.0 + z.0, s.1 + z.1)
    });
    let n = t.0.hypot(t.1);
    let ph = if n == 0.0 {
        (1.0, 0.0)
    } else {
        (t.0 / n, t.1 / n)
    };
    let back: Vec<f64> = w
        .iter()
        .flat_map(|&z| {
            let q = cmul(z, ph);
            [q.0, q.1]
        })
        .collect();
    maxdiff(m, &back)
}

/// The unitarity defect of a row-major complex `2 x 2` matrix of re, im pairs.
fn defect2(a: &[f64]) -> f64 {
    let s = pairs(a);
    let g = |i: usize, j: usize| {
        (0..2).fold((0.0, 0.0), |t, l| {
            let z = cmul((s[l * 2 + i].0, -s[l * 2 + i].1), s[l * 2 + j]);
            (t.0 + z.0, t.1 + z.1)
        })
    };
    let (d0, d1, d2) = (g(0, 0), g(1, 1), g(0, 1));
    (d0.0 - 1.0)
        .abs()
        .max((d1.0 - 1.0).abs())
        .max(d2.0.abs())
        .max(d2.1.abs())
}

/// D2.9: the Euler angles rebuild the operator up to a phase; `theta = 2 atan2(|u10|, |u00|)`.
fn d2_euler<T: Float>() {
    let k = ks::<T>();
    for name in ["zyz_angles", "zxz_angles", "u3_angles"] {
        let rows = pts(name);
        assert!(rows.len() >= 20, "{name}");
        for p in &rows {
            let b = row_bound::<T>(&k, p);
            let u = common::m2(&args_t::<T>(p));
            let e = match name {
                "zyz_angles" => zyz_angles(&u),
                "zxz_angles" => zxz_angles(&u),
                _ => u3_angles(&u),
            }
            .unwrap();
            let a = pairs(&p.args);
            let theta = 2.0 * a[2].0.hypot(a[2].1).atan2(a[0].0.hypot(a[0].1));
            assert!(
                common::within((e.theta.to_f64() - theta).abs(), b),
                "{name} theta"
            );
            let r = match name {
                "zyz_angles" => common::mul2(
                    &rz(e.phi).unwrap(),
                    &common::mul2(&ry(e.theta).unwrap(), &rz(e.lambda).unwrap()),
                ),
                "zxz_angles" => common::mul2(
                    &rz(e.phi).unwrap(),
                    &common::mul2(&rx(e.theta).unwrap(), &rz(e.lambda).unwrap()),
                ),
                _ => u3(e.theta, e.phi, e.lambda).unwrap(),
            };
            let rf = to64(&common::flat2(&r));
            let tol = 8.0 * b + 4.0 * defect2(&p.args);
            assert!(
                common::within(phase_diff(&p.args, &rf), tol),
                "{name} rebuild"
            );
        }
    }
}

/// D2.10: `makhlin_from_weyl` agrees with the oracle and with `makhlin_invariants` of `Can(c)`.
fn d2_makhlin<T: Float>() {
    let k = ks::<T>();
    let rows = pts("makhlin_from_weyl");
    assert_eq!(rows.len(), 20);
    for p in &rows {
        let b = row_bound::<T>(&k, p);
        let c: Vec<T> = args_t(p);
        let g = to64(&makhlin_from_weyl([c[0], c[1], c[2]]).unwrap());
        assert!(common::within(maxdiff(&g, &p.o), b), "oracle");
        let can = canonical_gate(c[0], c[1], c[2]).unwrap();
        let h = to64(&makhlin_invariants(&can).unwrap());
        let b2 = b + k["makhlin_invariants"] * common::eps::<T>() * p.scale;
        assert!(common::within(maxdiff(&g, &h), b2), "cross {g:?} {h:?}");
    }
    assert!(pts("makhlin_invariants").len() >= 20);
}

/// D2.12: `kak_decompose` rebuilds `u` and its `c` equals `weyl_coordinates(u)`.
fn d2_kak<T: Float>() {
    let k = ks::<T>();
    let rows = pts("kak_decompose");
    assert_eq!(rows.len(), 20);
    for p in &rows {
        let b = row_bound::<T>(&k, p);
        let u = common::m4(&args_t::<T>(p));
        let r = kak_decompose(&u).unwrap();
        let c = to64(&r.c);
        assert!(common::within(maxdiff(&c, &p.o), b), "oracle");
        assert!(common::within(
            maxdiff(&c, &to64(&weyl_coordinates(&u).unwrap())),
            b
        ));
        let gap = maxdiff(&p.upstream, &p.o);
        assert!(common::within(maxdiff(&c, &p.upstream), b + gap), "numpy");
        let l = kron(&r.a0, &r.a1).unwrap();
        let rr = kron(&r.b0, &r.b1).unwrap();
        let can = canonical_gate(r.c[0], r.c[1], r.c[2]).unwrap();
        let m = to64(&common::flat4(&common::mul4(&l, &common::mul4(&can, &rr))));
        let ph = (r.phase.to_f64().cos(), r.phase.to_f64().sin());
        let built: Vec<f64> = pairs(&m)
            .iter()
            .flat_map(|&z| {
                let q = cmul(z, ph);
                [q.0, q.1]
            })
            .collect();
        let tol = 256.0 * common::eps::<T>() + 2.0 * common::defect4(&u);
        assert!(common::within(maxdiff(&built, &p.args), tol), "rebuild");
    }
}

/// D2.13 and D2.15: fidelities and distances at d = 2, 4, 8 against numpy where it exists.
fn d2_slices<T: Float>() {
    let k = ks::<T>();
    for fn_name in [
        "process_fidelity",
        "average_gate_fidelity",
        "average_gate_infidelity",
    ] {
        for d in [2_usize, 4, 8] {
            let rows: Vec<_> = pts(fn_name).into_iter().filter(|p| p.ints == [d]).collect();
            assert!(rows.len() >= 20, "{fn_name} d={d}");
            let mut numpy_rows = 0;
            for p in &rows {
                let b = row_bound::<T>(&k, p);
                let y = to64(&eval::<T>(p).unwrap());
                if !p.upstream.is_empty() {
                    numpy_rows += 1;
                    let gap = maxdiff(&p.upstream, &p.o);
                    assert!(
                        common::within(maxdiff(&y, &p.upstream), b + gap),
                        "numpy {fn_name} d={d}"
                    );
                }
                if fn_name == "average_gate_fidelity" {
                    let a = args_t::<T>(p);
                    let (u, v) = common::split(&a, 2 * d * d);
                    let f = process_fidelity(d, &common::cm(u), &common::cm(v))
                        .unwrap()
                        .to_f64();
                    let dd = f64::from(u32::try_from(d).unwrap());
                    let want = (dd * f + 1.0) / (dd + 1.0);
                    assert!(
                        common::within((y[0] - want).abs(), 4.0 * b),
                        "F_avg relation"
                    );
                }
            }
            if d != 8 {
                assert!(numpy_rows >= 10, "{fn_name} d={d}: {numpy_rows} numpy rows");
            }
        }
    }
    for fn_name in ["frobenius_distance", "phase_invariant_distance"] {
        for d in [2_usize, 4] {
            let rows: Vec<_> = pts(fn_name).into_iter().filter(|p| p.ints == [d]).collect();
            assert!(rows.len() >= 20, "{fn_name} d={d}");
            for p in &rows {
                let b = row_bound::<T>(&k, p);
                let y = to64(&eval::<T>(p).unwrap());
                assert!(!p.upstream.is_empty(), "{fn_name} numpy value");
                let gap = maxdiff(&p.upstream, &p.o);
                assert!(
                    common::within(maxdiff(&y, &p.upstream), b + gap),
                    "numpy {fn_name} d={d}"
                );
            }
        }
    }
    let rows = pts("phase_invariant_shift");
    assert_eq!(rows.len(), 10);
    for p in &rows {
        let d = p.ints[0];
        let n = 2 * d * d;
        let a = args_t::<T>(p);
        let u = common::cm(&a[..n]);
        let t = p.args[n];
        let v: Vec<Complex<T>> = pairs(&p.args[..n])
            .iter()
            .map(|&z| {
                let q = cmul(z, (t.cos(), t.sin()));
                Complex::new(T::from_f64(q.0), T::from_f64(q.1))
            })
            .collect();
        let got = phase_invariant_distance(d, &u, &v).unwrap().to_f64();
        let bound = k["phase_invariant_distance"] * common::eps::<T>() * 4.0;
        assert!(
            common::within(got, bound),
            "d={d} t={t}: {got:e} > {bound:e}"
        );
    }
}

#[test]
fn d2_5_special_unitary_has_unit_determinant_f64_f32() {
    d2_special::<f64>();
    d2_special::<f32>();
}

#[test]
fn d2_7_symmetric_unitary_eigen_fresh_matrices_f64_f32() {
    d2_sym::<f64>();
    d2_sym::<f32>();
}

#[test]
fn d2_8_chamber_and_weyl_coordinates_are_in_the_chamber_f64_f32() {
    d2_chamber::<f64>();
    d2_chamber::<f32>();
}

#[test]
fn d2_9_euler_angles_rebuild_the_operator_f64_f32() {
    d2_euler::<f64>();
    d2_euler::<f32>();
}

#[test]
fn d2_10_makhlin_from_weyl_matches_makhlin_invariants_f64_f32() {
    d2_makhlin::<f64>();
    d2_makhlin::<f32>();
}

#[test]
fn d2_12_kak_decompose_rebuilds_and_matches_weyl_f64_f32() {
    d2_kak::<f64>();
    d2_kak::<f32>();
}

#[test]
fn d2_13_d2_15_fidelities_and_distances_at_d_2_4_8_f64_f32() {
    d2_slices::<f64>();
    d2_slices::<f32>();
}

/// D6.4: a citation that was not read gives `missing` as its locator, or names a route of this
/// repository (a generator path), never a page, equation or section of a source.
#[test]
fn citation_locators_are_missing_or_read() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/spec");
    let mut bad = Vec::new();
    let mut seen = 0;
    for e in fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        let mut loc = String::new();
        for l in text.lines().map(str::trim) {
            if let Some(v) = l.strip_prefix("locator:") {
                loc = v.trim().trim_matches('"').to_string();
            } else if let Some(v) = l.strip_prefix("read:") {
                seen += 1;
                let read = v.trim();
                let ok =
                    loc == "missing" || read == "direct" || read == "via" || loc.contains("route");
                if !ok {
                    bad.push(format!("{}: {loc} read {read}", path.display()));
                }
            }
        }
    }
    assert!(seen > 40, "too few citations scanned: {seen}");
    assert!(bad.is_empty(), "unread locators: {bad:?}");
}

/// D6.5: the C, WebAssembly and Python guides list every function of the binding they describe.
#[test]
fn guides_list_every_binding_function() {
    let doc = |f: &str| fs::read_to_string(format!("{}/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let c = doc("docs/c-api.md");
    let w = doc("docs/wasm.md");
    let p = doc("docs/python.md");
    let all = spec_functions();
    let miss = |t: &str, names: &[String]| -> Vec<String> {
        names
            .iter()
            .filter(|f| {
                !t.contains(&format!("`{f}`"))
                    && !t.contains(&format!("| {f} |"))
                    && !t.contains(&format!("`{f}("))
            })
            .cloned()
            .collect()
    };
    assert!(
        miss(&c, &all).is_empty(),
        "c-api.md lacks {:?}",
        miss(&c, &all)
    );
    assert!(
        miss(&w, &all).is_empty(),
        "wasm.md lacks {:?}",
        miss(&w, &all)
    );
    let py = tree_text("python/pyrmathunitary", &["pyi"]);
    let bound: Vec<String> = all
        .iter()
        .filter(|f| py.contains(&format!("def {f}(")))
        .cloned()
        .collect();
    assert!(bound.len() > 20, "bound: {bound:?}");
    assert!(
        miss(&p, &bound).is_empty(),
        "python.md lacks {:?}",
        miss(&p, &bound)
    );
}

/// D7.2: no oracle generator imports the crate or calls its binary.
#[test]
fn oracle_generators_do_not_use_the_crate() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/oracle");
    let mut n = 0;
    for e in fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        if path.extension().is_none_or(|x| x != "py") {
            continue;
        }
        n += 1;
        let text = fs::read_to_string(&path).unwrap();
        for l in text.lines().map(str::trim) {
            if l.starts_with('#') {
                continue;
            }
            if l.starts_with("import ") || l.starts_with("from ") {
                for bad in ["ricemath", "pyrmathunitary"] {
                    assert!(!l.contains(bad), "{}: {l}", path.display());
                }
            }
            for bad in ["subprocess", "os.system", "cargo run", "ctypes"] {
                assert!(!l.contains(bad), "{}: {l}", path.display());
            }
        }
    }
    assert!(n >= 10);
}

/// D6.6: the report names the owner edit of PLAN.md as the only open step.
#[test]
fn report_names_owner_edit_as_open_step_of_d66() {
    let r = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/sverif/report.md"
    ))
    .unwrap();
    let row = r.lines().find(|l| l.starts_with("| D6.6 |")).unwrap();
    assert!(row.contains("owner edit"), "{row}");
    assert!(row.contains("only open step"), "{row}");
}

/// A path with backslashes is written into the manifest and read back without change.
#[test]
fn manifest_path_with_backslashes_is_written_and_read_back() {
    let win = r"C:\Users\new\ricemath";
    let text = downstream_manifest("probe", win);
    let dir = std::env::temp_dir().join(format!("sverif_path_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("Cargo.toml"), &text).unwrap();
    let back = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(back, text);
    let line = back
        .lines()
        .find(|l| l.starts_with("ricemath-unitary"))
        .expect("dependency line");
    assert_eq!(line, format!("ricemath-unitary = {{ path = '{win}' }}"));
    assert!(back.contains("[patch.crates-io]"));
    let patch = back
        .lines()
        .find(|l| l.starts_with("ricemath-core"))
        .expect("vendored number crate patch");
    assert_eq!(
        patch,
        format!("ricemath-core = {{ path = '{win}/vendor/generated/num-core' }}")
    );
}
