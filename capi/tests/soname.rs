//! Linux: the shared library has the SONAME lib<name>.so, so a program linked by full path records the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), String>;

fn library_path() -> Result<PathBuf, String> {
    // The test binary lives under target/<profile>/; the shared library is in target/<profile>/.
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let profile_dir = exe
        .ancestors()
        .find(|dir| {
            matches!(
                dir.file_name().and_then(|name| name.to_str()),
                Some("debug" | "release")
            )
        })
        .ok_or("no profile folder above the test binary")?
        .to_path_buf();
    let lib = profile_dir.join("libricemath_unitary_capi.so");
    if !lib.exists() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let mut build = Command::new(cargo);
        build.args(["build", "--offline", "-p", "ricemath-unitary-capi"]);
        if profile_dir.ends_with("release") {
            build.arg("--release");
        }
        let status = build.status().map_err(|error| error.to_string())?;
        if !status.success() {
            return Err("cargo build of the library failed".to_string());
        }
    }
    if lib.exists() {
        Ok(lib)
    } else {
        Err(format!("shared library missing at {}", lib.display()))
    }
}

fn readelf_dynamic(path: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|error| error.to_string())?;
    if !out.status.success() {
        return Err(format!("readelf -d failed on {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn tagged_value(line: &str) -> Option<String> {
    line.split('[')
        .nth(1)?
        .split(']')
        .next()
        .map(str::to_string)
}

fn soname(dynamic: &str) -> Option<String> {
    dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(tagged_value)
}

fn needed(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(tagged_value)
        .collect()
}

#[test]
fn given_linux_build_when_read_then_soname_is_short_library_name() -> TestResult {
    let lib = library_path()?;
    let dynamic = readelf_dynamic(&lib)?;
    if soname(&dynamic).as_deref() == Some("libricemath_unitary_capi.so") {
        Ok(())
    } else {
        Err(format!("SONAME is {:?}", soname(&dynamic)))
    }
}

#[test]
fn given_program_linked_by_full_path_when_read_then_needed_has_only_short_name() -> TestResult {
    let lib = library_path()?;
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let program = dir.join("smoke");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("include"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()
        .map_err(|error| error.to_string())?;
    let result = if status.success() {
        readelf_dynamic(&program).map(|dynamic| needed(&dynamic))
    } else {
        Err("linking by full path failed".to_string())
    };
    let _ = std::fs::remove_dir_all(&dir);
    let needed = result?;
    if needed
        .iter()
        .any(|name| name == "libricemath_unitary_capi.so")
        && needed.iter().all(|name| !name.contains('/'))
    {
        Ok(())
    } else {
        Err(format!("NEEDED is {needed:?}"))
    }
}
