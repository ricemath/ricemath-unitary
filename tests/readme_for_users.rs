//! Checks that README.md, the crate page, is written for users of the crate.

const README: &str = include_str!("../README.md");

#[test]
fn readme_starts_with_the_name_the_languages_and_a_description() {
    // Given the README, when its start is read, then the title, the Languages line and a plain
    // description of the library come before Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-unitary"));
    let languages = README.find("\n**Languages:**").unwrap();
    let install = README.find("\n## Install\n").unwrap();
    let plain = README.find("A gate is a table of numbers").unwrap();
    let crate_text = README.find("This Rust crate calculates").unwrap();
    assert!(languages < plain && plain < crate_text && crate_text < install);
}

#[test]
fn readme_sections_are_in_the_order_of_a_new_user() {
    // Given the README, when headings are located, then they are in the order of a new user.
    let at = |mark: &str| README.find(&format!("\n{mark}\n")).unwrap();
    let marks = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ]
    .map(at);
    assert!(marks.windows(2).all(|w| w[0] < w[1]), "{marks:?}");
    let command = README.find("cargo add ricemath-unitary").unwrap();
    assert!(marks[0] < command && command < marks[1]);
    assert!(!README.contains("\n## Other languages\n"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_has_no_text_about_the_work_on_the_repository() {
    // Given the README, when it is searched, then no progress or publish-state text occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "PLAN.md",
        "mutants",
        "lint standard",
        "fixture",
        "route O",
        "route X",
    ] {
        assert!(!README.contains(text), "{text}");
    }
}

#[test]
fn readme_has_release_notes_with_dates_and_the_footer() {
    // Given the README, when it is searched, then it has dated release notes and the footer.
    let notes = README.split("\n## Release notes\n").nth(1).unwrap();
    let notes = notes.split("\n## ").next().unwrap();
    assert!(notes.contains("### 0.1.2 (2026-12-14)"));
    assert!(notes.find("### 0.1.2").unwrap() < notes.find("### 0.1.1").unwrap());
    assert!(notes.contains("### 0.1.1 (2026-12-08)"));
    assert!(notes.contains("### 0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.1").unwrap() < notes.find("0.1.0").unwrap());
    assert!(notes.contains("/blob/main/CHANGELOG.md"));
    for text in [
        "https://justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "MIT licence",
    ] {
        assert!(README.contains(text), "{text}");
    }
}

#[test]
fn every_function_section_has_all_its_parts() {
    // Given the function sections, when each is read, then it has every part in the set order.
    let functions = README.split("\n## Functions\n").nth(1).unwrap();
    let functions = functions.split("\n## Errors\n").next().unwrap();
    let parts: Vec<&str> = functions.split("\n### ").skip(1).collect();
    assert_eq!(parts.len(), 26);
    let labels = [
        "- **In plain words:**",
        "- **Call:**",
        "- **Inputs:**",
        "- **Result:**",
        "- **Errors:**",
        "- **Example:**",
        "- **Method:**",
    ];
    for part in parts {
        let name = part.lines().next().unwrap();
        let at: Vec<usize> = labels
            .iter()
            .map(|l| part.find(l).unwrap_or(usize::MAX))
            .collect();
        assert!(!at.contains(&usize::MAX), "{name}: {at:?}");
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{name}: {at:?}");
    }
}
