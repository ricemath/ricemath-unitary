//! Reads the release workflows: defined `LIB_` names, installed programs, setup-java, and the cpan tag check.

use std::path::{Path, PathBuf};

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here (unpacked crate); test skipped");
        return None;
    }
    let mut out = Vec::new();
    for e in std::fs::read_dir(&dir).expect("read workflows folder") {
        let p: PathBuf = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "yml") {
            let name = p.file_name().expect("name").to_string_lossy().into_owned();
            out.push((name, std::fs::read_to_string(&p).expect("read workflow")));
        }
    }
    out.sort();
    Some(out)
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `LIB_` names in `text`: (name, followed by a colon).
fn lib_names(text: &str) -> Vec<(String, bool)> {
    let mut v = Vec::new();
    let b: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 <= b.len() {
        let starts = b[i..i + 4] == ['L', 'I', 'B', '_'] && (i == 0 || !is_word(b[i - 1]));
        if starts {
            let mut j = i;
            while j < b.len() && (b[j].is_ascii_uppercase() || b[j] == '_' || b[j].is_ascii_digit())
            {
                j += 1;
            }
            v.push((b[i..j].iter().collect(), b.get(j) == Some(&':')));
            i = j;
        } else {
            i += 1;
        }
    }
    v
}

/// Names that are used but not defined.
fn undefined_lib(text: &str) -> Vec<String> {
    let names = lib_names(text);
    let mut bad: Vec<String> = names
        .iter()
        .filter(|(n, _)| !names.iter().any(|(m, d)| *d && m == n))
        .map(|(n, _)| n.clone())
        .collect();
    bad.dedup();
    bad
}

/// Splits a workflow into its jobs (text of each, in order).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.is_empty() {
            in_jobs = line.starts_with("jobs:");
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

/// Line index of the first line that calls `cmd` as a command (word, then a space).
fn first_call(job: &str, cmd: &str) -> Option<usize> {
    job.lines().position(|l| {
        let t = l.trim();
        if t.starts_with('#') {
            return false;
        }
        let mut from = 0;
        while let Some(k) = t[from..].find(cmd) {
            let at = from + k;
            let before = t[..at].chars().next_back();
            let after = t[at + cmd.len()..].chars().next();
            let ok_before = before.is_none_or(|c| c == ' ' || c == '"' || c == '(');
            let py = before == Some(' ') && t[..at].ends_with("-m ");
            if (ok_before || py) && after == Some(' ') {
                return true;
            }
            from = at + cmd.len();
        }
        false
    })
}

fn line_of(job: &str, pred: impl Fn(&str) -> bool) -> Option<usize> {
    job.lines()
        .position(|l| !l.trim().starts_with('#') && pred(l))
}

fn check_job(job: &str) -> Vec<String> {
    let mut bad = Vec::new();
    if let Some(c) = first_call(job, "cpanm") {
        let apt = line_of(job, |l| {
            l.contains("apt-get install") && l.contains("cpanminus")
        });
        let env = line_of(job, |l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
        if !(apt.is_some_and(|a| a < c) && env.is_some_and(|e| e < c)) {
            bad.push("cpanm is called but not installed with PERL5LIB in an earlier step".into());
        }
    }
    if let Some(c) = first_call(job, "pytest") {
        let ins = line_of(job, |l| l.contains("pip install") && l.contains(" pytest"));
        if ins.is_none_or(|i| i > c) {
            bad.push("pytest is called but not installed earlier".into());
        }
    }
    let java = ["javac", "java", "mvn"]
        .iter()
        .filter_map(|c| first_call(job, c))
        .min();
    if let Some(c) = java {
        let setup = line_of(job, |l| l.contains("actions/setup-java@"));
        if setup.is_none_or(|s| s >= c) {
            bad.push("java is used without an earlier setup-java step".into());
        }
    }
    bad
}

#[test]
fn every_lib_name_that_is_used_is_defined() {
    let Some(all) = workflows() else { return };
    let mut bad = Vec::new();
    for (name, text) in &all {
        for n in undefined_lib(text) {
            bad.push(format!("{name}: {n} is used but not defined"));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn undefined_lib_name_is_found_and_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib(text), vec!["LIB_B".to_string()]);
}

#[test]
fn programs_are_installed_in_the_job_that_calls_them() {
    let Some(all) = workflows() else { return };
    let mut bad = Vec::new();
    for (name, text) in &all {
        for (job, body) in jobs(text) {
            for b in check_job(&body) {
                bad.push(format!("{name} job {job}: {b}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn job_check_finds_missing_installs() {
    assert_eq!(
        check_job("    steps:\n      - run: cpanm --notest X\n").len(),
        1
    );
    assert_eq!(
        check_job("    steps:\n      - run: javac a.java\n").len(),
        1
    );
    assert_eq!(
        check_job("    steps:\n      - run: python -m pytest -q\n").len(),
        1
    );
}

fn step_run(text: &str, step: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.contains(step))
        .expect("step present");
    let run = (at..lines.len())
        .find(|&i| lines[i].trim() == "run: |")
        .expect("run block");
    let indent = lines[run + 1].len() - lines[run + 1].trim_start().len();
    let mut out = String::new();
    for l in &lines[run + 1..] {
        if !l.trim().is_empty() && l.len() - l.trim_start().len() < indent {
            break;
        }
        out.push_str(l.get(indent..).unwrap_or(""));
        out.push('\n');
    }
    out
}

fn run_tag_check(script: &str, tag: &str, tarball: &str) -> bool {
    let dir = std::env::temp_dir().join(format!(
        "wf_check_{}_{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("dist")).expect("mkdir");
    std::fs::write(dir.join("dist").join(tarball), "").expect("tarball");
    let envf = dir.join("env");
    std::fs::write(&envf, "").expect("env file");
    let st = std::process::Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&dir)
        .env("TAG", tag)
        .env("GITHUB_ENV", &envf)
        .output()
        .expect("run bash");
    let _ = std::fs::remove_dir_all(&dir);
    st.status.success()
}

#[test]
fn cpan_tag_check_accepts_matching_tags_and_rejects_others() {
    let Some(all) = workflows() else { return };
    if std::process::Command::new("bash")
        .arg("-c")
        .arg("true")
        .output()
        .is_err()
    {
        println!("no bash here; test skipped");
        return;
    }
    let text = &all
        .iter()
        .find(|(n, _)| n == "cpan.yml")
        .expect("cpan.yml")
        .1;
    let script = step_run(text, "check the tag version against the tarball");
    for tarball in [
        "Math-RiceMath-Unitary-v0.2.0.tar.gz",
        "Math-RiceMath-Unitary-0.2.0.tar.gz",
    ] {
        assert!(
            run_tag_check(&script, "v0.2.0", tarball),
            "v0.2.0 {tarball}"
        );
        assert!(
            run_tag_check(&script, "perl-v0.2.0", tarball),
            "perl-v0.2.0 {tarball}"
        );
        assert!(
            !run_tag_check(&script, "v0.2.1", tarball),
            "v0.2.1 {tarball}"
        );
    }
}
