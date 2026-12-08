//! Runs every Rust block of the documentation pages and checks the README and package metadata.

const README: &str = include_str!("../README.md");
const MANIFEST: &str = include_str!("../Cargo.toml");
const METADATA: &str = include_str!("../docs/metadata.toml");
const LIB: &str = include_str!("../src/lib.rs");
const THIS: &str = include_str!("doc_examples.rs");

#[test]
fn readme_quick_start() {
    use ricemath_unitary::{ry, zyz_angles};

    // Any 2 x 2 unitary matrix; here the rotation Ry(0.3).
    let u = ry(0.3_f64).unwrap();
    let e = zyz_angles(&u).unwrap();
    // u = e^(i phase) Rz(phi) Ry(theta) Rz(lambda)
    println!("theta {} phi {}", e.theta, e.phi);
    println!("lambda {} phase {}", e.lambda, e.phase);
    assert!((e.theta - 0.3).abs() < 1e-14);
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

#[test]
fn readme_use_f32() {
    use ricemath_unitary::{canonical_gate, weyl_coordinates};

    let u = canonical_gate(0.5_f32, 0.25, 0.125).unwrap();
    let c = weyl_coordinates(&u).unwrap();
    assert!((c[0] - 0.5).abs() < 1e-5 && (c[1] - 0.25).abs() < 1e-5);
    assert!((c[2] - 0.125).abs() < 1e-5);
}

/// The text without indentation and empty lines, so a block matches its test body.
fn flat(text: &str) -> String {
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    lines.collect::<Vec<_>>().join("\n")
}

#[test]
fn every_readme_rust_block_is_a_test() {
    let tests = flat(THIS);
    let blocks: Vec<&str> = README.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 3);
    for block in blocks {
        let body = flat(block.split("```").next().unwrap());
        assert!(tests.contains(&body), "block without a test:\n{body}");
    }
}

#[test]
fn readme_sections_are_in_order() {
    let marks = [
        "# ricemath-unitary\n",
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Function index",
        "## Handle errors and input rules",
        "## Use f32 or f64",
        "## Accuracy and validation",
        "## Citations and licence",
    ];
    let at: Vec<usize> = marks.iter().map(|m| README.find(m).unwrap()).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{at:?}");
}

#[test]
fn function_index_lists_every_root_function() {
    let index = README.split("## Function index").nth(1).unwrap();
    let index = index.split("\n## ").next().unwrap();
    let mut count = 0;
    for item in LIB.split("\npub use ").skip(1) {
        let item = item.split(';').next().unwrap();
        let names = item.split_once("::").unwrap().1;
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            // Types and constants start with a capital letter.
            if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                count += 1;
                assert!(index.contains(&format!("\n| `{name}` |")), "{name}");
            }
        }
    }
    let rows = index.lines().filter(|l| l.starts_with("| `")).count();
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
        for link in links(&text) {
            // Perl has no document yet, so the README links its folder.
            let ok = link == "perl/" || repository_file(&path, link);
            assert!(ok, "{}: {link}", path.display());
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
    let tasks = README.split("## What you can calculate").nth(1).unwrap();
    let tasks = tasks.split("\n## ").next().unwrap();
    let tasks = tasks
        .lines()
        .filter(|line| line.starts_with("- "))
        .collect::<Vec<_>>()
        .join("\n");
    let map = index.split("## Which function do I need?").nth(1).unwrap();
    for link in links(&tasks) {
        let name = link.strip_prefix("docs/guide/").unwrap();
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
