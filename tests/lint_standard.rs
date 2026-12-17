//! Regression checks for lint standard v1 enforcement.

#[cfg(test)]
mod common;

use std::process::Command;

/// True when `python3` cannot start; the test then skips with a reason.
fn python3_missing() -> bool {
    let missing = Command::new("python3").arg("--version").output().is_err();
    if missing {
        eprintln!("skipped: python3 is not installed");
    }
    missing
}

#[test]
fn lint_standard_self_test() {
    if python3_missing() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the standard-library lint checker");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: self-test ok"));
}
