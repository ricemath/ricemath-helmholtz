//! Quality flashes: independent references and thermodynamic identities.
mod common;
use ricemath_helmholtz::flash::{flash_pq, flash_tq};
#[test]
fn quality_validation() {
    let data = common::fluid_data::<f64>(1.0);
    let f = data.fluid();
    assert!(flash_tq(&f, 0.8 * f.t_crit, -0.1, 1.0, 0.1).is_err());
    assert!(flash_pq(&f, 0.5 * f.p_crit, 1.5, 1.0, 1.0, 0.1).is_err());
}
