//! `tools/lint.sh` picks the languages of a branch, exits 1 with a name on a finding, and fails on a missing tool.
//! The test uses a temporary git repository and a small PATH with fake linters, so it needs no real tool.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The folder is not in the unpacked crate file: the test says so and passes.
fn script_text() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("lint_script: no tools/ folder here (unpacked crate), test skipped");
        return None;
    }
    Some(
        fs::read_to_string(root.join("tools/lint.sh"))
            .expect("tools/lint.sh is missing or not readable"),
    )
}

fn run(dir: &Path, cmd: &str, args: &[&str], path: &str, go_rc: &str) -> Output {
    Command::new(cmd)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir.join("home"))
        .env("GO_RC", go_rc)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .expect("cannot start a command")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn make_stub(dir: &Path, name: &str, body: &str) {
    let file = dir.join(name);
    fs::write(&file, format!("#!/bin/sh\n{body}\n")).expect("stub write");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).expect("stub mode");
    }
}

#[test]
fn lint_script_selects_languages_and_reports_findings() {
    let Some(script) = script_text() else { return };
    let dir: PathBuf =
        std::env::temp_dir().join(format!("ricemath-lint-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let stubs = dir.join("stubs");
    fs::create_dir_all(&stubs).expect("mkdir");
    fs::create_dir_all(dir.join("tools")).expect("mkdir");
    fs::create_dir_all(dir.join("home")).expect("mkdir");
    fs::create_dir_all(dir.join("capi")).expect("mkdir");
    fs::create_dir_all(dir.join("go")).expect("mkdir");
    fs::write(dir.join("tools/lint.sh"), script).expect("write script");
    fs::write(dir.join("capi/keep.txt"), "x\n").expect("write");
    fs::write(dir.join("go/keep.txt"), "x\n").expect("write");
    // Fake linters: the Go compiler front end fails when GO_RC is 1; the others pass.
    for name in ["cc", "c++", "gofmt", "golangci-lint"] {
        make_stub(&stubs, name, "exit 0");
    }
    make_stub(
        &stubs,
        "go",
        "echo 'fake finding' >&2; exit \"${GO_RC:-0}\"",
    );
    let path = format!("{}:/usr/bin:/bin", stubs.display());
    let git = |args: &[&str]| run(&dir, "git", args, &path, "0");
    if !git(&["--version"]).status.success() {
        eprintln!("lint_script: no git here, test skipped");
        let _ = fs::remove_dir_all(&dir);
        return;
    }
    assert!(git(&["init", "-q"]).status.success());
    assert!(git(&["add", "-A"]).status.success());
    assert!(git(&["commit", "-q", "-m", "start"]).status.success());
    // A shared branch holds the commit: the branch is clean.
    assert!(
        git(&["update-ref", "refs/remotes/origin/main", "HEAD"])
            .status
            .success()
    );

    // Given a clean branch, no language is named.
    let o = run(&dir, "sh", &["tools/lint.sh"], &path, "0");
    assert!(o.status.success(), "{}", text(&o));
    assert!(!text(&o).contains("lint:"), "{}", text(&o));

    // Given a new file of one language, only this language is linted.
    fs::write(dir.join("capi/new.txt"), "y\n").expect("write");
    let o = run(&dir, "sh", &["tools/lint.sh"], &path, "0");
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("lint: capi is done"), "{}", text(&o));
    assert!(!text(&o).contains("lint: go"), "{}", text(&o));

    // Given a finding, the script exits 1 and names the language.
    fs::write(dir.join("go/new.txt"), "y\n").expect("write");
    let o = run(&dir, "sh", &["tools/lint.sh", "go"], &path, "1");
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("lint: go has findings"), "{}", text(&o));

    // Given a tool that is not installed, the script fails.
    fs::create_dir_all(dir.join("matlab")).expect("mkdir");
    let o = run(&dir, "sh", &["tools/lint.sh", "matlab"], &path, "0");
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(
        text(&o).contains("lint: matlab has findings"),
        "{}",
        text(&o)
    );

    let _ = fs::remove_dir_all(&dir);
}
