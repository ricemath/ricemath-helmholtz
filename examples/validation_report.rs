//! Deterministic validation measurements from generated fixtures.

use ricemath_helmholtz::ancillary::{
    ancillary_liquid_density_dt, ancillary_pressure_dt, ancillary_vapor_density_dt,
    surface_tension, surface_tension_dt,
};
use ricemath_helmholtz::critical::{
    critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal,
};
use ricemath_helmholtz::density::spinodal_densities;
use ricemath_helmholtz::flash::{DensityFlash, flash_ph, flash_pq, flash_ps, flash_tq, flash_trho};
use ricemath_helmholtz::gerg::{GergTerm, gerg_terms};
use ricemath_helmholtz::ideal::sinh_cosh_terms;
use ricemath_helmholtz::mixture::{
    Component, DeparturePair, GergPair, LjPair, PureCritical, Reducing, departure, mixture_alpha,
    mixture_alpha_departure, reducing_gerg, reducing_lj,
};
use ricemath_helmholtz::residual::{DoubleExpTerm, double_exp_terms};
use ricemath_helmholtz::saturation::{saturation_slopes, vaporization};
use ricemath_helmholtz::saturation_p::{ancillary_temperature, saturation_p_from_ancillary};
use ricemath_helmholtz::state::state_derived;
use ricemath_helmholtz::virial::{
    joule_thomson_inversion_zero_density, joule_thomson_zero_density, virial_b_dt,
};
use ricemath_helmholtz::water_melting::{
    IceForm, melting_pressure, melting_range, sublimation_pressure,
};
use ricemath_helmholtz::{
    Derivs, Error, FlashPhase, Float, PlanckEinstein, alpha0, alphar, ancillary_liquid_density,
    ancillary_pressure, ancillary_vapor_density, boyle_temperature, density_pt, flash_pt,
    gauss_terms, nonanalytic_terms, power_terms, saturation_p, saturation_t, state, virial_b,
    virial_c,
};
use ricemath_helmholtz::{Ideal, IdealPower, PowerTerm, Residual};
use ricemath_helmholtz::{
    WaterConductivityCritical, water_conductivity, water_conductivity_enhanced, water_viscosity,
    water_viscosity_enhanced,
};

use common::{
    FluidData, ancillary_set, fluid_data, gauss_set, ideal_data, index, nonanalytic_set, power_set,
};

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
        .nth(index(code.to_f64())?)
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
            deriv(alpha0(&ideal_data::<T>(set.to_f64())?.ideal(), d, t)?, out)
        }),
        ("power_terms", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(power_terms(&power_set::<T>(set.to_f64())?, d, t)?, out)
        }),
        ("gauss_terms", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(gauss_terms(&gauss_set::<T>(set.to_f64())?, d, t)?, out)
        }),
        ("nonanalytic_terms", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(
                nonanalytic_terms(&nonanalytic_set::<T>(set.to_f64())?, d, t)?,
                out,
            )
        }),
        ("alphar", |a| {
            let [set, d, t, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            deriv(alphar(&f.fluid().residual, d, t)?, out)
        }),
    ]
}

fn states<T: Float>() -> [Entry<T>; 4] {
    [
        ("state", |a| {
            let [set, t, rho, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            pick(state(&f.fluid(), t, rho)?.to_array(), out)
        }),
        ("density_pt", |a| {
            let [set, p, t, phase] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            density_pt(&f.fluid(), p, t, common::phase(phase.to_f64())?)
        }),
        ("saturation_t", |a| {
            let [set, t, liquid, vapor, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            let s = saturation_t(&f.fluid(), t, liquid, vapor)?;
            pick([s.p, s.rho_l, s.rho_v], out)
        }),
        ("saturation_p", |a| {
            let [set, p, t, liquid, vapor, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            let s = saturation_p(&f.fluid(), p, t, liquid, vapor)?;
            pick([s.t, s.rho_l, s.rho_v], out)
        }),
    ]
}

fn remaining<T: Float>() -> [Entry<T>; 7] {
    [
        ("ancillary_pressure", |a| {
            let [set, tc, pc, t] = args(a)?;
            ancillary_pressure(&ancillary_set::<T>(set.to_f64())?, tc, pc, t)
        }),
        ("ancillary_liquid_density", |a| {
            let [set, tc, rc, t] = args(a)?;
            ancillary_liquid_density(&ancillary_set::<T>(set.to_f64())?, tc, rc, t)
        }),
        ("ancillary_vapor_density", |a| {
            let [set, tc, rc, t] = args(a)?;
            ancillary_vapor_density(&ancillary_set::<T>(set.to_f64())?, tc, rc, t)
        }),
        ("virial_b", |a| {
            let [set, t] = args(a)?;
            virial_b(&fluid_data::<T>(set.to_f64())?.fluid(), t)
        }),
        ("virial_c", |a| {
            let [set, t] = args(a)?;
            virial_c(&fluid_data::<T>(set.to_f64())?.fluid(), t)
        }),
        ("boyle_temperature", |a| {
            let [set, lo, hi] = args(a)?;
            boyle_temperature(&fluid_data::<T>(set.to_f64())?.fluid(), lo, hi)
        }),
        ("flash_pt", |a| {
            let [set, p, t, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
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

type DataFn<T> = fn(&[&str]) -> Result<T, Error>;
type DataEntry<T> = (&'static str, &'static str, DataFn<T>);

fn n<T: Float>(f: &[&str], i: usize) -> Result<T, Error> {
    f.get(i)
        .and_then(|s| s.parse::<f64>().ok())
        .map(T::from_f64)
        .ok_or(Error::InvalidInput {
            name: "fixture",
            reason: "bad column",
        })
}

fn c<'a>(f: impl AsRef<[&'a str]>, i: usize) -> &'a str {
    f.as_ref().get(i).copied().unwrap_or("")
}

fn out(f: &[&str], i: usize) -> Result<usize, Error> {
    index(n::<f64>(f, i)?)
}

fn nth<T: Float>(values: impl IntoIterator<Item = T>, f: &[&str], i: usize) -> Result<T, Error> {
    values
        .into_iter()
        .nth(out(f, i)?)
        .ok_or(Error::InvalidInput {
            name: "fixture",
            reason: "invalid output code",
        })
}

fn anc_terms<T: Float>(code: f64) -> Result<Vec<ricemath_helmholtz::AncillaryTerm<T>>, Error> {
    if code <= 3.0 {
        return ancillary_set(code);
    }
    let pairs: &[(f64, f64)] = match code {
        4.0 => &[(0.125, 1.25), (-0.03125, 2.5)],
        5.0 => &[(0.25, 0.75)],
        6.0 => &[(f64::NAN, 0.0)],
        7.0 => &[(1.0, 0.0)],
        _ => &[],
    };
    Ok(pairs
        .iter()
        .map(|&(a, b)| ricemath_helmholtz::AncillaryTerm {
            n: T::from_f64(a),
            t: T::from_f64(b),
        })
        .collect())
}

fn slope<T: Float>(f: &[&str], which: u8) -> Result<T, Error> {
    let terms = anc_terms::<T>(n(f, 1)?)?;
    let (tc, xc, t) = (n(f, 2)?, n(f, 3)?, n(f, 4)?);
    match which {
        0 => surface_tension(&terms, tc, t),
        1 => surface_tension_dt(&terms, tc, t),
        2 => ancillary_pressure_dt(&terms, tc, xc, t),
        3 => ancillary_liquid_density_dt(&terms, tc, xc, t),
        _ => ancillary_vapor_density_dt(&terms, tc, xc, t),
    }
}

fn flash_args<T: Float>(f: &[&str]) -> Result<(FluidData<T>, [T; 4]), Error> {
    Ok((
        fluid_data(n(f, 1)?)?,
        [n(f, 2)?, n(f, 3)?, n(f, 4)?, n(f, 5)?],
    ))
}

fn quality<T: Float>(r: Option<T>) -> Result<T, Error> {
    r.ok_or(Error::NoValue {
        reason: "no quality",
    })
}

fn pe<T: Float>(v: f64, theta: f64) -> PlanckEinstein<T> {
    PlanckEinstein {
        v: T::from_f64(v),
        theta: T::from_f64(theta),
    }
}

fn sinh_cosh_row<T: Float>(f: &[&str]) -> Result<T, Error> {
    let (s, cs) = if c(f, 1) == "2" {
        ([(0.5, 40.0), (2.0, 0.25)], [(-0.5, 0.01), (1.25, 2.0)])
    } else {
        ([(1.5, 0.01), (-0.25, 2.0)], [(0.75, 0.5), (0.125, 40.0)])
    };
    let (mut s, mut cc) = (
        s.map(|(v, th)| pe::<T>(v, th)),
        cs.map(|(v, th)| pe::<T>(v, th)),
    );
    match c(f, 1) {
        "3" => s[0].v = T::from_f64(f64::NAN),
        "4" => s[0].theta = T::ZERO,
        "5" => cc[0].v = T::from_f64(f64::INFINITY),
        "6" => cc[0].theta = -T::ONE,
        "7" => s[0].theta = T::from_f64(40.0),
        _ => {}
    }
    let d = sinh_cosh_terms(&s, &cc, n(f, 3)?)?;
    nth([d.a, d.a_t, d.a_tt], f, 6)
}

fn double_exp_row<T: Float>(f: &[&str]) -> Result<T, Error> {
    let mut ts = [
        (0.75, 1, -0.5, 1, 0.5, 1, 0.25),
        (-0.25, 2, 1.25, 2, 0.25, 3, 0.5),
    ]
    .map(|(a, d, t, ld, gd, lt, gt)| DoubleExpTerm {
        n: T::from_f64(a),
        d,
        t: T::from_f64(t),
        ld,
        gd: T::from_f64(gd),
        lt,
        gt: T::from_f64(gt),
    });
    match c(f, 2) {
        "n" => ts[0].n = T::from_f64(f64::NAN),
        "d" => ts[0].d = 0,
        "ld" => ts[0].ld = 65,
        "gd" => ts[0].gd = T::ZERO,
        "lt" => ts[0].lt = 0,
        "gt" => ts[0].gt = T::ZERO,
        _ => {}
    }
    let selected = match c(f, 1) {
        "1" => &ts[..1],
        "2" => &ts[1..],
        _ => &ts[..],
    };
    let v = double_exp_terms(selected, n(f, 3)?, n(f, 4)?)?;
    nth([v.a, v.a_d, v.a_t, v.a_dd, v.a_dt, v.a_tt], f, 6)
}

fn gerg_term<T: Float>(v: [f64; 6], d: u32) -> GergTerm<T> {
    let [a, t, eta, epsilon, beta, gamma] = v.map(T::from_f64);
    GergTerm {
        n: a,
        d,
        t,
        eta,
        epsilon,
        beta,
        gamma,
    }
}

fn gerg_row<T: Float>(f: &[&str]) -> Result<T, Error> {
    let mut all = vec![
        gerg_term::<T>([0.75, 0.5, 1.0, 0.5, 0.25, 0.5], 1),
        gerg_term::<T>([-0.25, 1.75, 0.5, 0.5, 2.0, 0.5], 3),
    ];
    all.retain(|t| c(f, 1) == "3" || c(f, 1) == t.d.div_ceil(2).to_string());
    let d = gerg_terms(&all, n(f, 2)?, n(f, 3)?)?;
    nth([d.a, d.a_d, d.a_t, d.a_dd, d.a_dt, d.a_tt], f, 6)
}

fn auto_row<T: Float>(f: &[&str], temperature: bool) -> Result<T, Error> {
    let fit = anc_terms::<T>(1.0)?;
    let mut liquid = anc_terms::<T>(2.0)?;
    for term in &mut liquid {
        // Caller-fit coefficients are rounded to f32 for both precisions.
        let rounded: f32 = (term.n.to_f64() * n::<f64>(f, 5)?)
            .to_string()
            .parse()
            .map_err(|_| Error::InvalidInput {
                name: "fixture",
                reason: "bad factor",
            })?;
        term.n = T::from_f64(f64::from(rounded));
    }
    let vapor = anc_terms::<T>(3.0)?;
    let data = fluid_data::<T>(n(f, 1)?)?;
    let fl = data.fluid();
    let (p, low) = (n(f, 3)?, n(f, 4)?);
    if temperature {
        ancillary_temperature(&fit, fl.t_crit, fl.p_crit, low, p)
    } else {
        let s = saturation_p_from_ancillary(&fl, &fit, &liquid, &vapor, low, p)?;
        nth([s.t, s.rho_l, s.rho_v], f, 6)
    }
}

fn data_entries<T: Float>() -> impl Iterator<Item = DataEntry<T>> {
    data_entries_a().into_iter().chain(data_entries_b())
}

fn data_entries_a<T: Float>() -> [DataEntry<T>; 10] {
    [
        ("surface_tension", "ancillary_slopes", |f| slope(f, 0)),
        ("surface_tension_dt", "ancillary_slopes", |f| slope(f, 1)),
        ("ancillary_pressure_dt", "ancillary_slopes", |f| slope(f, 2)),
        ("ancillary_liquid_density_dt", "ancillary_slopes", |f| {
            slope(f, 3)
        }),
        ("ancillary_vapor_density_dt", "ancillary_slopes", |f| {
            slope(f, 4)
        }),
        ("spinodal_densities", "critical", |f| {
            let d = fluid_data::<T>(n(f, 1)?)?;
            nth(spinodal_densities(&d.fluid(), n(f, 3)?)?, f, 6)
        }),
        ("saturation_slopes", "saturation_slopes", |f| {
            let d = fluid_data::<T>(n(f, 1)?)?;
            let v = saturation_slopes(&d.fluid(), n(f, 3)?, n(f, 4)?, n(f, 5)?)?;
            nth(
                [
                    v.drho_l_dt,
                    v.drho_v_dt,
                    v.dh_l_dt,
                    v.dh_v_dt,
                    v.c_sat_l,
                    v.c_sat_v,
                ],
                f,
                6,
            )
        }),
        ("vaporization", "vaporization", |f| {
            let d = fluid_data::<T>(n(f, 1)?)?;
            let v = vaporization(&d.fluid(), n(f, 3)?, n(f, 4)?, n(f, 5)?)?;
            nth([v.dh, v.ds, v.dp_dt], f, 6)
        }),
        ("flash_ph", "flash_ph", |f| {
            let (d, a) = flash_args::<T>(f)?;
            let r = flash_ph(&d.fluid(), a[0], a[1], a[2], a[3])?;
            match out(f, 6)? {
                0 => Ok(r.t),
                1 => Ok(r.rho),
                _ => quality(r.quality),
            }
        }),
        ("flash_ps", "flash_ph", |f| {
            let (d, a) = flash_args::<T>(f)?;
            let r = flash_ps(&d.fluid(), a[0], a[1], a[2], a[3])?;
            match out(f, 6)? {
                0 => Ok(r.t),
                1 => Ok(r.rho),
                _ => quality(r.quality),
            }
        }),
    ]
}

fn data_entries_b<T: Float>() -> [DataEntry<T>; 12] {
    [
        ("flash_tq", "flash_quality", |f| {
            let d = fluid_data::<T>(n(f, 1)?)?;
            let r = flash_tq(&d.fluid(), n(f, 2)?, n(f, 3)?, n(f, 5)?, n(f, 6)?)?;
            nth([r.t, r.p, r.rho_l, r.rho_v, r.rho, r.u, r.h, r.s], f, 7)
        }),
        ("flash_pq", "flash_quality", |f| {
            let d = fluid_data::<T>(n(f, 1)?)?;
            let r = flash_pq(&d.fluid(), n(f, 2)?, n(f, 3)?, n(f, 4)?, n(f, 5)?, n(f, 6)?)?;
            nth([r.t, r.p, r.rho_l, r.rho_v, r.rho, r.u, r.h, r.s], f, 7)
        }),
        ("flash_trho", "flash_trho", |f| {
            let (d, a) = flash_args::<T>(f)?;
            let y = match flash_trho(&d.fluid(), a[0], a[1], a[2], a[3])? {
                DensityFlash::Single(s) => [T::ZERO, T::ZERO, s.p, s.u, s.h, s.s],
                DensityFlash::TwoPhase { quality, flash: s } => {
                    [T::ONE, quality, s.p, s.u, s.h, s.s]
                }
                _ => {
                    return Err(Error::NoValue {
                        reason: "unknown density flash",
                    });
                }
            };
            nth(y, f, 6)
        }),
        ("state_derived", "state_derived", |f| {
            let d = fluid_data::<T>(n(f, 1)?)?;
            nth(
                state_derived(&d.fluid(), n(f, 2)?, n(f, 3)?)?.to_array(),
                f,
                4,
            )
        }),
        ("virial_b_dt", "virial_dt", |f| {
            virial_b_dt(&fluid_data::<T>(n(f, 1)?)?.fluid(), n(f, 2)?)
        }),
        ("joule_thomson_zero_density", "virial_dt", |f| {
            joule_thomson_zero_density(&fluid_data::<T>(n(f, 1)?)?.fluid(), n(f, 2)?)
        }),
        ("joule_thomson_inversion_zero_density", "virial_dt", |f| {
            joule_thomson_inversion_zero_density(
                &fluid_data::<T>(n(f, 1)?)?.fluid(),
                T::from_f64(100.0),
                T::from_f64(4000.0),
            )
        }),
        ("sinh_cosh_terms", "sinh_cosh", sinh_cosh_row),
        ("double_exp_terms", "double_exp", double_exp_row),
        ("gerg_terms", "gerg_terms", gerg_row),
        ("ancillary_temperature", "saturation_auto", |f| {
            auto_row(f, true)
        }),
        ("saturation_p_from_ancillary", "saturation_auto", |f| {
            auto_row(f, false)
        }),
    ]
}

fn data_replay<T: Float>(
    name: &str,
    stem: &str,
    f: DataFn<T>,
) -> Result<(common::Report, f64), Error> {
    let suffix = if T::MANTISSA_DIGITS == 53 { "" } else { "_f32" };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(format!("{stem}{suffix}.tsv"));
    let text = std::fs::read_to_string(path).map_err(|_| Error::InvalidInput {
        name: "fixture",
        reason: "unreadable data file",
    })?;
    let eps = T::EPSILON.to_f64();
    let (mut report, mut k_max) = (common::Report::default(), 0.0_f64);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        if c(&fields, 0) != name {
            continue;
        }
        let base = if fields.len() == 15 { 8 } else { 7 };
        report.rows += 1;
        let got = f(&fields).map(Float::to_f64);
        if c(&fields, base) != "-" {
            report.error_rows += 1;
            assert!(got.is_err(), "{stem} {name}: expected error: {line}");
            continue;
        }
        let num = |i: usize| c(&fields, base + i).parse::<f64>().unwrap_or(f64::NAN);
        let (o, scale, k) = (num(1), num(2), num(3));
        let y = got?;
        let unit = eps * scale;
        let bound = k * unit;
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
        }
        assert!((y - o).abs() <= bound, "{stem} {name}: got {y:e}: {line}");
        if c(&fields, base + 4) != "-" {
            report.x_rows += 1;
        }
        k_max = k_max.max(k);
    }
    assert!(report.rows > 0, "{stem}: no rows of {name}");
    assert!(report.worst <= k_max);
    Ok((report, k_max))
}

fn data_line<T: Float>((name, stem, f): DataEntry<T>, kind: &str) -> Result<String, Error> {
    let (report, k) = data_replay::<T>(name, stem, f)?;
    Ok(report_line(name, kind, report, k))
}

fn report_line(name: &str, kind: &str, report: common::Report, k: f64) -> String {
    let common::Report {
        rows,
        error_rows,
        x_rows,
        worst,
    } = report;
    format!(
        "  {{\"function\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{worst:.3e},\"k\":{k:.3e}}}",
    )
}

/// Layout of a table with relative tolerances: columns of the error flag, the reference
/// value and the tolerance (a column per type, or a fixed pair), plus the row rules of its test.
struct RelSpec {
    stem: &'static str,
    err: Option<usize>,
    o: usize,
    tol: Tol,
    skip: RowSkip,
    bound: RowBound,
}

type RowSkip = fn(&[&str], f64, f64, bool) -> bool;
type RowBound = fn(&[&str], f64, f64) -> f64;
type RowRules = (RowSkip, RowBound);

enum Tol {
    Columns(usize, usize),
    Fixed(f64, f64),
}

fn keep_all(_: &[&str], _: f64, _: f64, _: bool) -> bool {
    false
}

fn tol_times_o(_: &[&str], o: f64, tol: f64) -> f64 {
    tol * o.abs()
}

fn melting_skip(f: &[&str], o: f64, tol: f64, single: bool) -> bool {
    (single && o < 1e-30) || (c(f, 0) == "melting_pressure" && tol > 0.05)
}

fn melting_bound(f: &[&str], o: f64, tol: f64) -> f64 {
    if c(f, 0) == "melting_range" {
        1e-6 * o
    } else {
        tol * o
    }
}

fn ice(name: &str) -> IceForm {
    match name {
        "Ih" => IceForm::Ih,
        "III" => IceForm::III,
        "V" => IceForm::V,
        "VI" => IceForm::VI,
        _ => IceForm::VII,
    }
}

fn rel_replay<T: Float>(
    name: &str,
    spec: &RelSpec,
    f: DataFn<T>,
) -> Result<(common::Report, f64), Error> {
    let single = T::MANTISSA_DIGITS != 53;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(format!("{}.tsv", spec.stem));
    let text = std::fs::read_to_string(path).map_err(|_| Error::InvalidInput {
        name: "fixture",
        reason: "unreadable data file",
    })?;
    let eps = T::EPSILON.to_f64();
    let (mut report, mut k_max) = (common::Report::default(), 0.0_f64);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        if c(&fields, 0) != name {
            continue;
        }
        let tol = match spec.tol {
            Tol::Columns(a, b) => c(&fields, if single { b } else { a }).parse::<f64>().ok(),
            Tol::Fixed(a, b) => Some(if single { b } else { a }),
        }
        .unwrap_or(0.0);
        let o = c(&fields, spec.o).parse::<f64>().unwrap_or(f64::NAN);
        if (spec.skip)(&fields, o, tol, single) {
            continue;
        }
        report.rows += 1;
        let got = f(&fields).map(Float::to_f64);
        if spec.err.is_some_and(|e| c(&fields, e) != "-") {
            report.error_rows += 1;
            assert!(got.is_err(), "{} {name}: expected error: {line}", spec.stem);
            continue;
        }
        let y = got?;
        let bound = (spec.bound)(&fields, o, tol);
        let unit = eps * o.abs();
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
            k_max = k_max.max(bound / unit);
        }
        assert!(
            (y - o).abs() <= bound,
            "{} {name}: got {y:e}: {line}",
            spec.stem
        );
        if spec.err.is_none() {
            report.x_rows += 1;
        }
    }
    assert!(report.rows > 0, "{}: no rows of {name}", spec.stem);
    assert!(report.worst <= k_max);
    Ok((report, k_max))
}

type RelEntry<T> = (&'static str, RelSpec, DataFn<T>);

fn conductivity_row<T: Float>(f: &[&str], enhanced: bool) -> Result<T, Error> {
    if enhanced {
        let c = WaterConductivityCritical {
            cp: n(f, 3)?,
            cv: n(f, 4)?,
            viscosity: n(f, 5)?,
            drho_dp: n(f, 6)?,
            drho_dp_ref: n(f, 7)?,
        };
        water_conductivity_enhanced(n(f, 1)?, n(f, 2)?, &c)
    } else {
        water_conductivity(n(f, 1)?, n(f, 2)?)
    }
}

fn rel_spec(stem: &'static str, o: usize, tol: Tol, rules: Option<(usize, RowRules)>) -> RelSpec {
    let default: RowRules = (keep_all, tol_times_o);
    let (err, (skip, bound)) = match rules {
        Some((e, r)) => (Some(e), r),
        None => (None, default),
    };
    RelSpec {
        stem,
        err,
        o,
        tol,
        skip,
        bound,
    }
}

fn point(stem: &'static str) -> RelSpec {
    rel_spec(stem, 4, Tol::Fixed(1e-9, 2e-2), None)
}

fn conductivity() -> RelSpec {
    rel_spec("water_conductivity", 8, Tol::Columns(10, 11), None)
}

fn viscosity() -> RelSpec {
    rel_spec("water_viscosity", 5, Tol::Columns(7, 8), None)
}

fn melting() -> RelSpec {
    let rules: RowRules = (melting_skip, melting_bound);
    rel_spec("water_melting", 4, Tol::Columns(5, 6), Some((3, rules)))
}

fn rel_entries<T: Float>() -> [RelEntry<T>; 10] {
    [
        ("critical_point", point("critical_point"), |f| {
            let d = fluid_data::<T>(n(f, 1)?)?;
            let fl = d.fluid();
            let c = critical_point(
                &fl,
                T::from_f64(1.02) * fl.t_red,
                T::from_f64(1.04) * fl.rho_red,
            )?;
            nth([c.t, c.rho], f, 3)
        }),
        ("saturation_t_from_spinodal", point("critical_point"), |f| {
            let d = fluid_data::<T>(n(f, 1)?)?;
            let s = saturation_t_from_spinodal(&d.fluid(), n(f, 2)?)?;
            nth([s.p, s.rho_l, s.rho_v], f, 3)
        }),
        (
            "saturation_t_from_ancillary",
            point("critical_point"),
            |f| {
                let d = fluid_data::<T>(n(f, 1)?)?;
                let (liquid, vapor) = (anc_terms::<T>(2.0)?, anc_terms::<T>(3.0)?);
                let s = saturation_t_from_ancillary(&d.fluid(), &liquid, &vapor, n(f, 2)?)?;
                nth([s.p, s.rho_l, s.rho_v], f, 3)
            },
        ),
        ("water_conductivity", conductivity(), |f| {
            conductivity_row(f, false)
        }),
        ("water_conductivity_enhanced", conductivity(), |f| {
            conductivity_row(f, true)
        }),
        ("water_viscosity", viscosity(), |f| {
            water_viscosity(n(f, 1)?, n(f, 2)?)
        }),
        ("water_viscosity_enhanced", viscosity(), |f| {
            water_viscosity_enhanced(n(f, 1)?, n(f, 2)?, n(f, 3)?, n(f, 4)?)
        }),
        ("melting_pressure", melting(), |f| {
            melting_pressure(ice(c(f, 1)), n(f, 2)?)
        }),
        ("melting_range", melting(), |f| {
            let (lo, hi) = melting_range::<T>(ice(c(f, 1)));
            Ok(if c(f, 2) == "0" { lo } else { hi })
        }),
        ("sublimation_pressure", melting(), |f| {
            sublimation_pressure(n(f, 2)?)
        }),
    ]
}

fn rel_line<T: Float>((name, spec, f): RelEntry<T>, kind: &str) -> Result<String, Error> {
    let (report, k) = rel_replay::<T>(name, &spec, f)?;
    Ok(report_line(name, kind, report, k))
}

// Mixture functions: made-up components, mpmath references in `tests/data/mixture.tsv` and
// `tests/data/departure.tsv`; each compared value is a row, bound 64 eps max(|want|, 1).
const MIX_CASES: [(&str, &[f64]); 3] = [
    ("binary", &[0.25, 0.75]),
    ("ternary", &[0.25, 0.375, 0.375]),
    ("pure", &[1.0, 0.0]),
];

fn data_text(name: &str) -> Result<String, Error> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name);
    std::fs::read_to_string(path).map_err(|_| Error::InvalidInput {
        name: "fixture",
        reason: "unreadable data file",
    })
}

fn tally<T: Float>(report: &mut common::Report, got: T, want: f64) {
    let unit = T::EPSILON.to_f64() * want.abs().max(1.0);
    let err = (got.to_f64() - want).abs();
    assert!(err <= 64.0 * unit, "mixture: got {got:?}, want {want:e}");
    report.rows += 1;
    report.worst = report.worst.max(err / unit);
}

fn tc<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

fn mix_pure<T: Float>(n: usize) -> Vec<PureCritical<T>> {
    [(200.0, 8000.0), (300.0, 5000.0), (400.0, 3000.0)]
        .iter()
        .take(n)
        .map(|&(a, b)| PureCritical {
            t_c: tc(a),
            rho_c: tc(b),
        })
        .collect()
}

fn mix_gerg<T: Float>(n: usize) -> Vec<GergPair<T>> {
    let all = [
        [1.25, 0.875, 0.75, 1.125],
        [0.875, 1.25, 1.5, 0.75],
        [1.0625, 0.9375, 0.9375, 1.0625],
    ];
    all.iter()
        .take(n * (n - 1) / 2)
        .map(|p| GergPair {
            beta_t: tc(p[0]),
            gamma_t: tc(p[1]),
            beta_v: tc(p[2]),
            gamma_v: tc(p[3]),
        })
        .collect()
}

fn mix_lj<T: Float>(n: usize) -> Vec<LjPair<T>> {
    let all = [
        (-12.5, 2f64.powi(-16)),
        (8.0, -(2f64.powi(-17))),
        (4.0, 2f64.powi(-18)),
    ];
    all.iter()
        .take(n * (n - 1) / 2)
        .map(|&(a, b)| LjPair {
            zeta_t: tc(a),
            zeta_v: tc(b),
        })
        .collect()
}

fn with_pairs<T: Float, R>(
    n: usize,
    test: impl FnOnce(Vec<DeparturePair<'_, T>>) -> Result<R, Error>,
) -> Result<R, Error> {
    let power = [
        (0.5, 1, 0.5, 0, 0.0),
        (-0.25, 2, 1.5, 1, 1.0),
        (-0.125, 3, 0.75, 0, 0.0),
    ]
    .map(|(a, d, e, l, g)| PowerTerm {
        n: tc(a),
        d,
        t: tc(e),
        l,
        gamma: tc(g),
    });
    let gerg = [
        (2, [0.375, 1.25, 1.0, 0.5, 0.75, 0.5]),
        (1, [0.625, 2.0, 0.5, 0.25, 0.25, 0.75]),
        (3, [-0.5, 1.0, 1.25, 0.5, 0.5, 0.25]),
    ]
    .map(|(d, v)| {
        let [a, e, eta, epsilon, beta, gamma] = v.map(tc::<T>);
        GergTerm {
            n: a,
            d,
            t: e,
            eta,
            epsilon,
            beta,
            gamma,
        }
    });
    let all = [(0.75, 0..2, 0..1), (1.25, 0..2, 0..1), (1.0, 2..3, 1..3)];
    test(
        all.into_iter()
            .take(n * (n - 1) / 2)
            .map(|(f, p, g)| DeparturePair {
                f: tc(f),
                power: power.get(p).unwrap_or_default(),
                gerg: gerg.get(g).unwrap_or_default(),
            })
            .collect(),
    )
}

fn tally_departure<T: Float>(
    report: &mut common::Report,
    text: &str,
    function: &str,
    case: &str,
    d: Derivs<T>,
    dx: &[T],
) {
    let start = format!("{function}\t{case}\t");
    let row = text.lines().find_map(|l| l.strip_prefix(&start));
    let row = row.unwrap_or("");
    let got = d.to_array().into_iter().chain(dx.iter().copied());
    assert_eq!(row.split('\t').count(), 6 + dx.len(), "{start}");
    for (want, value) in row.split('\t').zip(got) {
        tally(report, value, want.parse().unwrap_or(f64::NAN));
    }
}

fn at<T: Float>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or(T::from_f64(f64::NAN))
}

fn row_index(f: &[&str]) -> Result<usize, Error> {
    c(f, 3).parse().map_err(|_| Error::InvalidInput {
        name: "fixture",
        reason: "bad index",
    })
}

fn reducing_rows<T: Float>(
    table: &str,
    case: &str,
    x: &[T],
    [rg, rl]: [&mut common::Report; 2],
) -> Result<(), Error> {
    let n = x.len();
    for (function, is_gerg) in [("reducing_gerg", true), ("reducing_lj", false)] {
        let (mut dt, mut drho) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        let r = if is_gerg {
            reducing_gerg(x, &mix_pure(n), &mix_gerg(n), &mut dt, &mut drho)?
        } else {
            reducing_lj(x, &mix_pure(n), &mix_lj(n), &mut dt, &mut drho)?
        };
        let report = if is_gerg { &mut *rg } else { &mut *rl };
        for line in table.lines() {
            let f: Vec<_> = line.split('\t').collect();
            if c(&f, 0) != function || c(&f, 1) != case {
                continue;
            }
            let got = match c(&f, 2) {
                "t_r" => r.t_r,
                "rho_r" => r.rho_r,
                "dt_r" => at(&dt, row_index(&f)?),
                _ => at(&drho, row_index(&f)?),
            };
            tally(report, got, c(&f, 4).parse().unwrap_or(f64::NAN));
        }
    }
    Ok(())
}

/// Ideal `[a1, a2, c, n, t, v, theta]` and the two residual `n` of each made-up component.
const MIX_DATA: [([f64; 7], [f64; 2]); 3] = [
    ([0.5, -0.25, 2.5, 0.75, -0.5, 1.5, 2.0], [0.5, -1.25]),
    ([-1.0, 0.5, 3.0, -0.25, 1.5, 0.5, 1.0], [-0.75, -0.5]),
    ([0.25, 1.0, 3.5, 0.125, 2.0, 2.0, 0.5], [0.25, -1.75]),
];

struct MixData<T> {
    power: Vec<[IdealPower<T>; 1]>,
    planck: Vec<[PlanckEinstein<T>; 1]>,
    terms: Vec<[PowerTerm<T>; 2]>,
}

fn mix_data<T: Float>() -> MixData<T> {
    let power_term = |n: f64, d, e, l, g| PowerTerm {
        n: tc(n),
        d,
        t: tc::<T>(e),
        l,
        gamma: tc(g),
    };
    MixData {
        power: MIX_DATA
            .iter()
            .map(|(a, _)| {
                [IdealPower {
                    n: tc(a[3]),
                    t: tc(a[4]),
                }]
            })
            .collect(),
        planck: MIX_DATA.iter().map(|(a, _)| [pe(a[5], a[6])]).collect(),
        terms: MIX_DATA
            .iter()
            .map(|(_, k)| {
                [
                    power_term(k[0], 1, 0.5, 0, 0.0),
                    power_term(k[1], 2, 1.5, 1, 1.0),
                ]
            })
            .collect(),
    }
}

fn mix_parts<T: Float>(data: &MixData<T>, n: usize) -> Vec<Component<'_, T>> {
    let rows = MIX_DATA
        .iter()
        .zip(&data.power)
        .zip(&data.planck)
        .zip(&data.terms);
    mix_pure(3)
        .into_iter()
        .zip(rows)
        .take(n)
        .map(|(critical, (((d, power), planck), terms))| Component {
            critical,
            ideal: Ideal {
                a1: tc(d.0[0]),
                a2: tc(d.0[1]),
                c: tc(d.0[2]),
                power,
                planck,
            },
            residual: Residual {
                power: terms,
                gauss: &[],
                nonanalytic: &[],
            },
        })
        .collect()
}

fn alpha_rows<T: Float>(
    table: &str,
    departures: &str,
    case: &str,
    x: &[T],
    [ma, dep, mad]: [&mut common::Report; 3],
) -> Result<(), Error> {
    let n = x.len();
    let data = mix_data::<T>();
    let parts = mix_parts(&data, n);
    let r = Reducing {
        t_r: tc(320.0),
        rho_r: tc(5120.0),
    };
    let (mut da0, mut dar) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    let m = mixture_alpha(x, &parts, r, tc(0.5), tc(1.25), &mut da0, &mut dar)?;
    for line in table.lines() {
        let f: Vec<_> = line.split('\t').collect();
        if c(&f, 0) != "mixture_alpha" || c(&f, 1) != case {
            continue;
        }
        let i = row_index(&f)?;
        let got = match c(&f, 2) {
            "ideal" => at(&m.ideal.to_array(), i),
            "residual" => at(&m.residual.to_array(), i),
            "da0" => at(&da0, i),
            _ => at(&dar, i),
        };
        tally(ma, got, c(&f, 4).parse().unwrap_or(f64::NAN));
    }
    with_pairs(n, |pairs| {
        let (mut da, mut dr) = (x.to_vec(), x.to_vec());
        let m = mixture_alpha_departure(x, &parts, r, &pairs, tc(0.5), tc(1.25), &mut da, &mut dr)?;
        tally_departure(
            mad,
            departures,
            "mixture_alpha_departure",
            case,
            m.residual,
            &dr,
        );
        let mut dx = x.to_vec();
        let d = departure(x, &pairs, tc(1.25), tc(0.875), &mut dx)?;
        tally_departure(dep, departures, "departure", case, d, &dx);
        Ok(())
    })
}

fn mixture_reports<T: Float>() -> Result<[common::Report; 5], Error> {
    let [mut rg, mut rl, mut ma, mut dep, mut mad] = [common::Report::default(); 5];
    let table = data_text("mixture.tsv")?;
    let departures = data_text("departure.tsv")?;
    for (case, fractions) in MIX_CASES {
        let x: Vec<T> = fractions.iter().map(|&v| tc(v)).collect();
        reducing_rows(&table, case, &x, [&mut rg, &mut rl])?;
        alpha_rows(&table, &departures, case, &x, [&mut ma, &mut dep, &mut mad])?;
    }
    Ok([rg, rl, ma, dep, mad])
}

fn mixture_lines() -> Result<Vec<String>, Error> {
    let names = [
        "reducing_gerg",
        "reducing_lj",
        "mixture_alpha",
        "departure",
        "mixture_alpha_departure",
    ];
    let (a, b) = (mixture_reports::<f64>()?, mixture_reports::<f32>()?);
    let mut lines = Vec::new();
    for ((name, r64), r32) in names.into_iter().zip(a).zip(b) {
        lines.push(report_line(name, "f64", r64, 64.0));
        lines.push(report_line(name, "f32", r32, 64.0));
    }
    Ok(lines)
}

fn entries<T: Float>() -> impl Iterator<Item = Entry<T>> {
    energies().into_iter().chain(states()).chain(remaining())
}

fn line<T: Float>((name, f): Entry<T>, kind: &str) -> Result<String, Error> {
    let report = common::replay::<T, _>(name, f)?;
    let k = common::rows::<T>()?
        .into_iter()
        .filter(|r| r.function == name && r.error.is_none())
        .map(|r| r.k)
        .fold(0.0_f64, f64::max);
    assert!(report.worst <= k);
    let common::Report {
        rows,
        error_rows,
        x_rows,
        worst,
    } = report;
    Ok(format!(
        "  {{\"function\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{worst:.3e},\"k\":{k:.3e}}}",
    ))
}

fn render() -> Result<String, Error> {
    let mut lines = Vec::new();
    for (f64_entry, f32_entry) in entries::<f64>().zip(entries::<f32>()) {
        lines.push(line(f64_entry, "f64")?);
        lines.push(line(f32_entry, "f32")?);
    }
    for (f64_entry, f32_entry) in data_entries::<f64>().zip(data_entries::<f32>()) {
        lines.push(data_line(f64_entry, "f64")?);
        lines.push(data_line(f32_entry, "f32")?);
    }
    for (f64_entry, f32_entry) in rel_entries::<f64>().into_iter().zip(rel_entries::<f32>()) {
        lines.push(rel_line(f64_entry, "f64")?);
        lines.push(rel_line(f32_entry, "f32")?);
    }
    lines.extend(mixture_lines()?);
    Ok(format!("[\n{}\n]\n", lines.join(",\n")))
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected output path as first argument")?;
    std::fs::write(path, render()?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    pub(super) fn rendered() -> &'static str {
        static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        TEXT.get_or_init(|| super::render().unwrap_or_default())
    }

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
        assert_eq!(rendered(), include_str!("../docs/validation-report.json"));
    }

    #[test]
    fn report_covers_all_functions_and_types_deterministically() {
        // Every read of a fixture is deterministic text, so one render shows the same bytes
        // as the committed report; the check of the bytes is the test above.
        let first = rendered();
        assert_eq!(first.lines().count(), 34 + 44 + 20 + 10);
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

// Checked fixture access for this executable; integration tests retain their shared helper.
mod common {
    use std::collections::HashMap;
    use std::fs;

    use ricemath_helmholtz::{
        AncillaryTerm, Error, Float, Fluid, GaussTerm, Ideal, IdealPower, NonAnalyticTerm, Phase,
        PlanckEinstein, PowerTerm, Residual,
    };

    #[derive(Clone, Debug)]
    pub(crate) struct Row {
        pub(crate) function: String,
        pub(crate) args: Vec<f64>,
        pub(crate) error: Option<String>,
        pub(crate) o: f64,
        pub(crate) scale: f64,
        pub(crate) k: f64,
        pub(crate) x: Option<f64>,
        pub(crate) mono: String,
        pub(crate) group: String,
    }

    fn invalid() -> Error {
        Error::InvalidInput {
            name: "fixture",
            reason: "invalid fixture data",
        }
    }

    fn num(field: &str) -> Result<f64, Error> {
        field.parse().map_err(|_| invalid())
    }

    fn opt(field: &str) -> Result<Option<f64>, Error> {
        (field != "-").then(|| num(field)).transpose()
    }

    fn fixture_text(name: &str) -> Result<String, Error> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
        fs::read_to_string(path).map_err(|_| invalid())
    }

    pub(crate) fn file_of<T: Float>() -> &'static str {
        if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        }
    }

    pub(crate) fn rows<T: Float>() -> Result<Vec<Row>, Error> {
        let name = file_of::<T>();
        let text = fixture_text(name)?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns = "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup";
        assert_eq!(lines.next(), Some(columns), "{name}: column line");
        lines
            .map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                assert_eq!(f.len(), 15, "{name}: bad row {l:?}");
                let fields = <[&str; 15]>::try_from(f.as_slice()).map_err(|_| invalid())?;
                let [function, a @ .., error, o, scale, k, x, mono, group] = fields;
                let value = error == "-";
                Ok(Row {
                    function: function.to_string(),
                    args: a
                        .into_iter()
                        .filter_map(|v| opt(v).transpose())
                        .collect::<Result<_, _>>()?,
                    error: (!value).then(|| error.to_string()),
                    o: if value { num(o)? } else { f64::NAN },
                    scale: if value { num(scale)? } else { f64::NAN },
                    k: if value { num(k)? } else { f64::NAN },
                    x: opt(x)?,
                    mono: mono.to_string(),
                    group: group.to_string(),
                })
            })
            .collect()
    }

    pub(crate) fn index(code: f64) -> Result<usize, Error> {
        if !(0.0..=1e6).contains(&code) || code.fract().to_bits() != 0 {
            return Err(invalid());
        }
        format!("{code:.0}").parse().map_err(|_| invalid())
    }

    pub(crate) fn phase(code: f64) -> Result<Phase, Error> {
        match index(code)? {
            0 => Ok(Phase::Liquid),
            1 => Ok(Phase::Vapor),
            2 => Ok(Phase::Stable),
            _ => Err(invalid()),
        }
    }

    fn field(kind: &str, code: f64, name: &str) -> Result<Vec<Vec<f64>>, Error> {
        if matches!(kind, "gauss" | "nonanalytic") && index(code)? == 0 {
            return Ok(Vec::new());
        }
        let text = fixture_text("cases.tsv")?;
        let want = index(code)?.to_string();
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 4, "cases.tsv: bad row {line:?}");
            let [row_kind, row_code, row_name, value] =
                <[&str; 4]>::try_from(f.as_slice()).map_err(|_| invalid())?;
            if row_kind == kind && row_code == want && row_name == name {
                if value == "-" {
                    return Ok(Vec::new());
                }
                return value
                    .split(';')
                    .map(|g| g.split(',').map(num).collect::<Result<_, _>>())
                    .collect();
            }
        }
        Err(invalid())
    }

    fn t<T: Float>(v: f64) -> T {
        T::from_f64(v)
    }

    fn u(v: f64) -> Result<u32, Error> {
        u32::try_from(index(v)?).map_err(|_| invalid())
    }

    #[derive(Clone, Debug)]
    pub(crate) struct IdealData<T> {
        consts: [T; 3],
        power: Vec<IdealPower<T>>,
        planck: Vec<PlanckEinstein<T>>,
    }

    impl<T: Float> IdealData<T> {
        pub(crate) fn ideal(&self) -> Ideal<'_, T> {
            let [a1, a2, c] = self.consts;
            Ideal {
                a1,
                a2,
                c,
                power: &self.power,
                planck: &self.planck,
            }
        }
    }

    // Decode each fixed-width coefficient group once, before constructing a term.
    fn terms<U, const N: usize>(
        kind: &str,
        code: f64,
        name: &str,
        make: impl Fn([f64; N]) -> Result<U, Error>,
    ) -> Result<Vec<U>, Error> {
        field(kind, code, name)?
            .into_iter()
            .map(|group| make(group.try_into().map_err(|_| invalid())?))
            .collect()
    }

    pub(crate) fn ideal_data<T: Float>(code: f64) -> Result<IdealData<T>, Error> {
        let constants = terms("ideal", code, "const", |values: [f64; 3]| Ok(values.map(t)))?;
        Ok(IdealData {
            consts: constants.into_iter().next().ok_or_else(invalid)?,
            power: terms("ideal", code, "power", |[n, e]| {
                Ok(IdealPower { n: t(n), t: t(e) })
            })?,
            planck: terms("ideal", code, "planck", |[v, theta]| {
                Ok(PlanckEinstein {
                    v: t(v),
                    theta: t(theta),
                })
            })?,
        })
    }

    // Each declaration preserves the case-file column order and conversion type.
    macro_rules! term_set {
        (@value t, $v:ident) => { t($v) };
        (@value u, $v:ident) => { u($v)? };
        ($reader:ident, $kind:literal, $term:ident, $( $field:ident: $convert:ident ),+) => {
            pub(crate) fn $reader<T: Float>(code: f64) -> Result<Vec<$term<T>>, Error> {
                terms($kind, code, "terms", |[$($field),+]| {
                    Ok($term { $($field: term_set!(@value $convert, $field)),+ })
                })
            }
        };
    }

    term_set!(power_set, "power", PowerTerm, n: t, d: u, t: t, l: u, gamma: t);
    term_set!(gauss_set, "gauss", GaussTerm,
        n: t, d: u, t: t, eta: t, beta: t, gamma: t, epsilon: t);
    term_set!(nonanalytic_set, "nonanalytic", NonAnalyticTerm,
        n: t, a: t, b: t, beta: t, big_a: t, big_b: t, big_c: t, big_d: t);
    term_set!(ancillary_set, "ancillary", AncillaryTerm, n: t, t: t);

    #[derive(Clone, Debug)]
    pub(crate) struct FluidData<T> {
        scalars: [T; 8],
        ideal: IdealData<T>,
        power: Vec<PowerTerm<T>>,
        gauss: Vec<GaussTerm<T>>,
        nonanalytic: Vec<NonAnalyticTerm<T>>,
    }

    impl<T: Float> FluidData<T> {
        pub(crate) fn fluid(&self) -> Fluid<'_, T> {
            let [
                t_red,
                rho_red,
                r,
                molar_mass,
                t_crit,
                p_crit,
                rho_crit,
                rho_max,
            ] = self.scalars;
            Fluid {
                t_red,
                rho_red,
                r,
                molar_mass,
                t_crit,
                p_crit,
                rho_crit,
                rho_max,
                ideal: self.ideal.ideal(),
                residual: Residual {
                    power: &self.power,
                    gauss: &self.gauss,
                    nonanalytic: &self.nonanalytic,
                },
            }
        }
    }

    const SCALARS: [&str; 8] = [
        "t_red",
        "rho_red",
        "r",
        "molar_mass",
        "t_crit",
        "p_crit",
        "rho_crit",
        "rho_max",
    ];

    pub(crate) fn fluid_data<T: Float>(code: f64) -> Result<FluidData<T>, Error> {
        let one = |name: &str| -> Result<f64, Error> {
            let groups = field("fluid", code, name)?;
            groups
                .first()
                .and_then(|group| group.first())
                .copied()
                .ok_or_else(invalid)
        };
        let scalars = SCALARS
            .into_iter()
            .map(|name| one(name).map(t))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(FluidData {
            scalars: scalars.try_into().map_err(|_| invalid())?,
            ideal: ideal_data(one("ideal")?)?,
            power: power_set(one("power")?)?,
            gauss: gauss_set(one("gauss")?)?,
            nonanalytic: nonanalytic_set(one("nonanalytic")?)?,
        })
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub(crate) struct Report {
        pub(crate) rows: usize,
        pub(crate) error_rows: usize,
        pub(crate) x_rows: usize,
        pub(crate) worst: f64,
    }

    fn within(err: f64, bound: f64) -> bool {
        err <= bound
    }

    fn error_matches(want: &str, got: Result<f64, Error>) -> bool {
        match want.strip_prefix("InvalidInput:") {
            Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name),
            None => matches!(
                got,
                Err(Error::NoValue { .. } | Error::NoConvergence { .. })
            ),
        }
    }

    pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Error> {
        let file = file_of::<T>();
        let eps = T::EPSILON.to_f64();
        let mut report = Report::default();
        let mut last: HashMap<String, (f64, f64)> = HashMap::new();
        for r in rows::<T>()?.iter().filter(|r| r.function == function) {
            report.rows += 1;
            let at = format!("{file} {function}{:?}", r.args);
            let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
            let got = f(&a).map(Float::to_f64);
            if let Some(want) = &r.error {
                report.error_rows += 1;
                assert!(
                    error_matches(want, got),
                    "{at}: expected {want}, got {got:?}"
                );
                continue;
            }
            let y = got?;
            let unit = eps * r.scale;
            let bound = r.k * unit;
            if unit > 0.0 {
                report.worst = report.worst.max((y - r.o).abs() / unit);
            }
            assert!(within((y - r.o).abs(), bound), "{at}: route O: got {y:e}");
            if let Some(x) = r.x {
                report.x_rows += 1;
                assert!(
                    within((y - x).abs(), bound + (x - r.o).abs()),
                    "{at}: route X"
                );
            }
            if r.mono != "-" {
                if let Some(&(py, pb)) = last.get(&r.group) {
                    let step = if r.mono == "up" { y - py } else { py - y };
                    assert!(within(-step, 2.0 * bound.max(pb)), "{at}: route P");
                }
                last.insert(r.group.clone(), (y, bound));
            }
        }
        assert!(report.rows > 0, "{file}: no rows of {function}");
        Ok(report)
    }
}
