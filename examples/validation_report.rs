//! Deterministic validation measurements from the shared fixture replay.

#[expect(
    clippy::panic,
    clippy::indexing_slicing,
    reason = "shared test helper reused by the validation report example"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_helmholtz::{
    Derivs, Error, FlashPhase, Float, alpha0, alphar, ancillary_liquid_density, ancillary_pressure,
    ancillary_vapor_density, boyle_temperature, density_pt, flash_pt, gauss_terms,
    nonanalytic_terms, power_terms, saturation_p, saturation_t, state, virial_b, virial_c,
};

use common::{ancillary_set, fluid_data, gauss_set, ideal_data, index, nonanalytic_set, power_set};

type Entry<T> = (&'static str, fn(&[T]) -> Result<T, Error>);

fn args<T: Float, const N: usize>(a: &[T]) -> Result<[T; N], Error> {
    a.try_into().map_err(|_| Error::InvalidInput {
        name: "fixture",
        reason: "wrong argument count",
    })
}

fn pick<T: Float>(values: impl IntoIterator<Item = T>, code: T) -> Result<T, Error> {
    values
        .into_iter()
        .nth(index(code.to_f64()))
        .ok_or(Error::InvalidInput {
            name: "fixture",
            reason: "invalid output code",
        })
}

fn deriv<T: Float>(value: Derivs<T>, code: T) -> Result<T, Error> {
    pick(value.to_array(), code)
}

fn energies<T: Float>() -> [Entry<T>; 5] {
    [
        ("alpha0", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(alpha0(&ideal_data::<T>(set.to_f64()).ideal(), d, t)?, out)
        }),
        ("power_terms", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(power_terms(&power_set::<T>(set.to_f64()), d, t)?, out)
        }),
        ("gauss_terms", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(gauss_terms(&gauss_set::<T>(set.to_f64()), d, t)?, out)
        }),
        ("nonanalytic_terms", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(
                nonanalytic_terms(&nonanalytic_set::<T>(set.to_f64()), d, t)?,
                out,
            )
        }),
        ("alphar", |a| {
            let [set, d, t, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64());
            deriv(alphar(&f.fluid().residual, d, t)?, out)
        }),
    ]
}

fn states<T: Float>() -> [Entry<T>; 4] {
    [
        ("state", |a| {
            let [set, t, rho, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64());
            pick(state(&f.fluid(), t, rho)?.to_array(), out)
        }),
        ("density_pt", |a| {
            let [set, p, t, phase] = args(a)?;
            let f = fluid_data::<T>(set.to_f64());
            density_pt(&f.fluid(), p, t, common::phase(phase.to_f64()))
        }),
        ("saturation_t", |a| {
            let [set, t, liquid, vapor, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64());
            let s = saturation_t(&f.fluid(), t, liquid, vapor)?;
            pick([s.p, s.rho_l, s.rho_v], out)
        }),
        ("saturation_p", |a| {
            let [set, p, t, liquid, vapor, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64());
            let s = saturation_p(&f.fluid(), p, t, liquid, vapor)?;
            pick([s.t, s.rho_l, s.rho_v], out)
        }),
    ]
}

fn remaining<T: Float>() -> [Entry<T>; 7] {
    [
        ("ancillary_pressure", |a| {
            let [set, tc, pc, t] = args(a)?;
            ancillary_pressure(&ancillary_set::<T>(set.to_f64()), tc, pc, t)
        }),
        ("ancillary_liquid_density", |a| {
            let [set, tc, rc, t] = args(a)?;
            ancillary_liquid_density(&ancillary_set::<T>(set.to_f64()), tc, rc, t)
        }),
        ("ancillary_vapor_density", |a| {
            let [set, tc, rc, t] = args(a)?;
            ancillary_vapor_density(&ancillary_set::<T>(set.to_f64()), tc, rc, t)
        }),
        ("virial_b", |a| {
            let [set, t] = args(a)?;
            virial_b(&fluid_data::<T>(set.to_f64()).fluid(), t)
        }),
        ("virial_c", |a| {
            let [set, t] = args(a)?;
            virial_c(&fluid_data::<T>(set.to_f64()).fluid(), t)
        }),
        ("boyle_temperature", |a| {
            let [set, lo, hi] = args(a)?;
            boyle_temperature(&fluid_data::<T>(set.to_f64()).fluid(), lo, hi)
        }),
        ("flash_pt", |a| {
            let [set, p, t, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64());
            let r = flash_pt(&f.fluid(), p, t)?;
            let phase = match r.phase {
                FlashPhase::Liquid => T::ZERO,
                FlashPhase::Vapor => T::ONE,
                FlashPhase::Supercritical => T::TWO,
                _ => {
                    return Err(Error::NoValue {
                        reason: "unknown phase",
                    });
                }
            };
            pick([r.rho, phase].into_iter().chain(r.state.to_array()), out)
        }),
    ]
}

fn entries<T: Float>() -> impl Iterator<Item = Entry<T>> {
    energies().into_iter().chain(states()).chain(remaining())
}

fn line<T: Float>((name, f): Entry<T>, kind: &str) -> String {
    let report = common::replay::<T, _>(name, f);
    let k = common::rows::<T>()
        .into_iter()
        .filter(|r| r.function == name && r.error.is_none())
        .map(|r| r.k)
        .fold(0.0_f64, f64::max);
    assert!(report.worst <= k);
    let (rows, error_rows, x_rows) = report.counts();
    format!(
        "  {{\"function\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e},\"k\":{k:.3e}}}",
        report.worst
    )
}

fn render() -> String {
    let mut lines = Vec::new();
    for (f64_entry, f32_entry) in entries::<f64>().zip(entries::<f32>()) {
        lines.push(line(f64_entry, "f64"));
        lines.push(line(f32_entry, "f32"));
    }
    format!("[\n{}\n]\n", lines.join(",\n"))
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected output path as first argument")?;
    std::fs::write(path, render())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn fixture_codes_reject_invalid_values() {
        for code in [-1.0, 0.5, f64::NAN, f64::INFINITY, 1_000_001.0] {
            assert!(super::common::index(code).is_err());
        }
        assert_eq!(super::common::index(0.0).unwrap(), 0);
        assert_eq!(super::common::index(1_000_000.0).unwrap(), 1_000_000);
    }

    #[test]
    fn report_matches_committed_measurements_byte_for_byte() {
        assert_eq!(super::render(), include_str!("../docs/validation-report.json"));
    }

    #[test]
    fn report_covers_all_functions_and_types_deterministically() {
        let first = super::render();
        assert_eq!(first, super::render());
        assert_eq!(first.lines().count(), 34);
        let expected = [
            "alpha0",
            "power_terms",
            "gauss_terms",
            "nonanalytic_terms",
            "alphar",
            "state",
            "density_pt",
            "saturation_t",
            "saturation_p",
            "ancillary_pressure",
            "ancillary_liquid_density",
            "ancillary_vapor_density",
            "virial_b",
            "virial_c",
            "boyle_temperature",
            "flash_pt",
        ];
        for (line, (name, kind)) in first.lines().skip(1).zip(
            expected
                .into_iter()
                .flat_map(|name| [(name, "f64"), (name, "f32")]),
        ) {
            assert!(line.starts_with(&format!("  {{\"function\":\"{name}\",\"type\":\"{kind}\",")));
        }
    }
}
