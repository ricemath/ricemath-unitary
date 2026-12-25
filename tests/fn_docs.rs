//! Regression checks for the public-function rustdoc gate.
#[cfg(test)]
mod common;
#[cfg(unix)]
mod tool_present;

#[cfg(unix)]
use std::io::Write;
#[cfg(unix)]
use std::process::{Command, Output, Stdio};

#[cfg(unix)]
const SECTIONS: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

#[cfg(unix)]
fn check(source: &str) -> Option<Output> {
    if !tool_present::tool_present("python3", "--version") {
        return None;
    }
    let child = Command::new("python3")
        .args(["-I", "-c", "import runpy, sys; m = runpy.run_path('tools/lint/check_fn_docs.py'); e = m['check_source']('sample.rs', sys.stdin.read()); print('\\n'.join(e)); sys.exit(bool(e))"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let Ok(mut child) = child else {
        eprintln!("SKIP: python3 could not start the documentation checker");
        return None;
    };
    let mut input = child.stdin.take().expect("stdin");
    input.write_all(source.as_bytes()).expect("write source");
    drop(input);
    Some(
        child
            .wait_with_output()
            .expect("finish documentation check"),
    )
}

#[cfg(unix)]
#[test]
fn missing_sections_report_function_and_line() {
    // Given an undocumented public function, when checked, then all missing sections are reported.
    let Some(result) = check("pub fn missing() {}\n") else {
        return;
    };
    assert_eq!(result.status.code(), Some(1));
    let text = String::from_utf8(result.stdout).expect("UTF-8 diagnostics");
    assert!(text.contains("sample.rs:1: missing"));
    for section in ["# Usage", "# Examples", "# See also"] {
        assert!(text.contains(section), "{text}");
    }
    assert!(!text.contains("# Errors"));
}

#[cfg(unix)]
#[test]
fn result_returns_require_errors_but_result_arguments_do_not() {
    // Given multiline Result returns, when checked, then Errors is required only for the return.
    for returned in ["Result<(), Error>", "core::result::Result<(), Error>"] {
        let source = format!("{SECTIONS}pub fn fallible(\nx: [T; 4])\n -> {returned}\n{{}}\n");
        let Some(result) = check(&source) else {
            return;
        };
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stdout).contains("# Errors"));
        let Some(valid) = check(&format!("/// # Errors\n{source}")) else {
            return;
        };
        assert!(valid.status.success());
    }
    let source = format!("{SECTIONS}pub fn consume(x: fn() -> Result<(), E>) {{}}");
    let Some(valid) = check(&source) else {
        return;
    };
    assert!(valid.status.success());
}

#[cfg(unix)]
#[test]
fn attributes_and_const_methods_keep_their_docs() {
    // Given attached docs and nested attributes, when checked, then public methods pass.
    let source = format!(
        "impl C {{\n{SECTIONS}#[cfg_attr(feature = \"std\", must_use)]\n#[inline]\npub const fn new() -> Self {{}}\n}}"
    );
    let Some(valid) = check(&source) else {
        return;
    };
    assert!(valid.status.success());
    let Some(missing) = check("impl C {\n pub const fn new() -> Self {}\n}") else {
        return;
    };
    assert_eq!(missing.status.code(), Some(1));
}

#[cfg(unix)]
#[test]
fn unrelated_docs_comments_and_strings_do_not_count() {
    // Given comments, strings and detached docs, when checked, then only actual functions count.
    let source = "/* nested /* comment */\npub fn fake() {}\n*/\nconst S: &str = r##\"\npub fn fake() {}\n\"##;\npub(crate) fn internal() {}\n// pub fn fake() {}\n";
    let Some(valid) = check(source) else {
        return;
    };
    assert!(valid.status.success());
    let Some(detached) = check(&format!("{SECTIONS}struct Other;\npub fn missing() {{}}")) else {
        return;
    };
    assert_eq!(detached.status.code(), Some(1));
    let fenced =
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}";
    let Some(invalid) = check(fenced) else {
        return;
    };
    assert_eq!(invalid.status.code(), Some(1));
}

#[test]
fn rx_states_numeric_policy_and_missing_locator() {
    // Given the rx docs, when read, then the f32 policy is stated and the locator stays missing.
    let s = include_str!("../src/gates.rs");
    let doc = &s
        [s.find("/// The rotation `Rx(theta)").expect("rx doc")..s.find("pub fn rx<").expect("rx")];
    assert!(doc.contains("Numeric policy") && doc.contains("`f32`") && doc.contains("radians"));
    assert!(doc.contains("locator in a\n/// source text is `missing`"));
}

#[cfg(unix)]
#[test]
fn crate_and_gate_enforce_function_documentation() {
    // Given the crate and gate, when checked, then section and broken-link checks are enabled.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let Ok(result) = result else {
        eprintln!("SKIP: python3 could not start the documentation checker");
        return;
    };
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("python3 -I tools/lint/check_fn_docs.py"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
}
