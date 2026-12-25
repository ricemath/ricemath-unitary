//! Runs each example of docs/c-api.md and compares its output with the block after it.
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
#[cfg(test)]
mod page_tests {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    struct Example {
        name: String,
        source: String,
        expect: String,
    }

    fn fenced(lines: &[&str], mut i: usize, lang: &str) -> Option<(String, usize)> {
        while i < lines.len() && lines[i].trim().is_empty() {
            i += 1;
        }
        if i >= lines.len() || lines[i].trim() != format!("```{lang}") {
            return None;
        }
        let mut body = Vec::new();
        i += 1;
        while i < lines.len() && lines[i].trim() != "```" {
            body.push(lines[i].trim_start());
            i += 1;
        }
        Some((body.join("\n"), i + 1))
    }

    fn examples(page: &str) -> Vec<Example> {
        let lines: Vec<&str> = page.lines().collect();
        let mut out = Vec::new();
        for (n, line) in lines.iter().enumerate() {
            let t = line.trim();
            let (name, whole) = if t == "<!-- program -->" {
                (format!("program-{n}"), true)
            } else if let Some(r) = t.strip_prefix("<!-- example: ") {
                (r.trim_end_matches("-->").trim().to_string(), false)
            } else {
                continue;
            };
            let (code, next) = fenced(&lines, n + 1, "c").expect("a c block follows the marker");
            let (expect, _) =
                fenced(&lines, next, "text").expect("a text block follows the c block");
            let source = if whole {
                code
            } else {
                format!(
                    "#include <stdio.h>\n#include <math.h>\n#include \"ricemath_unitary.h\"\nint main(void) {{\n{code}\nreturn 0;\n}}\n"
                )
            };
            out.push(Example {
                name,
                source,
                expect,
            });
        }
        out
    }

    fn library(root: &Path) -> PathBuf {
        let lib = root.join("target/release/libricemath_unitary_capi.a");
        if !lib.exists() {
            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
            let ok = Command::new(cargo)
                .args([
                    "build",
                    "--offline",
                    "--release",
                    "-p",
                    "ricemath-unitary-capi",
                ])
                .current_dir(root)
                .status()
                .expect("cargo runs");
            assert!(ok.success(), "the C library builds");
        }
        lib
    }

    #[test]
    fn every_c_page_example_prints_what_the_page_shows() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let page = std::fs::read_to_string(root.join("docs/c-api.md")).expect("page");
        let list = examples(&page);
        assert!(
            list.len() >= 26,
            "the page has its examples: {}",
            list.len()
        );
        if !super::tool_present::tool_present("cc", "--version") {
            return;
        }
        let lib = library(&root);
        let dir = std::env::temp_dir().join(format!("c_page_examples_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        for e in &list {
            let src = dir.join(format!("{}.c", e.name.replace(' ', "_")));
            let exe = src.with_extension("out");
            std::fs::write(&src, &e.source).expect("write source");
            let built = Command::new("cc")
                .args(["-std=c99", "-I"])
                .arg(root.join("capi/include"))
                .arg(&src)
                .arg(&lib)
                .args(["-ldl", "-lpthread", "-lm", "-o"])
                .arg(&exe)
                .output()
                .expect("cc runs");
            assert!(
                built.status.success(),
                "{} compiles: {}",
                e.name,
                String::from_utf8_lossy(&built.stderr)
            );
            let run = Command::new(&exe).output().expect("example runs");
            let got = String::from_utf8_lossy(&run.stdout);
            assert_eq!(
                got.trim_end(),
                e.expect.trim_end(),
                "example {} output",
                e.name
            );
        }
    }
}
