//! Offline contract checks for C release archives and their documentation.
#[cfg(test)]
mod common {
    use std::path::Path;

    pub(super) fn read(path: &str) -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
            .expect("release input exists")
    }

    pub(super) const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
    pub(super) const TARGETS: [&str; 5] = [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ];

    pub(super) fn pinned(text: &str) -> bool {
        let mut count = 0;
        for line in text.lines() {
            let line = line.trim().trim_start_matches("- ");
            if let Some(action) = line.strip_prefix("uses:") {
                count += 1;
                let Some((_, revision)) = action.trim().split_once('@') else {
                    return false;
                };
                let hash = revision.split_whitespace().next().unwrap_or_default();
                if hash.len() != 40 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    return false;
                }
            }
        }
        count >= 4
    }

    pub(super) fn guarded(text: &str) -> bool {
        let Some((build, release)) = text.split_once("\n  release:\n") else {
            return false;
        };
        let Some((settings, steps)) = release.split_once("    steps:\n") else {
            return false;
        };
        settings
            .lines()
            .filter(|line| line.trim_start().starts_with("if:"))
            .count()
            == 1
            && settings.lines().any(|line| line == RELEASE_GUARD)
            && settings.contains("    needs: build\n")
            && !build.contains("gh release")
            && steps.contains("gh release upload")
    }
}

#[test]
fn given_workflow_when_read_then_builds_five_targets_with_safe_tag_releases() {
    let workflow = common::read(".github/workflows/c-release.yml");
    assert!(workflow.contains("on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:"));
    assert!(workflow.contains("permissions:\n  contents: read\n"));
    assert!(workflow.contains("      fail-fast: false\n"));
    assert!(common::pinned(&workflow));
    assert!(common::guarded(&workflow));
    for target in common::TARGETS {
        assert!(
            workflow.contains(&format!("target: {target}\n")),
            "{target}"
        );
    }
    for required in [
        "LIB_CAPI_PACKAGE: ricemath-unitary-capi",
        "LIB_CAPI_FILE: ricemath_unitary_capi",
        "LIB_HEADER: ricemath_unitary.h",
        "shared: so",
        "shared: dylib",
        "shared: dll",
        "static: lib",
        "${LIB_CAPI_FILE}.dll.lib",
        "include/$LIB_HEADER",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "cargo build --offline --locked --release --target",
        "-p \"$LIB_CAPI_PACKAGE\"",
        "sha256sum",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "contents: write",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
        "${GITHUB_REF_NAME#c-}",
        "${tag_version#v}",
        "Cargo.toml",
        "capi/Cargo.toml",
        "merge-multiple: true",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
}

#[test]
fn given_manual_release_or_unpinned_action_when_checked_then_rejected() {
    let workflow = common::read(".github/workflows/c-release.yml");
    assert!(common::guarded(&workflow));
    for guard in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "    if: true",
        "",
    ] {
        assert!(!common::guarded(
            &workflow.replace(common::RELEASE_GUARD, guard)
        ));
    }
    assert!(common::pinned(&workflow));
    assert!(!common::pinned(
        &workflow.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7.0.1")
    ));
    assert!(!common::pinned(
        &workflow.replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "")
    ));
}

#[test]
fn given_c_document_when_read_then_explains_archives_and_verification() {
    let doc = common::read("docs/c-api.md");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-unitary/releases",
        "ricemath-unitary-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]
    .into_iter()
    .chain(common::TARGETS)
    {
        assert!(doc.contains(required), "missing {required}");
    }
}
