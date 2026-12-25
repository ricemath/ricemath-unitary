//! The gate compares the Python package version with the crate version.

#[cfg(test)]
mod common;
#[cfg(unix)]
mod tool_present;

#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
fn check_versions(arguments: &[&str]) -> Option<bool> {
    if !tool_present::tool_present("python3", "--version") {
        return None;
    }
    Command::new("python3")
        .args(["-I", "tools/check_versions.py"])
        .args(arguments)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .map_or_else(
            |error| {
                eprintln!("SKIP: python3 could not start: {error}");
                None
            },
            |status| Some(status.success()),
        )
}

/// Given the head, when the check and its self-test run, then both pass; the self-test holds a
/// Python version that differs from the crate version, which the check must reject.
#[cfg(unix)]
#[test]
fn python_version_equals_the_crate_version() {
    for arguments in [&[][..], &["--self-test"][..]] {
        let Some(success) = check_versions(arguments) else {
            return;
        };
        assert!(success);
    }
}

/// Given the gate script, when it is read, then it runs the check.
#[test]
fn gate_runs_the_version_check() {
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("\npython3 -I tools/check_versions.py\n"));
}
