//! Every function with a section in docs/pages/functions.md is in docs/validation-report.json or
//! in `NOT_IN_REPORT` with a reason.

use std::collections::BTreeSet;

/// Documented functions that have no reference rows, with the reason.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "frobenius_distance_batch",
        "batch helper: no reference rows; checked against the scalar function",
    ),
    (
        "trace_overlap_batch",
        "batch helper: no reference rows; checked against the scalar function",
    ),
    (
        "kron_batch",
        "batch helper: no reference rows; checked against the scalar function",
    ),
    (
        "batch_kernel",
        "reports the kernel in use: no reference rows",
    ),
    (
        "force_scalar_kernel",
        "switch for the kernel: no reference rows",
    ),
];

const PAGE: &str = include_str!("../docs/pages/functions.md");
const REPORT: &str = include_str!("../docs/validation-report.json");

fn documented(page: &str) -> BTreeSet<String> {
    page.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

fn reported(report: &str) -> BTreeSet<String> {
    report
        .lines()
        .filter(|l| l.contains("{\"error_rows\""))
        .filter_map(|l| {
            l.trim()
                .strip_prefix('"')?
                .split('"')
                .next()
                .map(str::to_string)
        })
        .collect()
}

/// The problems of one set of documented, reported and listed names.
fn problems(
    documented: &BTreeSet<String>,
    reported: &BTreeSet<String>,
    listed: &[(&str, &str)],
) -> Vec<String> {
    let mut out = Vec::new();
    for name in documented {
        let entry = listed.iter().find(|(n, _)| n == name);
        match (reported.contains(name), entry) {
            (false, None) => out.push(format!("{name}: not in the report, not in NOT_IN_REPORT")),
            (true, Some(_)) => out.push(format!("{name}: in the report and in NOT_IN_REPORT")),
            (false, Some((_, why))) if why.trim().is_empty() => {
                out.push(format!("{name}: NOT_IN_REPORT has no reason"));
            }
            _ => {}
        }
    }
    out
}

#[test]
fn every_documented_function_is_reported_or_listed() {
    let found = problems(&documented(PAGE), &reported(REPORT), NOT_IN_REPORT);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn page_and_report_are_not_empty() {
    assert!(documented(PAGE).len() >= 55);
    assert!(reported(REPORT).len() >= 50);
}

#[test]
fn a_missing_name_and_a_double_name_are_errors() {
    let doc: BTreeSet<String> = ["a", "b", "c"].map(str::to_string).into();
    let rep: BTreeSet<String> = ["a", "b"].map(str::to_string).into();
    let found = problems(&doc, &rep, &[("b", "why")]);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().any(|f| f.starts_with("b:")));
    assert!(found.iter().any(|f| f.starts_with("c:")));
    assert_eq!(problems(&doc, &rep, &[("c", " ")]).len(), 1);
    assert_eq!(problems(&doc, &rep, &[("c", "why")]), Vec::<String>::new());
}
