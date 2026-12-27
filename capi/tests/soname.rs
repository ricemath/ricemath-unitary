//! Linux: the shared library has the SONAME lib<name>.so, so a program linked by full path records the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

fn library_path() -> PathBuf {
    // The test binary lives in target/<profile>/deps/; the shared library is in target/<profile>/.
    let exe = std::env::current_exe().expect("test binary path");
    let profile_dir = exe
        .ancestors()
        .find(|dir| {
            matches!(
                dir.file_name().and_then(|name| name.to_str()),
                Some("debug" | "release")
            )
        })
        .expect("profile folder")
        .to_path_buf();
    let lib = profile_dir.join("libricemath_unitary_capi.so");
    if !lib.exists() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let mut build = Command::new(cargo);
        build.args(["build", "--offline", "-p", "ricemath-unitary-capi"]);
        if profile_dir.ends_with("release") {
            build.arg("--release");
        }
        assert!(
            build.status().expect("cargo runs").success(),
            "cargo build of the library"
        );
    }
    assert!(
        lib.exists(),
        "shared library at {} (test binary {})",
        lib.display(),
        exe.display()
    );
    lib
}

fn needed_entries(path: &Path) -> Vec<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf -d {}", path.display());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| {
            line.split('[')
                .nth(1)?
                .split(']')
                .next()
                .map(str::to_string)
        })
        .collect()
}

fn soname(path: &Path) -> Option<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| {
            line.split('[')
                .nth(1)?
                .split(']')
                .next()
                .map(str::to_string)
        })
}

#[test]
fn given_linux_build_when_read_then_soname_is_short_library_name() {
    let lib = library_path();
    assert_eq!(soname(&lib).as_deref(), Some("libricemath_unitary_capi.so"));
}

#[test]
fn given_program_linked_by_full_path_when_read_then_needed_has_only_short_name() {
    let lib = library_path();
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    let program = dir.join("smoke");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("include"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()
        .expect("cc runs");
    assert!(status.success(), "link by full path");
    let needed = needed_entries(&program);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        needed
            .iter()
            .any(|name| name == "libricemath_unitary_capi.so"),
        "{needed:?}"
    );
    assert!(needed.iter().all(|name| !name.contains('/')), "{needed:?}");
}
