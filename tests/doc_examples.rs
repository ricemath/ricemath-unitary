//! Runs every Rust block of the documentation pages and checks the README and package metadata.

const README: &str = include_str!("../README.md");
const BASE: &str = "https://github.com/ricemath/ricemath-unitary/blob/main/";
const MANIFEST: &str = include_str!("../Cargo.toml");
const METADATA: &str = include_str!("../docs/metadata.toml");
const LIB: &str = include_str!("../src/lib.rs");
const THIS: &str = include_str!("doc_examples.rs");

use core::cell::RefCell;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// Each README example prints with println!. Here println! writes to a buffer, so a test can
// compare the printed text with the output block of the README.
macro_rules! println {
    ($($t:tt)*) => {
        OUT.with(|out| {
            use core::fmt::Write as _;
            writeln!(out.borrow_mut(), $($t)*).unwrap();
        })
    };
}

/// Compare the text that an example printed with the text block after it in the README.
fn check(section: &str, end: &str, nth: usize) {
    let got = OUT.with(|out| core::mem::take(&mut *out.borrow_mut()));
    let part = README
        .split(section)
        .nth(1)
        .unwrap()
        .split(end)
        .next()
        .unwrap();
    let want = part
        .split("```text\n")
        .nth(nth + 1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let trim = |t: &str| {
        let lines: Vec<String> = t.lines().map(|l| l.trim().to_string()).collect();
        lines.join("\n").trim().to_string()
    };
    assert_eq!(trim(&got), trim(want), "GOT[{section}|{nth}]=<<{got}>>");
}

#[test]
fn readme_quick_start_result() {
    use ricemath_unitary::{ry, zyz_angles};

    fn main() {
        // Any 2 x 2 unitary matrix; here the rotation Ry(0.3).
        let u = ry(0.3_f64).unwrap();
        let e = zyz_angles(&u).unwrap();
        // u = e^(i phase) Rz(phi) Ry(theta) Rz(lambda)
        println!("theta {} phi {}", e.theta, e.phi);
        println!("lambda {} phase {}", e.lambda, e.phase);
    }
    main();
    check("## Quick start\n", "\n## ", 0);
}

#[test]
fn readme_quick_start_error() {
    use ricemath_unitary::{Error, rx};

    fn main() {
        // A NaN angle is not a valid input.
        match rx(f64::NAN) {
            Err(Error::InvalidInput { name, reason }) =>
            println!("{name}: {reason}"),
            _ => println!("no input error"),
        }
    }
    main();
    check("## Quick start\n", "\n## ", 1);
}

#[test]
fn readme_example_rx() {
    use ricemath_unitary::rx;

    let u = rx(0.5_f64).unwrap();
    println!("{:.6} {:.6}", u[0][0].re, u[0][1].im);
    check("### `rx`\n", "\n### ", 0);
}

#[test]
fn readme_example_ry() {
    use ricemath_unitary::ry;

    let u = ry(0.5_f64).unwrap();
    println!("{:.6} {:.6}", u[0][0].re, u[1][0].re);
    check("### `ry`\n", "\n### ", 0);
}

#[test]
fn readme_example_rz() {
    use ricemath_unitary::rz;

    let u = rz(0.5_f64).unwrap();
    println!("{:.6} {:.6}", u[0][0].re, u[0][0].im);
    check("### `rz`\n", "\n### ", 0);
}

#[test]
fn readme_example_u3() {
    use ricemath_unitary::u3;

    let u = u3(0.5_f64, 0.25, -0.125).unwrap();
    println!("{:.6} {:.6}", u[1][0].re, u[1][0].im);
    check("### `u3`\n", "\n### ", 0);
}

#[test]
fn readme_example_canonical_gate() {
    use ricemath_unitary::canonical_gate;

    let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    println!("{:.6} {:.6}", u[0][0].re, u[0][0].im);
    check("### `canonical_gate`\n", "\n### ", 0);
}

#[test]
fn readme_example_kron() {
    use ricemath_unitary::{kron, rx, ry};

    let a = rx(0.5_f64).unwrap();
    let b = ry(0.25_f64).unwrap();
    let m = kron(&a, &b).unwrap();
    println!("{:.6} {:.6}", m[3][3].re, m[3][3].im);
    check("### `kron`\n", "\n### ", 0);
}

#[test]
fn readme_example_special_unitary() {
    use ricemath_unitary::{canonical_gate, special_unitary};

    let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let (_s, phase) = special_unitary(&u).unwrap();
    println!("{:.6}", phase);
    check("### `special_unitary`\n", "\n### ", 0);
}

#[test]
fn readme_example_magic_basis() {
    use ricemath_unitary::{canonical_gate, magic_basis};

    let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let y = magic_basis(&u).unwrap();
    println!("{:.6} {:.6}", y[0][0].re, y[0][0].im);
    check("### `magic_basis`\n", "\n### ", 0);
}

#[test]
fn readme_example_from_magic_basis() {
    use ricemath_unitary::{canonical_gate, from_magic_basis, magic_basis};

    let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let y = magic_basis(&u).unwrap();
    let back = from_magic_basis(&y).unwrap();
    println!("{:.6}", (back[0][0].re - u[0][0].re).abs());
    check("### `from_magic_basis`\n", "\n### ", 0);
}

#[test]
fn readme_example_symmetric_unitary_eigen() {
    use ricemath_unitary::{
    canonical_gate,
    magic_basis,
    symmetric_unitary_eigen,
    };

    let g = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let m = magic_basis(&g).unwrap();
    let e = symmetric_unitary_eigen(&m).unwrap();
    let p = e.phases;
    println!("{:.6} {:.6} {:.6} {:.6}", p[0], p[1], p[2], p[3]);
    check("### `symmetric_unitary_eigen`\n", "\n### ", 0);
}

#[test]
fn readme_example_unitarity_defect() {
    use ricemath_unitary::{ry, unitarity_defect};

    let mut u = ry(0.3_f64).unwrap();
    u[0][0].re *= 1.001;
    let defect = unitarity_defect(2, u.as_flattened()).unwrap();
    println!("{:.3e}", defect);
    check("### `unitarity_defect`\n", "\n### ", 0);
}

#[test]
fn readme_example_trace_overlap() {
    use ricemath_unitary::{ry, trace_overlap};

    let target = ry(0.5_f64).unwrap();
    let actual = ry(0.25_f64).unwrap();
    let t =
    trace_overlap(
    2,
    target.as_flattened(),
    actual.as_flattened()).unwrap(,
    );
    println!("{:.6} {:.6}", t.re, t.im);
    check("### `trace_overlap`\n", "\n### ", 0);
}

#[test]
fn readme_example_process_fidelity() {
    use ricemath_unitary::{process_fidelity, ry};

    let target = ry(0.5_f64).unwrap();
    let actual = ry(0.25_f64).unwrap();
    let x =
    process_fidelity(
    2,
    target.as_flattened(),
    actual.as_flattened()).unwrap(,
    );
    println!("{:.6}", x);
    check("### `process_fidelity`\n", "\n### ", 0);
}

#[test]
fn readme_example_average_gate_fidelity() {
    use ricemath_unitary::{average_gate_fidelity, ry};

    let target = ry(0.5_f64).unwrap();
    let actual = ry(0.25_f64).unwrap();
    let x =
    average_gate_fidelity(
    2,
    target.as_flattened(),
    actual.as_flattened()).unwrap(,
    );
    println!("{:.6}", x);
    check("### `average_gate_fidelity`\n", "\n### ", 0);
}

#[test]
fn readme_example_average_gate_infidelity() {
    use ricemath_unitary::{average_gate_infidelity, ry};

    let target = ry(0.5_f64).unwrap();
    let actual = ry(0.25_f64).unwrap();
    let x =
    average_gate_infidelity(
    2,
    target.as_flattened(),
    actual.as_flattened()).unwrap(,
    );
    println!("{:.6}", x);
    check("### `average_gate_infidelity`\n", "\n### ", 0);
}

#[test]
fn readme_example_frobenius_distance() {
    use ricemath_unitary::{frobenius_distance, ry};

    let target = ry(0.5_f64).unwrap();
    let actual = ry(0.25_f64).unwrap();
    let x =
    frobenius_distance(
    2,
    target.as_flattened(),
    actual.as_flattened()).unwrap(,
    );
    println!("{:.6}", x);
    check("### `frobenius_distance`\n", "\n### ", 0);
}

#[test]
fn readme_example_phase_invariant_distance() {
    use ricemath_unitary::{phase_invariant_distance, ry};

    let target = ry(0.5_f64).unwrap();
    let actual = ry(0.25_f64).unwrap();
    let x =
    phase_invariant_distance(
    2,
    target.as_flattened(),
    actual.as_flattened()).unwrap(,
    );
    println!("{:.6}", x);
    check("### `phase_invariant_distance`\n", "\n### ", 0);
}

#[test]
fn readme_example_zyz_angles() {
    use ricemath_unitary::{u3, zyz_angles};

    let u = u3(0.5_f64, 0.25, -0.125).unwrap();
    let e = zyz_angles(&u).unwrap();
    println!(
    "{:.6} {:.6} {:.6} {:.6}",
    e.theta,
    e.phi,
    e.lambda,
    e.phase,
    );
    check("### `zyz_angles`\n", "\n### ", 0);
}

#[test]
fn readme_example_u3_angles() {
    use ricemath_unitary::{u3, u3_angles};

    let u = u3(0.5_f64, 0.25, -0.125).unwrap();
    let e = u3_angles(&u).unwrap();
    println!(
    "{:.6} {:.6} {:.6} {:.6}",
    e.theta,
    e.phi,
    e.lambda,
    e.phase,
    );
    check("### `u3_angles`\n", "\n### ", 0);
}

#[test]
fn readme_example_zxz_angles() {
    use ricemath_unitary::{u3, zxz_angles};

    let u = u3(0.5_f64, 0.25, -0.125).unwrap();
    let e = zxz_angles(&u).unwrap();
    println!(
    "{:.6} {:.6} {:.6} {:.6}",
    e.theta,
    e.phi,
    e.lambda,
    e.phase,
    );
    check("### `zxz_angles`\n", "\n### ", 0);
}

#[test]
fn readme_example_weyl_chamber() {
    use ricemath_unitary::weyl_chamber;

    let r = weyl_chamber([0.3_f64, -0.1, -0.4, 0.2]).unwrap();
    println!("{:.6} {:.6} {:.6} {}", r.c[0], r.c[1], r.c[2], r.count);
    check("### `weyl_chamber`\n", "\n### ", 0);
}

#[test]
fn readme_example_weyl_coordinates() {
    use ricemath_unitary::{canonical_gate, weyl_coordinates};

    let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let c = weyl_coordinates(&u).unwrap();
    println!("{:.6} {:.6} {:.6}", c[0], c[1], c[2]);
    check("### `weyl_coordinates`\n", "\n### ", 0);
}

#[test]
fn readme_example_makhlin_invariants() {
    use ricemath_unitary::{canonical_gate, makhlin_invariants};

    let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let g = makhlin_invariants(&u).unwrap();
    println!("{:.6} {:.6} {:.6}", g[0], g[1], g[2]);
    check("### `makhlin_invariants`\n", "\n### ", 0);
}

#[test]
fn readme_example_makhlin_from_weyl() {
    use ricemath_unitary::makhlin_from_weyl;

    let g = makhlin_from_weyl([0.5_f64, 0.25, -0.125]).unwrap();
    println!("{:.6} {:.6} {:.6}", g[0], g[1], g[2]);
    check("### `makhlin_from_weyl`\n", "\n### ", 0);
}

#[test]
fn readme_example_kak_decompose() {
    use ricemath_unitary::{canonical_gate, kak_decompose};

    let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let k = kak_decompose(&u).unwrap();
    println!("{:.6} {:.6} {:.6} {:.6}", k.c[0], k.c[1], k.c[2], k.phase);
    check("### `kak_decompose`\n", "\n### ", 0);
}

#[test]
fn readme_example_kron_factor() {
    use ricemath_unitary::{kron, kron_factor, rx, ry};

    let u = kron(&rx(0.5_f64).unwrap(), &ry(0.25_f64).unwrap()).unwrap();
    let f = kron_factor(&u).unwrap();
    println!("{:.6} {:.6} {:.6}", f.phase, f.a[0][0].re, f.b[0][0].re);
    check("### `kron_factor`\n", "\n### ", 0);
}

#[test]
fn readme_number_types() {
    use ricemath_unitary::{canonical_gate, weyl_coordinates};

    let u = canonical_gate(0.5_f32, 0.25, 0.125).unwrap();
    let c = weyl_coordinates(&u).unwrap();
    println!("{:.5} {:.5} {:.5}", c[0], c[1], c[2]);
    assert!((c[0] - 0.5).abs() < 1e-5 && (c[1] - 0.25).abs() < 1e-5);
    assert!((c[2] - 0.125).abs() < 1e-5);
    check("## Number types\n", "\n## ", 0);
}

#[test]
fn readme_handle_errors() {
    use ricemath_unitary::{Error, canonical_gate, kron_factor, rx};

    let bad = rx(f64::NAN);
    assert!(matches!(
        bad,
        Err(Error::InvalidInput { name: "theta", .. })
    ));
    let entangling = canonical_gate(0.5_f64, 0.25, 0.125).unwrap();
    assert!(matches!(
        kron_factor(&entangling),
        Err(Error::NoValue { .. })
    ));
}

/// The text without indentation and empty lines, so a block matches its test body.
fn flat(text: &str) -> String {
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    lines.collect::<Vec<_>>().join("\n")
}

#[test]
fn every_readme_rust_block_is_a_test() {
    let tests = flat(THIS);
    // The Call blocks of the function sections show a signature: they are not programs.
    let blocks: Vec<&str> = README
        .split("```rust\n")
        .skip(1)
        .filter(|b| !b.trim_start().starts_with("pub fn"))
        // The import line of the Install section is one line and has nothing to run.
        .filter(|b| b.split("```").next().unwrap().lines().count() > 1)
        .collect();
    // Two quick start programs, 26 function examples, the error example and the f32 example.
    assert_eq!(blocks.len(), 30);
    for block in blocks {
        let body = flat(block.split("```").next().unwrap());
        assert!(tests.contains(&body), "block without a test:\n{body}");
    }
}

#[test]
fn readme_sections_are_in_order() {
    let marks = [
        "# ricemath-unitary\n",
        "**Languages:**",
        "## Install",
        "## Quick start",
        "## Functions",
        "\n## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
        "<!-- user-page -->",
    ];
    let at: Vec<usize> = marks.iter().map(|m| README.find(m).unwrap()).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{at:?}");
}

#[test]
fn function_index_lists_every_root_function() {
    let index = README.split("**Function index**").nth(1).unwrap();
    let index = index.split("\n### ").next().unwrap();
    let mut count = 0;
    for item in LIB.split("\npub use ").skip(1) {
        let item = item.split(';').next().unwrap();
        let names = item.split_once("::").unwrap().1;
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            // Types and constants start with a capital letter.
            if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                count += 1;
                assert!(
                    index.contains(&format!("\n- [`{name}`](#{name}): returns ")),
                    "{name}"
                );
            }
        }
    }
    let rows = index.lines().filter(|l| l.starts_with("- [`")).count();
    assert_eq!(rows, count);
}

/// The quoted strings of the value that starts at `key = `, up to `end`.
fn strings<'a>(text: &'a str, key: &str, end: &str) -> Vec<&'a str> {
    let value = text.split(&format!("\n{key} = ")).nth(1).unwrap();
    let value = value.split(end).next().unwrap();
    value.split('"').skip(1).step_by(2).collect()
}

#[test]
fn package_metadata_is_within_limits() {
    let description = strings(MANIFEST, "description", "\n")[0];
    assert!(description.len() <= 200, "{}", description.len());
    let keywords = strings(MANIFEST, "keywords", "\n");
    assert!((1..=5).contains(&keywords.len()));
    assert!(keywords.iter().all(|k| k.len() <= 20));
    let slugs = [
        "science",
        "mathematics",
        "no-std",
        "embedded",
        "simulation",
        "algorithms",
    ];
    let categories = strings(MANIFEST, "categories", "\n");
    assert!(!categories.is_empty() && categories.iter().all(|c| slugs.contains(c)));

    let repository = strings(METADATA, "description", "\n")[0];
    assert!(repository.len() <= 350, "{}", repository.len());
    let topics = strings(METADATA, "topics", "]");
    assert!((1..=20).contains(&topics.len()));
    let topic_char = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    assert!(topics.iter().all(|t| t.chars().all(topic_char)));
    let phrases = strings(METADATA, "search_phrases", "]");
    assert!((10..=20).contains(&phrases.len()));
}

#[cfg(test)]
mod common;

#[test]
fn every_guide_has_sections_and_a_test_for_each_rust_block() {
    // Given the README guide links, when each page is read, then its sections and runnable blocks exist.
    let tests = flat(THIS);
    for path in guide_pages() {
        if path.file_name().unwrap() == "index.md" {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        let page = std::fs::read_to_string(&path).unwrap();
        for section in [
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(section), "{name}: missing {section}");
        }
        let mut blocks = 0;
        for block in page.split("```rust\n").skip(1) {
            blocks += 1;
            let body = flat(block.split("```").next().unwrap());
            let test_name = format!("fn {}_block_{blocks}() {{", name.replace('-', "_"));
            let test = tests.split(&test_name).nth(1).unwrap_or_else(|| {
                panic!("{name}: missing {test_name}");
            });
            let test = test.split("#[test]").next().unwrap();
            assert!(
                test.contains(&body),
                "{name}: block differs from its test:\n{body}"
            );
        }
        assert!(blocks > 0, "{name}: no runnable example");
    }
}

#[test]
fn euler_angles_of_a_single_qubit_gate_block_1() {
    use ricemath_unitary::{u3, u3_angles, zxz_angles, zyz_angles};

    let u = u3(0.5_f64, 0.25, -0.125).unwrap(); // radians
    let zyz = zyz_angles(&u).unwrap();
    let zxz = zxz_angles(&u).unwrap();
    let angles = u3_angles(&u).unwrap();
    println!("ZYZ (rad): {zyz:?}; ZXZ (rad): {zxz:?}");
    println!("U3 (rad): {angles:?}");
    assert!((angles.theta - 0.5).abs() <= 32.0 * f64::EPSILON);
}

#[test]
fn build_quantum_gate_matrices_block_1() {
    use ricemath_unitary::{canonical_gate, kron, rx, ry, rz, u3};

    let x = rx(0.5_f64).unwrap(); // radians
    let y = ry(0.25_f64).unwrap();
    let z = rz(-0.125_f64).unwrap();
    let single = u3(0.5_f64, 0.25, -0.125).unwrap();
    let pair = kron(&x, &y).unwrap();
    let can = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    println!("Rx: {x:?}; Ry: {y:?}; Rz: {z:?}; U3: {single:?}");
    println!("tensor product: {pair:?}; canonical gate: {can:?}");
    assert!(rx(f64::NAN).is_err());
}

#[test]
fn kak_decomposition_of_a_two_qubit_gate_block_1() {
    use ricemath_unitary::{canonical_gate, kak_decompose};

    let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap(); // radians
    let k = kak_decompose(&u).unwrap();
    println!("coordinates (rad): {:?}; phase (rad): {}", k.c, k.phase);
    println!("left local gates: {:?}, {:?}", k.a0, k.a1);
    println!("right local gates: {:?}, {:?}", k.b0, k.b1);
    for (got, want) in k.c.into_iter().zip([0.5, 0.25, -0.125]) {
        assert!((got - want).abs() <= 32.0 * f64::EPSILON);
    }
}

#[test]
fn weyl_chamber_coordinates_and_makhlin_invariants_block_1() {
    use ricemath_unitary::{
        canonical_gate, makhlin_from_weyl, makhlin_invariants, weyl_coordinates,
    };

    let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap(); // radians
    let c = weyl_coordinates(&u).unwrap();
    let g = makhlin_invariants(&u).unwrap();
    let from_c = makhlin_from_weyl(c).unwrap();
    println!("Weyl coordinates (rad): {c:?}; Makhlin invariants: {g:?}");
    for (a, b) in g.into_iter().zip(from_c) {
        assert!((a - b).abs() <= 32.0 * f64::EPSILON);
    }
}

#[test]
fn average_gate_fidelity_and_unitary_distance_block_1() {
    use ricemath_unitary::{
        average_gate_fidelity, average_gate_infidelity, frobenius_distance,
        phase_invariant_distance, process_fidelity, ry,
    };

    let target = ry(0.5_f64).unwrap(); // radians
    let actual = ry(0.25_f64).unwrap();
    let u = target.as_flattened(); // row-major slice
    let v = actual.as_flattened();
    let process = process_fidelity(2, u, v).unwrap();
    let average = average_gate_fidelity(2, u, v).unwrap();
    let infidelity = average_gate_infidelity(2, u, v).unwrap();
    let distance = frobenius_distance(2, u, v).unwrap();
    let phase_free = phase_invariant_distance(2, u, v).unwrap();
    println!("process: {process}; average: {average}; infidelity: {infidelity}");
    println!("Frobenius: {distance}; phase invariant: {phase_free}");
    assert!((average + infidelity - 1.0).abs() <= 32.0 * f64::EPSILON);
}

/// Read documentation paths from the checkout so new pages are checked automatically.
fn guide_pages() -> Vec<std::path::PathBuf> {
    std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/guide"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect()
}

/// Extract inline Markdown destinations used by the README and guides.
fn links(text: &str) -> impl Iterator<Item = &str> {
    text.split("](")
        .skip(1)
        .map(|tail| tail.split(')').next().unwrap())
}

fn repository_file(from: &std::path::Path, link: &str) -> bool {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = link.split('#').next().unwrap();
    let path = if target.is_empty() {
        from.to_path_buf()
    } else {
        from.parent().unwrap().join(target)
    };
    !std::path::Path::new(target).is_absolute()
        && path
            .canonicalize()
            .is_ok_and(|path| path.starts_with(root.canonicalize().unwrap()) && path.is_file())
}

#[test]
fn readme_and_guide_links_resolve_to_repository_files() {
    // Given README and every guide, when links are resolved, then each targets a repository file.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = guide_pages();
    pages.push(root.join("README.md"));
    for path in pages {
        let text = std::fs::read_to_string(&path).unwrap();
        let is_readme = path.file_name().unwrap() == "README.md";
        for link in links(&text) {
            if !is_readme {
                assert!(repository_file(&path, link), "{}: {link}", path.display());
                continue;
            }
            // The README uses absolute links, so that the page works on crates.io.
            let Some(local) = link.strip_prefix(BASE) else {
                assert!(
                    link.starts_with('#') || link.starts_with("https://"),
                    "{link}"
                );
                continue;
            };
            // The Languages line is fixed by the page check and links to other pages.
            if !text
                .lines()
                .any(|l| l.starts_with("**Languages:**") && l.contains(link))
            {
                assert!(repository_file(&path, local), "{local}");
            }
        }
    }
}

#[test]
fn link_checks_reject_missing_external_and_escaping_targets() {
    // Given invalid destinations, when checked, then missing, remote and outside files fail.
    let from = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"));
    for link in [
        "docs/guide/missing.md",
        "https://example.invalid",
        "/etc/passwd",
        "docs/",
    ] {
        assert!(!repository_file(from, link), "{link}");
    }
    assert!(repository_file(
        from,
        "docs/guide/../guide/index.md#which-function-do-i-need"
    ));
    assert!(repository_file(from, "#function-index"));
}

#[test]
fn guide_index_covers_readme_tasks_and_maps_questions() {
    // Given README task groups, when the index is read, then every group and guide is reachable.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let tasks = README.split("**Guides by task**").nth(1).unwrap();
    let tasks = tasks.split("**Function index**").next().unwrap();
    let tasks = tasks
        .lines()
        .filter(|line| line.starts_with("- ["))
        .collect::<Vec<_>>()
        .join("\n");
    let map = index.split("## Which function do I need?").nth(1).unwrap();
    for link in links(&tasks) {
        let name = link
            .strip_prefix(BASE)
            .unwrap()
            .strip_prefix("docs/guide/")
            .unwrap();
        assert!(
            links(&index).any(|target| target == name),
            "{name}: missing task"
        );
        assert!(
            links(map).any(|target| target == name),
            "{name}: missing question"
        );
    }
    for path in guide_pages() {
        if path.file_name().unwrap() != "index.md" {
            let name = path.file_name().unwrap().to_str().unwrap();
            assert!(
                links(&index).any(|target| target == name),
                "{name}: unlisted guide"
            );
        }
    }
    assert!(map.contains('?') && map.contains("tensor") && map.contains("Cartan"));
}
