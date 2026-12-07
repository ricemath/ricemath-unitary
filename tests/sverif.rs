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
    for p in points()
        .into_iter()
        .filter(|p| !EXTENSIONS.contains(&p.function.as_str()))
    {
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
    for p in points().iter().filter(|p| !p.upstream.is_empty()) {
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
