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
        "# ricemath-unitary:",
        "## What you can compute",
        "## Install the crate",
        "## Function index",
        "## Handle errors and input rules",
        "## Use f32 or f64",
        "## Use without std",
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
    let mut pages = 0;
    for link in README.split("(docs/guide/").skip(1) {
        let name = link.split(')').next().unwrap();
        let path = format!("{}/docs/guide/{name}", env!("CARGO_MANIFEST_DIR"));
        let page = std::fs::read_to_string(&path).unwrap();
        for section in ["## Inputs", "## Errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(page.contains(section), "{name}: missing {section}");
        }
        let mut blocks = 0;
        for block in page.split("```rust\n").skip(1) {
            let body = flat(block.split("```").next().unwrap());
            assert!(tests.contains(&body), "{name}: block without a test:\n{body}");
            blocks += 1;
        }
        assert!(blocks > 0, "{name}: no runnable example");
        pages += 1;
    }
    assert!((4..=6).contains(&pages));
}
