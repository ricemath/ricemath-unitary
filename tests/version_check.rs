//! The gate compares the Python package version with the crate version.

use std::process::Command;

/// True when `python3` cannot start; the test then skips with a reason.
fn python3_missing() -> bool {
    let missing = Command::new("python3").arg("--version").output().is_err();
    if missing {
        eprintln!("skipped: python3 is not installed");
    }
    missing
}

fn check_versions(arguments: &[&str]) -> bool {
    Command::new("python3")
        .args(["-I", "tools/check_versions.py"])
        .args(arguments)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .is_ok_and(|status| status.success())
}

/// Given the head, when the check and its self-test run, then both pass; the self-test holds a
/// Python version that differs from the crate version, which the check must reject.
#[test]
fn python_version_equals_the_crate_version() {
    if python3_missing() {
        return;
    }
    assert!(check_versions(&[]));
    assert!(check_versions(&["--self-test"]));
}

/// Given the gate script, when it is read, then it runs the check.
#[test]
fn gate_runs_the_version_check() {
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("\npython3 -I tools/check_versions.py\n"));
}
