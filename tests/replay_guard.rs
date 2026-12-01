//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan. Three tests show that naive forms fail the hard cases of `PLAN.md`.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::Table;
use ricemath_unitary::gates::rx;
use ricemath_unitary::overlap::trace_overlap;
use ricemath_unitary::{Complex, Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("rx", |_, _, a| {
        rx(a[0]).map(|m| {
            common::flat2(&m)
                .iter()
                .map(|x| x * (1.0 + 1e-12))
                .collect()
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("rx", |_, _, a| {
        rx(a[0]).map(|m| common::flat2(&m).iter().map(|x| x * (1.0 + 1e-5)).collect())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("rx", |_, _, a| {
        let m = rx(if a[0].is_finite() { a[0] } else { 0.0 })?;
        Ok(common::flat2(&m))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("rx", |_, _, a| {
        rx(a[0])
            .map(|m| common::flat2(&m))
            .map_err(|_| Error::InvalidInput {
                name: "t",
                reason: "test",
            })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_result_of_the_wrong_length() {
    common::replay::<f64, _>("rx", |_, _, a| {
        rx(a[0]).map(|m| {
            let mut v = common::flat2(&m);
            v.push(0.0);
            v
        })
    });
}

type Key = (String, String, String, Vec<u64>);

/// The fixture result of each row, by (function, variant, ints, bits of the arguments).
struct Oracle {
    map: HashMap<Key, Result<Vec<f64>, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, i, a, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("ints"),
            t.col("args"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&r[a])
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = if r[e] == "-" {
                Ok(common::nums(&r[o]))
            } else {
                Err(r[e].clone())
            };
            map.insert((r[f].clone(), r[v].clone(), r[i].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(
        &self,
        function: &str,
        variant: &str,
        ints: &[usize],
        args: &[T],
    ) -> Result<Vec<T>, Error> {
        let ints = if ints.is_empty() {
            "-".to_string()
        } else {
            ints.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(";")
        };
        let key = (
            function.to_string(),
            variant.to_string(),
            ints,
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(x.iter().map(|v| T::from_f64(*v)).collect()),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in &names {
        let r = common::replay::<T, _>(function, |v, i, a| oracle.get(function, v, i, a));
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 26);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 26);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// The naive `theta = 2 acos(|u00|)` with the other three oracle angles: the rows of the case
/// `small` (theta down to 1e-7) reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_theta_by_acos() {
    let oracle = Oracle::new::<f64>();
    common::replay::<f64, _>("zyz_angles", |v, i, a| {
        let mut o = oracle.get("zyz_angles", v, i, a)?;
        o[0] = 2.0 * Complex::new(a[0], a[1]).abs().min(1.0).acos();
        Ok(o)
    });
}

/// The naive `sqrt(2 (d - |t|))`: the rows of the case `near` reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_distance_by_the_overlap() {
    common::replay::<f64, _>("phase_invariant_distance", |_, i, a| {
        let (u, v) = common::split(a, 2 * i[0] * i[0]);
        let t = trace_overlap(i[0], &common::cm(u), &common::cm(v))?;
        let d = <f64 as Float>::from_usize(i[0]);
        Ok(vec![(2.0 * (d - t.abs())).max(0.0).sqrt()])
    });
}

/// The naive `1 - F_avg`: the rows of the case `near` (a bound relative to the value) reject
/// it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_infidelity_by_subtraction() {
    common::replay::<f64, _>("average_gate_infidelity", |_, i, a| {
        let (u, v) = common::split(a, 2 * i[0] * i[0]);
        let t = trace_overlap(i[0], &common::cm(u), &common::cm(v))?;
        let d = <f64 as Float>::from_usize(i[0]);
        let f = (t.abs() * t.abs() / d + 1.0) / (d + 1.0);
        Ok(vec![1.0 - f])
    });
}
