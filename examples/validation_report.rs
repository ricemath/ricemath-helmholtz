//! Deterministic fixture validation report for the release functions.

#[path = "../tests/common/mod.rs"]
mod common;

fn main() {
    let _ = common::replay::<f64, _>("alpha0", |a| {
        let data = common::ideal_data::<f64>(a[0]);
        Ok(ricemath_helmholtz::alpha0(&data.ideal(), a[1], a[2])?
            .to_array()[common::index(a[3])])
    })
    .counts();
}
