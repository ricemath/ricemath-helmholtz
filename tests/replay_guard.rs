//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the monotonic runs of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

use std::collections::HashMap;

use common::{ideal_data, index, power_set};
use ricemath_helmholtz::{Error, Float, alpha0, power_terms};

fn ideal_out<T: Float>(a: &[T]) -> Result<T, Error> {
    let data = ideal_data::<T>(a[0].to_f64());
    Ok(alpha0(&data.ideal(), a[1], a[2])?.to_array()[index(a[3].to_f64())])
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("alpha0", |a| ideal_out(a).map(|v| v * (1.0 + 1e-12)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("power_terms", |a| {
        let terms = power_set::<f32>(a[0].to_f64());
        Ok(power_terms(&terms, a[1], a[2])?.to_array()[index(a[3].to_f64())] * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("alpha0", |a| {
        let mut b = a.to_vec();
        b[1] = b[1].abs().max(1e-3);
        ideal_out(&b)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("alpha0", |a| {
        ideal_out(a).map_err(|e| match e {
            Error::InvalidInput { .. } => Error::InvalidInput {
                name: "t",
                reason: "test",
            },
            other => other,
        })
    });
}

/// The oracle of one fixture file: the value or the error of each row, by the function and
/// the bits of the arguments.
struct Oracle {
    map: HashMap<(String, Vec<u64>), Result<f64, String>>,
}

fn bits(a: &[f64]) -> Vec<u64> {
    a.iter().map(|v| v.to_bits()).collect()
}

/// The argument names of the error rows.
const NAMES: [&str; 10] = [
    "delta", "p", "rho", "rho_l0", "rho_v0", "t", "t0", "t_crit", "t_hi", "tau",
];

impl Oracle {
    fn new<T: Float>() -> Self {
        let map = common::rows::<T>()
            .into_iter()
            .map(|r| {
                let v = r.error.clone().map_or(Ok(r.o), Err);
                ((r.function, bits(&r.args)), v)
            })
            .collect();
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, a: &[T]) -> Result<T, Error> {
        let key: Vec<f64> = a.iter().map(|v| v.to_f64()).collect();
        match self.map.get(&(function.to_string(), bits(&key))) {
            Some(Ok(o)) => Ok(T::from_f64(*o)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: NAMES.iter().find(|n| **n == name).copied().unwrap_or("?"),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("{function}: no row for {key:?}"),
        }
    }
}

/// A route P run that goes the wrong way fails (the oracle of an `up` group, inverted).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_direction() {
    let oracle = Oracle::new::<f64>();
    common::replay::<f64, _>("ancillary_pressure", |a| {
        oracle.get("ancillary_pressure", a).map(|v| 1.0 / v)
    });
}

fn helper_accepts_the_oracle<T: Float>() -> (usize, usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut functions: Vec<String> = common::rows::<T>()
        .into_iter()
        .map(|r| r.function)
        .collect();
    functions.sort();
    functions.dedup();
    let mut total = (0, 0, 0);
    for function in &functions {
        let (rows, errors, x) =
            common::replay::<T, _>(function, |a| oracle.get(function, a)).counts();
        total = (total.0 + rows, total.1 + errors, total.2 + x);
    }
    assert_eq!(functions.len(), 16);
    total
}

#[test]
fn helper_accepts_the_f64_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f64>(), TOTAL_F64);
}

#[test]
fn helper_accepts_the_f32_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f32>(), TOTAL_F32);
}

const TOTAL_F64: (usize, usize, usize) = (3390, 77, 2845);
const TOTAL_F32: (usize, usize, usize) = (3295, 77, 2762);
