//! Regression checks for lint standard v1 enforcement.

#[cfg(test)]
mod common;

#[test]
fn lint_standard_self_test() {
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let Ok(output) = output else {
        eprintln!("SKIP: python3 could not start the lint checker");
        return;
    };
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: self-test ok"));
}
