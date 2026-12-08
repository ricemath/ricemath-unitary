//! Checks that README.md, the crate page, is written for users of the crate.

const README: &str = include_str!("../README.md");

#[test]
fn readme_starts_with_the_crate_name_and_a_description() {
    // Given the README, when it is read, then the title is followed by what the crate calculates.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-unitary"));
    let paragraph = README.split("\n\n").nth(1).unwrap();
    assert!(
        paragraph.starts_with("This Rust crate calculates"),
        "{paragraph}"
    );
}

#[test]
fn readme_installs_before_the_example() {
    // Given the README, when headings are located, then they exist in the order of a new user.
    let at = |mark: &str| README.find(&format!("\n{mark}\n")).unwrap();
    let marks = ["## Install", "## Example", "## Citations and licence"].map(at);
    assert!(marks.windows(2).all(|w| w[0] < w[1]), "{marks:?}");
    let command = README.find("cargo add ricemath-unitary").unwrap();
    assert!(marks[0] < command && command < marks[1]);
    if README.contains("\n## Other languages\n") {
        assert!(marks[1] < at("## Other languages"));
    }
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
    ] {
        assert!(!README.contains(text), "{text}");
    }
}

#[test]
fn every_language_has_a_header_a_status_and_a_link() {
    // Given the language section, when it is read, then each language has a status and a document.
    let section = README.split("\n## Other languages\n").nth(1).unwrap();
    let section = section.split("\n## ").next().unwrap();
    let want = [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "perl/lib/Math/RiceMath/Unitary.pm"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ];
    let parts: Vec<&str> = section.split("\n### ").skip(1).collect();
    assert_eq!(parts.len(), want.len());
    for (part, (name, link)) in parts.into_iter().zip(want) {
        assert_eq!(part.lines().next(), Some(name));
        let complete = part.contains("Status: complete, not yet published.");
        assert!(complete != part.contains("Status: partial."), "{name}");
        assert!(part.contains(&format!("]({link})")), "{name}: {link}");
    }
}
