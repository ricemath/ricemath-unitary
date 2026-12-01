//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Table, num, nums};
use ricemath_unitary::Float;

const PLAN: [&str; 26] = [
    "average_gate_fidelity",
    "average_gate_infidelity",
    "canonical_gate",
    "frobenius_distance",
    "from_magic_basis",
    "kak_decompose",
    "kron",
    "kron_factor",
    "magic_basis",
    "makhlin_from_weyl",
    "makhlin_invariants",
    "phase_invariant_distance",
    "process_fidelity",
    "rx",
    "ry",
    "rz",
    "special_unitary",
    "symmetric_unitary_eigen",
    "trace_overlap",
    "u3",
    "u3_angles",
    "unitarity_defect",
    "weyl_chamber",
    "weyl_coordinates",
    "zxz_angles",
    "zyz_angles",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (f, e, o, s, k) = (
            t.col("function"),
            t.col("error"),
            t.col("o"),
            t.col("scale"),
            t.col("k"),
        );
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 32.0, "{}: {r:?}", t.name);
                let top = nums(&r[o]).iter().fold(0.0_f64, |m, v| m.max(v.abs()));
                let floor = if r[f] == "average_gate_infidelity" {
                    0.0
                } else {
                    1.0
                };
                assert!(num(&r[s]) >= top.max(floor), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// True when `function` has a value row (or an error row when `error` is set) of `case`.
fn has_case(t: &Table, function: &str, case: &str, error: bool) -> bool {
    let (f, c, e) = (t.col("function"), t.col("case"), t.col("error"));
    t.rows
        .iter()
        .any(|r| r[f] == function && r[c] == case && (r[e] != "-") == error)
}

/// The hard cases of `PLAN.md` have rows in both files: Euler angles near `theta = 0` and
/// `pi`; degenerate and nearly degenerate phases; points on and near the face `c0 = pi/4`;
/// nearly equal operators for the infidelity and the distance; operators that are not
/// products; inputs outside the unitarity rule.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let n = &t.name;
        for f in ["zyz_angles", "u3_angles", "zxz_angles"] {
            for case in ["small", "nearpi", "diagonal", "named"] {
                assert!(has_case(&t, f, case, false), "{n} {f} {case}");
            }
        }
        for case in ["degenerate", "near", "weyl"] {
            assert!(has_case(&t, "symmetric_unitary_eigen", case, false), "{n}");
        }
        assert!(has_case(&t, "weyl_chamber", "face", false), "{n}");
        assert!(has_case(&t, "weyl_coordinates", "canonical", false), "{n}");
        for f in ["average_gate_infidelity", "phase_invariant_distance"] {
            assert!(has_case(&t, f, "near", false), "{n} {f}");
        }
        assert!(has_case(&t, "kron_factor", "error", true), "{n}");
        assert!(has_case(&t, "special_unitary", "error", true), "{n}");
    }
}
