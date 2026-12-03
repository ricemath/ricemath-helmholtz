//! Native reference stream for the WebAssembly and other language replays.
use core::fmt::Write as _;
use ricemath_helmholtz::{Error, Float};
use ricemath_helmholtz_capi::error_code;
use ricemath_helmholtz_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};
type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;
fn at<'a>(v: &[&'a str], i: usize) -> Result<&'a str> {
    v.get(i).copied().ok_or_else(|| "missing column".into())
}
fn num(s: &str) -> Result<f64> {
    Ok(s.parse()?)
}
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
        .skip(1)
        .map(|s| s.split('\t').collect())
}
fn field(kind: &str, code: f64, name: &str) -> Result<Vec<f64>> {
    for r in rows(include_str!("../../tests/fixtures/cases.tsv")) {
        if at(&r, 0)? == kind && num(at(&r, 1)?)?.to_bits() == code.to_bits() && at(&r, 2)? == name
        {
            return at(&r, 3)?
                .split([';', ','])
                .filter(|s| *s != "-")
                .map(num)
                .collect();
        }
    }
    if code.abs() < f64::EPSILON {
        return Ok(vec![]);
    }
    Err(format!("missing {kind} {code} {name}").into())
}
fn one(kind: &str, code: f64, name: &str) -> Result<f64> {
    field(kind, code, name)?
        .first()
        .copied()
        .ok_or_else(|| "empty scalar".into())
}
fn count(n: usize) -> Result<f64> {
    Ok(f64::from(u32::try_from(n)?))
}
fn ideal(code: f64) -> Result<Vec<f64>> {
    let mut a = field("ideal", code, "const")?;
    let p = field("ideal", code, "power")?;
    let e = field("ideal", code, "planck")?;
    a.extend([count(p.len() / 2)?, count(e.len() / 2)?]);
    a.extend(p);
    a.extend(e);
    Ok(a)
}
fn residual(code: f64) -> Result<Vec<f64>> {
    let mut a = Vec::new();
    let mut terms = Vec::new();
    for (kind, width) in [("power", 5), ("gauss", 7), ("nonanalytic", 8)] {
        let t = field(kind, one("fluid", code, kind)?, "terms")?;
        a.push(count(t.len() / width)?);
        terms.extend(t);
    }
    a.extend(terms);
    Ok(a)
}
fn fluid(code: f64) -> Result<Vec<f64>> {
    let mut a = Vec::new();
    for name in [
        "t_red",
        "rho_red",
        "r",
        "molar_mass",
        "t_crit",
        "p_crit",
        "rho_crit",
        "rho_max",
    ] {
        a.push(one("fluid", code, name)?);
    }
    a.extend(ideal(one("fluid", code, "ideal")?)?);
    a.extend(residual(code)?);
    Ok(a)
}
fn ancillary(code: f64) -> Result<Vec<f64>> {
    Ok(match code.to_string().as_str() {
        "4" => vec![0.125, 1.25, -0.03125, 2.5],
        "5" => vec![0.25, 0.75],
        "6" => vec![f64::NAN, 0.0],
        "7" => vec![1.0, 0.0],
        _ => field("ancillary", code, "terms")?,
    })
}
fn arguments(r: &[&str], k: usize) -> Result<Vec<f64>> {
    let n = |i| num(at(r, i)?);
    let span = |start, end| (start..end).map(n).collect::<Result<Vec<_>>>();
    let code = n(1)?;
    let mut a = match k {
        0 => ideal(code)?,
        1 => residual(code)?,
        2..=4 => span(2, 4)?,
        5..=7 | 18..=20 => span(2, 5)?,
        16..=17 => vec![n(2)?, n(4)?],
        21 => return hyperbolic(r),
        22 => return double_exp(r),
        24..=25 => return automatic(r, k),
        _ => fluid(code)?,
    };
    a.extend(tail(r, k)?);
    Ok(a)
}
fn tail(r: &[&str], k: usize) -> Result<Vec<f64>> {
    let n = |i| num(at(r, i)?);
    let span = |start, end| (start..end).map(n).collect::<Result<Vec<_>>>();
    let code = n(1)?;
    let mut a = Vec::new();
    match k {
        0..=1 | 8 | 10 | 15 | 26 => a.extend(span(2, 4)?),
        2..=4 => a.extend(field(
            ["power", "gauss", "nonanalytic"].get(k - 2).ok_or("kind")?,
            code,
            "terms",
        )?),
        5..=7 | 16..=20 => a.extend(ancillary(code)?),
        9 | 11 => a.extend(span(2, 5)?),
        12 | 29..=30 | 33 => a.extend(span(2, 6)?),
        13..=14 | 34..=35 => a.push(n(2)?),
        23 => a.push(n(3)?),
        27..=28 => a.extend(span(3, 6)?),
        31 => {
            a.extend(span(2, 4)?);
            a.extend(span(5, 7)?);
        }
        32 => a.extend(span(2, 7)?),
        36 => a.extend([100.0, 4000.0]),
        _ => return Err("unknown function".into()),
    }
    Ok(a)
}
fn hyperbolic(r: &[&str]) -> Result<Vec<f64>> {
    let code = at(r, 1)?;
    let (mut s, mut c) = if code == "2" {
        (vec![0.5, 40.0, 2.0, 0.25], vec![-0.5, 0.01, 1.25, 2.0])
    } else {
        (vec![1.5, 0.01, -0.25, 2.0], vec![0.75, 0.5, 0.125, 40.0])
    };
    let (v, i) = match code {
        "3" => (f64::NAN, 0),
        "4" => (0.0, 1),
        "7" => (40.0, 1),
        _ => (1.5, 0),
    };
    *s.get_mut(i).ok_or("sinh")? = v;
    if code == "5" {
        *c.first_mut().ok_or("cosh")? = f64::INFINITY;
    }
    if code == "6" {
        *c.get_mut(1).ok_or("cosh")? = -1.0;
    }
    let mut a = vec![num(at(r, 3)?)?, 2.0];
    a.extend(s);
    a.extend(c);
    Ok(a)
}
fn double_exp(r: &[&str]) -> Result<Vec<f64>> {
    let mut t = vec![0.75, 1.0, -0.5, 1.0, 0.5, 1.0, 0.25];
    for (name, i, v) in [
        ("n", 0, f64::NAN),
        ("d", 1, 0.0),
        ("ld", 3, 65.0),
        ("gd", 4, 0.0),
        ("lt", 5, 0.0),
        ("gt", 6, 0.0),
    ] {
        if at(r, 2)? == name {
            *t.get_mut(i).ok_or("term")? = v;
        }
    }
    let second = [-0.25, 2.0, 1.25, 2.0, 0.25, 3.0, 0.5];
    let selected = match at(r, 1)? {
        "1" => t,
        "2" => second.to_vec(),
        "3" => {
            t.extend(second);
            t
        }
        _ => return Err("set".into()),
    };
    let mut a = vec![num(at(r, 3)?)?, num(at(r, 4)?)?];
    a.extend(selected);
    Ok(a)
}
fn automatic(r: &[&str], k: usize) -> Result<Vec<f64>> {
    let n = |i| num(at(r, i)?);
    let code = n(1)?;
    let pressure = ancillary(1.0)?;
    let mut liquid = ancillary(2.0)?;
    let vapor = ancillary(3.0)?;
    for x in liquid.iter_mut().step_by(2) {
        let rounded: f32 = (*x * n(5)?).to_string().parse()?;
        *x = f64::from(rounded);
    }
    let mut a = if k == 24 {
        vec![one("fluid", code, "t_crit")?, one("fluid", code, "p_crit")?]
    } else {
        fluid(code)?
    };
    a.extend([n(4)?, n(3)?]);
    if k == 25 {
        a.push(count(pressure.len() / 2)?);
    }
    a.extend(pressure);
    if k == 25 {
        a.push(count(liquid.len() / 2)?);
        a.extend(liquid);
        a.extend(vapor);
    }
    Ok(a)
}
fn bits(a: &[f64]) -> Result<String> {
    if a.is_empty() {
        return Ok("-".into());
    }
    let mut s = String::new();
    for x in a {
        if !s.is_empty() {
            s.push(',');
        }
        write!(s, "{:016x}", x.to_bits())?;
    }
    Ok(s)
}
fn emit<T: Float>(text: &str, label: &str, out: &mut impl Write) -> Result<usize> {
    let mut count = 0;
    for (i, r) in rows(text).enumerate() {
        let name = at(&r, 0)?;
        let k = FUNCTION_NAMES
            .iter()
            .position(|s| s.to_bytes() == name.as_bytes())
            .ok_or("function")?;
        let a = arguments(&r, k)?;
        let mut values = Vec::new();
        let result = call::<T>(u32::try_from(k)?, &a, &mut values);
        let expected = at(&r, if r.len() == 12 { 7 } else { 8 })?;
        let (status, field) = match result {
            Ok(()) if expected == "-" => (0, "-"),
            Err(Fault::Core(e)) => {
                let (kind, field) = match e {
                    Error::InvalidInput { name, .. } => (format!("InvalidInput:{name}"), name),
                    Error::NoValue { .. } => ("NoValue".into(), "-"),
                    Error::NoConvergence { .. } => ("NoConvergence".into(), "-"),
                    _ => return Err(format!("unexpected error {e}").into()),
                };
                if expected != kind {
                    return Err(format!("{label}:{i}: expected {expected}, got {kind}").into());
                }
                (
                    error_code(&e, inputs(k).split(' ').collect::<Vec<_>>().as_slice()),
                    field,
                )
            }
            other => return Err(format!("{label}:{i}: expected {expected}, got {other:?}").into()),
        };
        writeln!(
            out,
            "R\t{}\t{k}\t{label}:{}\t{}\t{}\t{status}\t{field}",
            T::MANTISSA_DIGITS,
            i + 1,
            bits(&a)?,
            bits(&values)?
        )?;
        count += 1;
    }
    Ok(count)
}
fn inputs(k: usize) -> &'static str {
    match k {
        0 => "ideal delta tau",
        1 => "res delta tau",
        2..=4 | 22 => "delta tau terms",
        5 | 18 => "t_crit p_crit t terms",
        6..=7 | 19..=20 => "t_crit rho_crit t terms",
        8 | 26 => "fluid t rho",
        9 => "fluid p t phase",
        10 => "fluid p t",
        11 => "fluid t rho_l0 vapor_start",
        12 => "fluid p t0 rho_l0 vapor_start",
        13..=14 | 23 | 34..=35 => "fluid t",
        15 | 36 => "fluid t_lo t_hi",
        16..=17 => "t_crit t terms",
        21 => "tau sinh cosh",
        24 => "t_crit p_crit t_min p terms",
        25 => "fluid t_min p pressure liquid vapor",
        27 => "fluid t rho_l0 rho_v0",
        28 => "fluid t liquid0 vapor0",
        29 => "fluid p h t_lo t_hi",
        30 => "fluid p s t_lo t_hi",
        31 => "fluid t quality rho_l0 vapor_start",
        32 => "fluid p quality t0 rho_l0 vapor_start",
        _ => "fluid t rho rho_l0 vapor_start",
    }
}
fn main() -> Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    macro_rules! replay {
        ($base:literal) => {
            count += emit::<f64>(
                include_str!(concat!("../../tests/", $base, ".tsv")),
                $base,
                &mut out,
            )?;
            count += emit::<f32>(
                include_str!(concat!("../../tests/", $base, "_f32.tsv")),
                concat!($base, "_f32"),
                &mut out,
            )?;
        };
    }
    replay!("fixtures/values");
    replay!("data/ancillary_slopes");
    replay!("data/critical");
    replay!("data/double_exp");
    replay!("data/flash_ph");
    replay!("data/flash_quality");
    replay!("data/flash_trho");
    replay!("data/saturation_auto");
    replay!("data/saturation_slopes");
    replay!("data/sinh_cosh");
    replay!("data/state_derived");
    replay!("data/vaporization");
    replay!("data/virial_dt");
    writeln!(out, "END {count}")?;
    Ok(())
}
