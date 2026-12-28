//! Offline checks of .github/workflows/nuget.yml, the C# project metadata and the version.
use std::path::Path;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect("input exists")
}

fn cargo_version() -> String {
    let cargo = read("Cargo.toml");
    let line = cargo
        .lines()
        .find(|line| line.starts_with("version = \""))
        .expect("version line");
    line.trim_start_matches("version = \"")
        .trim_end_matches('"')
        .to_string()
}

#[test]
fn given_nuget_workflow_when_read_then_it_packs_replays_and_publishes_nothing() {
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(!text.contains("\n  publish:"));
    assert!(!text.contains("environment:"));
    assert!(!text.contains("secrets."));
    assert!(!text.contains("NUGET_API_KEY"));
    assert!(!text.contains("dotnet nuget push"));
    assert!(!text.contains("id-token"));
    assert!(!text.contains("write"));
    assert!(text.contains("contents: read"));
    assert!(text.contains("name: nuget-package"));
    assert!(text.contains("run: bash csharp/pack.sh target/csharp/native"));
    for os in [
        "ubuntu-24.04",
        "ubuntu-24.04-arm",
        "macos-15-intel",
        "macos-15",
        "windows-2025",
    ] {
        assert!(text.contains(os), "{os}");
    }
}

#[test]
fn given_nuget_workflow_when_read_then_actions_are_pinned_and_local() {
    let text = read(".github/workflows/nuget.yml");
    let mut count = 0;
    for line in text.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses:") {
            count += 1;
            let (name, revision) = action.trim().split_once('@').expect("pinned action");
            assert!(!name.starts_with("ricemath/"), "{name}");
            let hash = revision.split_whitespace().next().unwrap();
            assert_eq!(hash.len(), 40);
            assert!(hash.bytes().all(|byte| byte.is_ascii_hexdigit()));
        }
    }
    assert!(count > 0);
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(text.contains(&format!("rid: {rid}")), "{rid}");
    }
}

#[test]
fn given_csproj_when_read_then_metadata_and_version_match_cargo() {
    let project = read("csharp/src/RiceMath.Unitary.csproj");
    assert!(project.contains(&format!("<Version>{}</Version>", cargo_version())));
    for field in [
        "<PackageId>RiceMath.Unitary</PackageId>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>",
        "<RepositoryUrl>",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "<GenerateDocumentationFile>true</GenerateDocumentationFile>",
    ] {
        assert!(project.contains(field), "{field}");
    }
    assert!(!project.contains("<PackageReference"));
}
