//! Offline checks for the local platform workflows and the installed wheel replay.
#[cfg(test)]
mod common;

use std::path::Path;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .expect("workflow input exists")
}

/// Removes the NOTICE check block that the c-release workflow adds on top of the pinned template.
/// Every other line must still match the template exactly.
fn without_notice_check(text: &str) -> String {
    let mut out = Vec::new();
    let mut in_block = false;
    for line in text.split_inclusive('\n') {
        if in_block {
            in_block = line.trim() != "PYNOTICE";
            continue;
        }
        if line.contains("<<'PYNOTICE'") {
            in_block = true;
            continue;
        }
        out.push(line);
    }
    out.concat()
}

/// Removes what the c-release workflow adds for the parts list, the build proof and the pkg-config
/// file: four steps, two permission lines and the list in the upload line. Every other line must
/// still match the template exactly.
fn without_proofs(text: &str) -> String {
    const ADDED: [&str; 4] = [
        "      - name: Write the pkg-config file\n",
        "      - name: Parts list\n",
        "      - name: Build proof\n",
        "      - name: Proof of the parts list\n",
    ];
    let mut out = String::new();
    let mut skipping = false;
    for line in text.split_inclusive('\n') {
        if line.starts_with("      - ") {
            skipping = ADDED.contains(&line);
        }
        let rights = matches!(
            line,
            "      id-token: write\n" | "      attestations: write\n"
        );
        if !skipping && !rights {
            out.push_str(&line.replace(" dist/ricemath-unitary-capi.cdx.json", ""));
        }
    }
    out
}

/// Removes the `cp` lines that stage LICENSE-MIT, LICENSE-APACHE and NOTICE in the wheels workflow,
/// which the pinned wheels template does not have.
fn without_licence_copies(text: &str) -> String {
    text.split_inclusive('\n')
        .filter(|line| {
            !(line.trim().starts_with("cp ")
                && line.contains("LICENSE-MIT")
                && line.contains("NOTICE"))
        })
        .collect()
}

fn for_unitary(template: &str) -> String {
    template
        .replace("ricemath-roots", "ricemath-unitary")
        .replace("ricemath_roots", "ricemath_unitary")
        .replace("pyrmathroots", "pyrmathunitary")
}

#[test]
fn given_pinned_templates_when_adapted_then_release_workflows_match() {
    let template = read("docs/sources/ci-template/release-ci.yml");
    let expected = for_unitary(&template).replace("  LIB_REPLAY_EXAMPLE: catalog_results\n", "");
    assert_eq!(read(".github/workflows/release-ci.yml"), expected);
    assert_eq!(
        without_notice_check(&without_proofs(&read(".github/workflows/c-release.yml"))),
        for_unitary(&read("docs/sources/ci-template/c-release.yml"))
            .replace("catalog_results", "fixture_results")
    );
    let doc = read("docs/ci-template.md");
    assert!(doc.contains("15fc77b485c4"));
    for value in [
        "ricemath-unitary",
        "ricemath-unitary-capi",
        "ricemath_unitary_capi",
        "ricemath_unitary.h",
        "ricemath-unitary-wasm",
        "pyrmathunitary",
    ] {
        assert!(doc.contains(&format!("`{value}`")), "missing {value}");
    }
}

#[test]
fn given_wheel_template_when_adapted_then_matrix_and_build_settings_stay() {
    let workflow = without_licence_copies(&read(".github/workflows/wheels.yml"));
    let template = for_unitary(&read("docs/sources/ci-template/wheels.yml"))
        .replace("catalog_results", "fixture_results");
    // The prefix includes the full matrix, images, LF settings, toolchain and maturin build.
    let marker = "          cargo build --locked --release -p";
    let prefix = template.split_once(marker).expect("pilot replay").0;
    assert!(workflow.starts_with(prefix));
    let marker = "      # macOS and Windows:";
    let native = template.split_once(marker).expect("native build").1;
    let native = native
        .split_once("          cargo build --locked --release -p")
        .unwrap()
        .0;
    assert!(workflow.contains(native));
}

#[test]
fn given_built_wheels_when_tested_then_unitary_replay_runs_on_both_routes() {
    let workflow = read(".github/workflows/wheels.yml");
    let build = workflow.split_once("\n  sdist:\n").expect("sdist job").0;
    for required in [
        "LIB_REPLAY_EXAMPLE: fixture_results",
        "--example \"$LIB_REPLAY_EXAMPLE\" > fixture_results.tsv",
        "--test replay binding_fresh_points -- --nocapture > fresh_results.tsv",
        "RICEMATH_UNITARY_BACKEND=pyo3",
        "RICEMATH_UNITARY_RESULTS=",
        "RICEMATH_UNITARY_FRESH_RESULTS=",
        "python/tests/test_replay.py",
    ] {
        let count = build.matches(required).count();
        assert_eq!(
            count,
            if required.starts_with("LIB_REPLAY") {
                1
            } else {
                2
            },
            "{required}"
        );
    }
    assert!(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("python/tests/test_replay.py")
            .is_file()
    );
    for pilot in [
        "catalog",
        "wheel_replay.py",
        "ricemath-roots",
        "pyrmathroots",
    ] {
        assert!(!workflow.contains(pilot), "pilot text: {pilot}");
    }
}

#[test]
fn given_workflow_files_when_checked_then_sdist_uses_shared_builder() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut workflows = 0;
    for entry in std::fs::read_dir(directory).expect("workflow directory") {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "yml") {
            continue;
        }
        let workflow = std::fs::read_to_string(&path).expect("workflow readable");
        assert!(
            !workflow.contains("maturin sdist"),
            "{} runs maturin sdist directly",
            path.display()
        );
        if path.ends_with("wheels.yml") {
            workflows += 1;
            let (_, sdist_job) = workflow.split_once("\n  sdist:\n").expect("sdist job");
            let (sdist_job, _) = sdist_job
                .split_once("\n  freethreaded:")
                .expect("next job after sdist");
            assert!(sdist_job.contains("bash tools/python/build_sdist.sh \"$PWD/sdist-out\""));
            assert!(!sdist_job.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
            assert!(workflow.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
        }
    }
    assert_eq!(workflows, 1);
}

#[test]
fn given_all_workflows_when_checked_then_actions_are_local_and_portable() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for entry in std::fs::read_dir(directory).expect("workflow directory") {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "yml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(forbidden), "{}: {forbidden}", path.display());
        }
        for line in text.lines() {
            let line = line.trim().trim_start_matches("- ");
            if let Some(action) = line.strip_prefix("uses:") {
                let (name, revision) = action.trim().split_once('@').expect("pinned action");
                assert!(
                    !name.contains("/.github/workflows/"),
                    "remote workflow: {name}"
                );
                let hash = revision.split_whitespace().next().unwrap();
                assert_eq!(hash.len(), 40);
                assert!(hash.bytes().all(|byte| byte.is_ascii_hexdigit()));
            }
        }
    }
}
