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
fn given_nuget_workflow_when_read_then_only_a_v_tag_publishes() {
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("environment: nuget"));
    let publish = text.split("\n  publish:").nth(1).expect("publish job");
    assert!(
        publish
            .contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(publish.contains("NUGET_API_KEY is not set"));
    assert!(publish.contains("already on NuGet"));
    assert_eq!(text.matches("dotnet nuget push").count(), 1);
    assert!(
        !publish
            .split("environment: nuget")
            .next()
            .unwrap()
            .contains("dotnet nuget push")
    );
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
