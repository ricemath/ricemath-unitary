//! Checks the printed result of each Rust example of docs/pages/examples.md.
//! The page names the result of each example; a changed number in the page makes this test fail.

use std::path::Path;

use ricemath_unitary::{
    Complex, average_gate_fidelity, canonical_gate, kron, rx, ry, weyl_coordinates,
};

/// Heading of example A, the pulse fidelity.
const HEAD_A: &str = "Check a pulse against the target gate";
/// Heading of example B, the class of a two-qubit gate.
const HEAD_B: &str = "Find the class of a two-qubit gate";
/// Heading of example C, the entries of a two-qubit product.
const HEAD_C: &str = "Read the entries of a product of two gates";

fn flat(m: &[[Complex<f64>; 2]; 2]) -> Vec<Complex<f64>> {
    m.iter().flatten().copied().collect()
}

/// Result of example A: the fidelity of a pulse that turns by 0.31 rad against the target of 0.30 rad.
fn printed_a() -> String {
    let target = flat(&rx(0.30_f64).unwrap());
    let pulse = flat(&rx(0.31_f64).unwrap());
    let f = average_gate_fidelity(2, &target, &pulse).unwrap();
    format!("average gate fidelity {f:.6}\n")
}

/// Result of example B: the three Weyl chamber coordinates of a canonical gate.
fn printed_b() -> String {
    let g = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let c = weyl_coordinates(&g).unwrap();
    format!("weyl {:.6} {:.6} {:.6}\n", c[0], c[1], c[2])
}

/// Result of example C: two entries of the Kronecker product of Rx(0.5) and Ry(0.25).
fn printed_c() -> String {
    let m = kron(&rx(0.5_f64).unwrap(), &ry(0.25_f64).unwrap()).unwrap();
    format!("entry 0,0 {:.6} entry 3,3 {:.6}\n", m[0][0].re, m[3][3].re)
}

/// The text block that follows the heading `## <heading>` of the page, or None.
fn block_after(page: &str, heading: &str) -> Option<String> {
    let start = page.find(&format!("## {heading}\n"))?;
    let rest = &page[start..];
    let open = rest.find("```text\n")? + "```text\n".len();
    let body = &rest[open..];
    let close = body.find("```")?;
    Some(body[..close].to_string())
}

/// True when the page block under the heading has the same lines as the printed result.
fn matches(page: &str, heading: &str, printed: &str) -> bool {
    match block_after(page, heading) {
        Some(block) => block.trim() == printed.trim(),
        None => false,
    }
}

/// The page text, or None when the folder docs/pages is not in this copy of the repository.
fn page_text() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        println!("docs/pages is not in this copy: the worked examples check is skipped");
        return None;
    }
    let text = std::fs::read_to_string(root.join("docs/pages/examples.md"))
        .expect("docs/pages/examples.md must exist");
    Some(text)
}

#[test]
fn page_results_match_the_code() {
    let Some(page) = page_text() else { return };
    assert!(
        matches(&page, HEAD_A, &printed_a()),
        "example A differs: {}",
        printed_a()
    );
    assert!(
        matches(&page, HEAD_B, &printed_b()),
        "example B differs: {}",
        printed_b()
    );
    assert!(
        matches(&page, HEAD_C, &printed_c()),
        "example C differs: {}",
        printed_c()
    );
}

#[test]
fn wrong_number_in_page_fails() {
    let Some(page) = page_text() else { return };
    let wrong = page.replacen(
        &printed_a()
            .trim()
            .trim_start_matches("average gate fidelity ")
            .to_string(),
        "0.999900",
        1,
    );
    assert_ne!(wrong, page, "the test must change a number of the page");
    assert!(
        !matches(&wrong, HEAD_A, &printed_a()),
        "a wrong number must fail the check"
    );
}
