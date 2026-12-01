//! Regression checks for the public-function rustdoc gate.
#[cfg(test)]
mod common;

use std::io::Write;
use std::process::{Command, Output, Stdio};

const SECTIONS: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

fn check(source: &str) -> Output {
    let mut child = Command::new("python3")
        .args(["-I", "-c", "import runpy, sys; m = runpy.run_path('tools/lint/check_fn_docs.py'); e = m['check_source']('sample.rs', sys.stdin.read()); print('\\n'.join(e)); sys.exit(bool(e))"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start documentation check");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(source.as_bytes())
        .expect("write source");
    child
        .wait_with_output()
        .expect("finish documentation check")
}

#[test]
fn missing_sections_report_function_and_line() {
    // Given an undocumented public function, when checked, then all missing sections are reported.
    let result = check("pub fn missing() {}\n");
    assert_eq!(result.status.code(), Some(1));
    let text = String::from_utf8(result.stdout).expect("UTF-8 diagnostics");
    assert!(text.contains("sample.rs:1: missing"));
    for section in ["# Usage", "# Examples", "# See also"] {
        assert!(text.contains(section), "{text}");
    }
    assert!(!text.contains("# Errors"));
}

#[test]
fn result_returns_require_errors_but_result_arguments_do_not() {
    // Given multiline Result returns, when checked, then Errors is required only for the return.
    for returned in ["Result<(), Error>", "core::result::Result<(), Error>"] {
        let source = format!("{SECTIONS}pub fn fallible(\n)\n -> {returned}\n{{}}\n");
        let result = check(&source);
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stdout).contains("# Errors"));
        assert!(check(&format!("/// # Errors\n{source}")).status.success());
    }
    assert!(
        check(&format!("{SECTIONS}pub fn consume(x: Result<(), E>) {{}}"))
            .status
            .success()
    );
}

#[test]
fn attributes_and_const_methods_keep_their_docs() {
    // Given attached docs and nested attributes, when checked, then public methods pass.
    let source = format!(
        "impl C {{\n{SECTIONS}#[cfg_attr(feature = \"std\", must_use)]\n#[inline]\npub const fn new() -> Self {{}}\n}}"
    );
    assert!(check(&source).status.success());
    assert_eq!(
        check("impl C {\n pub const fn new() -> Self {}\n}")
            .status
            .code(),
        Some(1)
    );
}

#[test]
fn unrelated_docs_comments_and_strings_do_not_count() {
    // Given comments, strings and detached docs, when checked, then only actual functions count.
    let source = "/* nested /* comment */\npub fn fake() {}\n*/\nconst S: &str = r##\"\npub fn fake() {}\n\"##;\npub(crate) fn internal() {}\n// pub fn fake() {}\n";
    assert!(check(source).status.success());
    assert_eq!(
        check(&format!("{SECTIONS}struct Other;\npub fn missing() {{}}"))
            .status
            .code(),
        Some(1)
    );
    let fenced =
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}";
    assert_eq!(check(fenced).status.code(), Some(1));
}

#[test]
fn crate_and_gate_enforce_function_documentation() {
    // Given the crate and gate, when checked, then section and broken-link checks are enabled.
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run documentation check");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("python3 -I tools/lint/check_fn_docs.py"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
}
