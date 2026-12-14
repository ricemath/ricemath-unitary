//! The examples of `docs/perl.md` give the same output as the library (a replay of each Perl example).

use ricemath_unitary as r;
use ricemath_unitary::{Complex, Mat2, Mat4};

const PAGE: &str = include_str!("../docs/perl.md");

fn m2(a: &Mat2<f64>) -> Vec<f64> {
    a.iter()
        .flatten()
        .flat_map(|z: &Complex<f64>| [z.re, z.im])
        .collect()
}
fn m4(a: &Mat4<f64>) -> Vec<f64> {
    a.iter()
        .flatten()
        .flat_map(|z: &Complex<f64>| [z.re, z.im])
        .collect()
}
fn pr(v: &[f64]) -> String {
    v.iter()
        .map(|x| format!("{x:.6}"))
        .collect::<Vec<_>>()
        .join(" ")
}
fn head(v: &[f64]) -> String {
    pr(&v[..4])
}

/// The output that the Perl example of a function prints.
fn example(name: &str) -> Option<String> {
    let g = r::rx(0.5f64).unwrap();
    let h = r::ry(0.25f64).unwrap();
    let c = [0.25f64, 0.125, 0.0625];
    let u = r::canonical_gate(0.25f64, 0.125, 0.0625).unwrap();
    let v = r::kron(&g, &h).unwrap();
    let (gm, hm) = (m2(&g), m2(&h));
    let to_c = |m: &[f64]| -> Vec<Complex<f64>> {
        m.chunks(2)
            .map(|p| Complex { re: p[0], im: p[1] })
            .collect()
    };
    let (gc, hc) = (to_c(&gm), to_c(&hm));
    let e = |x: r::EulerAngles<f64>| pr(&[x.theta, x.phi, x.lambda, x.phase]);
    let one = |x: f64| format!("{x:.6}");
    Some(match name {
        "rx" => head(&m2(&g)),
        "ry" => head(&m2(&h)),
        "rz" => head(&m2(&r::rz(0.5f64).unwrap())),
        "u3" => head(&m2(&r::u3(0.5f64, 0.25, 0.125).unwrap())),
        "canonical_gate" => head(&m4(&u)),
        "kron" => head(&m4(&v)),
        "special_unitary" => {
            let (x, p) = r::special_unitary(&u).unwrap();
            format!("{p:.6} {}", head(&m4(&x)))
        }
        "magic_basis" => head(&m4(&r::magic_basis(&u).unwrap())),
        "from_magic_basis" => head(&m4(
            &r::from_magic_basis(&r::magic_basis(&u).unwrap()).unwrap()
        )),
        "symmetric_unitary_eigen" => pr(&r::symmetric_unitary_eigen(&r::magic_basis(&u).unwrap())
            .unwrap()
            .phases),
        "unitarity_defect" => one(r::unitarity_defect(2, &gc).unwrap()),
        "trace_overlap" => {
            let z = r::trace_overlap(2, &gc, &hc).unwrap();
            pr(&[z.re, z.im])
        }
        "process_fidelity" => one(r::process_fidelity(2, &gc, &hc).unwrap()),
        "average_gate_fidelity" => one(r::average_gate_fidelity(2, &gc, &hc).unwrap()),
        "average_gate_infidelity" => one(r::average_gate_infidelity(2, &gc, &hc).unwrap()),
        "frobenius_distance" => one(r::frobenius_distance(2, &gc, &hc).unwrap()),
        "phase_invariant_distance" => one(r::phase_invariant_distance(2, &gc, &hc).unwrap()),
        "zyz_angles" => e(r::zyz_angles(&g).unwrap()),
        "u3_angles" => e(r::u3_angles(&g).unwrap()),
        "zxz_angles" => e(r::zxz_angles(&g).unwrap()),
        "weyl_chamber" => {
            let x = r::weyl_chamber([0.4f64, 0.1, -0.2, -0.3]).unwrap();
            format!("{} {}", pr(&x.c), x.count)
        }
        "weyl_coordinates" => pr(&r::weyl_coordinates(&u).unwrap()),
        "makhlin_invariants" => pr(&r::makhlin_invariants(&u).unwrap()),
        "makhlin_from_weyl" => pr(&r::makhlin_from_weyl(c).unwrap()),
        "kak_decompose" => {
            let k = r::kak_decompose(&u).unwrap();
            format!("{:.6} {}", k.phase, pr(&k.c))
        }
        "kron_factor" => {
            let k = r::kron_factor(&v).unwrap();
            format!("{:.6} {}", k.phase, pr(&m2(&k.a)[..2]))
        }
        _ => return None,
    })
}

const NAMES: &[&str] = &[
    "rx",
    "ry",
    "rz",
    "u3",
    "canonical_gate",
    "kron",
    "special_unitary",
    "magic_basis",
    "from_magic_basis",
    "symmetric_unitary_eigen",
    "unitarity_defect",
    "trace_overlap",
    "process_fidelity",
    "average_gate_fidelity",
    "average_gate_infidelity",
    "frobenius_distance",
    "phase_invariant_distance",
    "zyz_angles",
    "u3_angles",
    "zxz_angles",
    "weyl_chamber",
    "weyl_coordinates",
    "makhlin_invariants",
    "makhlin_from_weyl",
    "kak_decompose",
    "kron_factor",
];

#[test]
fn dump_examples() {
    for n in NAMES {
        println!("EXAMPLE\t{n}\t{}", example(n).unwrap());
    }
}

#[test]
fn page_examples_match_the_library() {
    // Given each function section of the page, when its example output is compared with a replay
    // through the library, then both are equal.
    let mut seen = 0;
    for part in PAGE.split("\n### ").skip(1) {
        let name = part.lines().next().unwrap().trim_matches('`');
        let Some(want) = example(name) else { continue };
        let out = part
            .split("```text\n")
            .nth(1)
            .expect(name)
            .split("```")
            .next()
            .unwrap();
        assert_eq!(out.trim_end(), want, "{name}");
        seen += 1;
    }
    assert_eq!(seen, NAMES.len());
}

#[test]
fn page_error_example_matches_the_library() {
    // Given the zero matrix, when zyz_angles runs, then the error names the input `u` as invalid.
    let zero = [[Complex {
        re: 0.0f64,
        im: 0.0,
    }; 2]; 2];
    let err = r::zyz_angles(&zero).unwrap_err();
    assert!(matches!(err, r::Error::InvalidInput { name: "u", .. }));
    let want = "caught Math::RiceMath::Unitary::Error::InvalidInput: invalid_input u";
    assert!(PAGE.contains(&format!("```text\n{want}\n```")));
}

#[test]
fn page_has_every_section() {
    // Given the page, when its headings are read, then the required sections are in order.
    let mut at = 0;
    for h in [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Errors",
        "\n## Number types",
        "\n## Accuracy",
        "\n## Release notes",
        "\n## Help",
        "\n## Technical notes",
    ] {
        let p = PAGE[at..].find(h).unwrap_or_else(|| panic!("{h}"));
        at += p + h.len();
    }
}
