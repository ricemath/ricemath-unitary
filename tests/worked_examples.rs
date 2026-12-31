//! Runs the Rust code of the worked examples in docs/pages/examples.md and checks each printed line.

use ricemath_unitary::{Complex, average_gate_fidelity, canonical_gate, kron, rx, ry, weyl_coordinates};

/// Read the page at run time. When the docs folder is not in the packaged crate, say so and pass.
fn page() -> Option<String> {
    let path = format!("{}/docs/pages/examples.md", env!("CARGO_MANIFEST_DIR"));
    match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(_) => {
            println!("worked_examples: docs/pages/examples.md not in this crate; skipped");
            None
        }
    }
}

/// The page must hold this printed line in a text block of its own.
fn expect_printed(text: &str, line: &str) {
    let block = format!("```text\n{line}\n```");
    assert!(text.contains(&block), "page lacks printed result: {line}");
}

fn flat(m: &[[Complex<f64>; 2]; 2]) -> Vec<Complex<f64>> {
    m.iter().flatten().copied().collect()
}

#[test]
fn pulse_fidelity_example() {
    let Some(text) = page() else { return };
    let target = flat(&rx(0.30_f64).unwrap());
    let pulse = flat(&rx(0.31_f64).unwrap());
    let f = average_gate_fidelity(2, &target, &pulse).unwrap();
    expect_printed(&text, &format!("average gate fidelity {f:.6}"));
}

#[test]
fn weyl_class_example() {
    let Some(text) = page() else { return };
    let g = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let c = weyl_coordinates(&g).unwrap();
    expect_printed(&text, &format!("weyl {:.6} {:.6} {:.6}", c[0], c[1], c[2]));
}

#[test]
fn kron_entries_example() {
    let Some(text) = page() else { return };
    let m = kron(&rx(0.5_f64).unwrap(), &ry(0.25_f64).unwrap()).unwrap();
    expect_printed(
        &text,
        &format!("entry 0,0 {:.6} entry 3,3 {:.6}", m[0][0].re, m[3][3].re),
    );
}

#[test]
fn every_example_is_checked() {
    let Some(text) = page() else { return };
    assert_eq!(text.matches("```rust\n").count(), 3);
    assert_eq!(text.matches("```python\n").count(), 3);
    assert_eq!(text.matches("```text\n").count(), 3);
}
