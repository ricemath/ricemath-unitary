//! Runs the self-test of `tools/gate_scope.py`, which checks the rules of the review gate against
//! `tools/gate.sh`. The crate package has no tools/ folder, so the test passes with a message then.
use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.exists() {
        println!("gate_scope self-test skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            println!("gate_scope self-test skipped: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("run gate_scope.py --self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
    println!("gate_scope self-test: ok");
}
