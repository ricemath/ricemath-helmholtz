//! Mixture and departure functions of `pyrmathhelmholtz._native_pyo3` (X56).
//!
//! Each function has an f64 form and an `_f32` form, with the same parameter names, limits and
//! frozen dataclass results as `pyrmathhelmholtz._mixture`. Pure math runs with the GIL released.

use pyo3::prelude::*;
use pyo3::types::PyTuple;
use rh::gerg::GergTerm;
use rh::mixture::{
    Component, DeparturePair, GergPair, LjPair, MixtureAlpha, PureCritical, Reducing, departure,
    mixture_alpha, mixture_alpha_departure, reducing_gerg, reducing_lj,
};
use rh::{
    Derivs, GaussTerm, Ideal, IdealPower, NonAnalyticTerm, PlanckEinstein, PowerTerm, Residual,
};
use ricemath_helmholtz as rh;

use crate::functions::{
    Real, Value, derivs, fault, field, finish, gauss_term, ideal_power, mapping, nonanalytic_term,
    optional, planck, power_term, terms,
};

/// Largest component count matching the C library.
const MAX_COMPONENTS: usize = 8;

/// Largest binary-pair count (`8 * 7 / 2`) matching the C library.
const MAX_PAIRS: usize = MAX_COMPONENTS * (MAX_COMPONENTS - 1) / 2;

/// Owned storage for one component's coefficient vectors.
struct OwnedComponent<T> {
    critical: PureCritical<T>,
    a1: T,
    a2: T,
    c: T,
    ideal_power: Vec<IdealPower<T>>,
    planck: Vec<PlanckEinstein<T>>,
    power: Vec<PowerTerm<T>>,
    gauss: Vec<GaussTerm<T>>,
    nonanalytic: Vec<NonAnalyticTerm<T>>,
}

impl<T: Copy> OwnedComponent<T> {
    /// Borrows this owned component as a core [`Component`].
    fn as_core(&self) -> Component<'_, T> {
        Component {
            critical: self.critical,
            ideal: Ideal {
                a1: self.a1,
                a2: self.a2,
                c: self.c,
                power: &self.ideal_power,
                planck: &self.planck,
            },
            residual: Residual {
                power: &self.power,
                gauss: &self.gauss,
                nonanalytic: &self.nonanalytic,
            },
        }
    }
}

/// Owned storage for one departure pair's coefficient vectors.
struct OwnedPair<T> {
    f: T,
    power: Vec<PowerTerm<T>>,
    gerg: Vec<GergTerm<T>>,
}

impl<T: Copy> OwnedPair<T> {
    /// Borrows this owned pair as a core [`DeparturePair`].
    fn as_core(&self) -> DeparturePair<'_, T> {
        DeparturePair {
            f: self.f,
            power: &self.power,
            gerg: &self.gerg,
        }
    }
}

/// Converts a sequence of up to `max` items using `convert`.
fn bounded<R>(
    m: &Bound<'_, PyModule>,
    obj: &Bound<'_, PyAny>,
    max: usize,
    name: &str,
    position: usize,
    convert: impl Fn(&Bound<'_, PyAny>) -> PyResult<R>,
) -> PyResult<Vec<R>> {
    let len = obj.len()?;
    if len > max {
        return Err(fault(m, 1, position, name, "the array is too long")?);
    }
    obj.try_iter()?
        .map(|item| item.and_then(|item| convert(&item)))
        .collect()
}

/// Converts a sequence of up to `MAX_COMPONENTS` floats.
fn fractions<T: Real>(m: &Bound<'_, PyModule>, obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    bounded(m, obj, MAX_COMPONENTS, "x", 0, T::get)
}

/// Converts a `PureCritical` mapping.
fn pure_critical<T: Real>(item: &Bound<'_, PyAny>) -> PyResult<PureCritical<T>> {
    mapping(item)?;
    Ok(PureCritical {
        t_c: field(item, "t_c")?,
        rho_c: field(item, "rho_c")?,
    })
}

/// Converts a `GergPair` mapping.
fn gerg_pair<T: Real>(item: &Bound<'_, PyAny>) -> PyResult<GergPair<T>> {
    mapping(item)?;
    Ok(GergPair {
        beta_t: field(item, "beta_t")?,
        gamma_t: field(item, "gamma_t")?,
        beta_v: field(item, "beta_v")?,
        gamma_v: field(item, "gamma_v")?,
    })
}

/// Converts an `LjPair` mapping.
fn lj_pair<T: Real>(item: &Bound<'_, PyAny>) -> PyResult<LjPair<T>> {
    mapping(item)?;
    Ok(LjPair {
        zeta_t: field(item, "zeta_t")?,
        zeta_v: field(item, "zeta_v")?,
    })
}

/// Converts a `Reducing` mapping.
fn reducing_of<T: Real>(item: &Bound<'_, PyAny>) -> PyResult<Reducing<T>> {
    mapping(item)?;
    Ok(Reducing {
        t_r: field(item, "t_r")?,
        rho_r: field(item, "rho_r")?,
    })
}

/// Converts a `GergTerm` mapping.
fn gerg_term<T: Real>(item: &Bound<'_, PyAny>) -> PyResult<GergTerm<T>> {
    mapping(item)?;
    Ok(GergTerm {
        n: field(item, "n")?,
        d: field(item, "d")?,
        t: field(item, "t")?,
        eta: field(item, "eta")?,
        epsilon: field(item, "epsilon")?,
        beta: field(item, "beta")?,
        gamma: field(item, "gamma")?,
    })
}

/// Converts a `Component` mapping into owned storage.
fn component_of<T: Real>(
    m: &Bound<'_, PyModule>,
    item: &Bound<'_, PyAny>,
) -> PyResult<OwnedComponent<T>> {
    mapping(item)?;
    let critical = pure_critical(&item.get_item("critical")?)?;
    let ideal = item.get_item("ideal")?;
    mapping(&ideal)?;
    let res = item.get_item("residual")?;
    mapping(&res)?;
    Ok(OwnedComponent {
        critical,
        a1: field(&ideal, "a1")?,
        a2: field(&ideal, "a2")?,
        c: field(&ideal, "c")?,
        ideal_power: terms(m, &optional(&ideal, "power")?, "power", 1, ideal_power)?,
        planck: terms(m, &optional(&ideal, "planck")?, "planck", 1, planck)?,
        power: terms(m, &optional(&res, "power")?, "power", 1, power_term)?,
        gauss: terms(m, &optional(&res, "gauss")?, "gauss", 1, gauss_term)?,
        nonanalytic: terms(
            m,
            &optional(&res, "nonanalytic")?,
            "nonanalytic",
            1,
            nonanalytic_term,
        )?,
    })
}

/// Converts a `DeparturePair` mapping into owned storage.
fn pair_of<T: Real>(
    m: &Bound<'_, PyModule>,
    item: &Bound<'_, PyAny>,
    position: usize,
) -> PyResult<OwnedPair<T>> {
    mapping(item)?;
    Ok(OwnedPair {
        f: field(item, "f")?,
        power: terms(m, &optional(item, "power")?, "power", position, power_term)?,
        gerg: terms(m, &optional(item, "gerg")?, "gerg", position, gerg_term)?,
    })
}

/// Converts a slice of floats into a Python tuple of floats.
fn float_tuple<T: Real>(py: Python<'_>, values: &[T]) -> PyResult<Py<PyAny>> {
    let widened: Vec<f64> = values.iter().map(|v| v.wide()).collect();
    Ok(PyTuple::new(py, widened)?.into_any().unbind())
}

/// Builds a frozen `ReducingValues` result object.
fn reducing_result<T: Real>(
    m: &Bound<'_, PyModule>,
    out: Reducing<T>,
    dt: &[T],
    drho: &[T],
) -> PyResult<Py<PyAny>> {
    let py = m.py();
    let class = m.getattr("_ReducingValues")?;
    let values = (
        out.t_r.wide(),
        out.rho_r.wide(),
        float_tuple(py, dt)?,
        float_tuple(py, drho)?,
    );
    Ok(class.call1(values)?.unbind())
}

/// Builds a frozen `MixtureValues` result object.
fn mixture_result<T: Real>(
    m: &Bound<'_, PyModule>,
    out: MixtureAlpha<T>,
    ideal_dx: &[T],
    residual_dx: &[T],
) -> PyResult<Py<PyAny>> {
    let py = m.py();
    let class = m.getattr("_MixtureValues")?;
    let values = (
        derivs(m, &out.ideal)?,
        derivs(m, &out.residual)?,
        float_tuple(py, ideal_dx)?,
        float_tuple(py, residual_dx)?,
    );
    Ok(class.call1(values)?.unbind())
}

/// Builds a frozen `DepartureValues` result object.
fn departure_result<T: Real>(
    m: &Bound<'_, PyModule>,
    out: Derivs<T>,
    dx: &[T],
) -> PyResult<Py<PyAny>> {
    let py = m.py();
    let class = m.getattr("_DepartureValues")?;
    let values = (derivs(m, &out)?, float_tuple(py, dx)?);
    Ok(class.call1(values)?.unbind())
}

/// `reducing_gerg` of the core.
fn reducing_gerg_of<T: Real>(
    m: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    pure: &Bound<'_, PyAny>,
    pairs: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let x = fractions::<T>(m, x)?;
    let pure = bounded(m, pure, MAX_COMPONENTS, "pure", 1, pure_critical)?;
    let pairs = bounded(m, pairs, MAX_PAIRS, "pairs", 3, gerg_pair)?;
    let (mut dt, mut drho) = (vec![T::ZERO; x.len()], vec![T::ZERO; x.len()]);
    let result = m
        .py()
        .detach(|| reducing_gerg(&x, &pure, &pairs, &mut dt, &mut drho));
    let names = [
        "x",
        "pure",
        "n",
        "pairs",
        "pairs_len",
        "dt_dx",
        "drho_dx",
        "out",
    ];
    finish(m, result, &names, |out| reducing_result(m, out, &dt, &drho))
}

/// `reducing_lj` of the core.
fn reducing_lj_of<T: Real>(
    m: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    pure: &Bound<'_, PyAny>,
    pairs: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let x = fractions::<T>(m, x)?;
    let pure = bounded(m, pure, MAX_COMPONENTS, "pure", 1, pure_critical)?;
    let pairs = bounded(m, pairs, MAX_PAIRS, "pairs", 3, lj_pair)?;
    let (mut dt, mut drho) = (vec![T::ZERO; x.len()], vec![T::ZERO; x.len()]);
    let result = m
        .py()
        .detach(|| reducing_lj(&x, &pure, &pairs, &mut dt, &mut drho));
    let names = [
        "x",
        "pure",
        "n",
        "pairs",
        "pairs_len",
        "dt_dx",
        "drho_dx",
        "out",
    ];
    finish(m, result, &names, |out| reducing_result(m, out, &dt, &drho))
}

/// `mixture_alpha` of the core.
fn mixture_alpha_of<T: Real>(
    m: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    components: &Bound<'_, PyAny>,
    reducing: &Bound<'_, PyAny>,
    delta: &Bound<'_, PyAny>,
    tau: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let x = fractions::<T>(m, x)?;
    let owned = bounded(m, components, MAX_COMPONENTS, "components", 1, |item| {
        component_of(m, item)
    })?;
    let reducing = reducing_of::<T>(reducing)?;
    let (delta, tau) = (T::get(delta)?, T::get(tau)?);
    let (mut ideal_dx, mut residual_dx) = (vec![T::ZERO; x.len()], vec![T::ZERO; x.len()]);
    let result = m.py().detach(|| {
        let borrowed: Vec<Component<'_, T>> = owned.iter().map(OwnedComponent::as_core).collect();
        mixture_alpha(
            &x,
            &borrowed,
            reducing,
            delta,
            tau,
            &mut ideal_dx,
            &mut residual_dx,
        )
    });
    let names = [
        "x",
        "components",
        "n",
        "reducing",
        "delta",
        "tau",
        "ideal_dx",
        "residual_dx",
        "out",
    ];
    finish(m, result, &names, |out| {
        mixture_result(m, out, &ideal_dx, &residual_dx)
    })
}

/// `mixture_alpha_departure` of the core.
fn mixture_alpha_departure_of<T: Real>(
    m: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    components: &Bound<'_, PyAny>,
    reducing: &Bound<'_, PyAny>,
    delta: &Bound<'_, PyAny>,
    tau: &Bound<'_, PyAny>,
    pairs: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let x = fractions::<T>(m, x)?;
    let owned = bounded(m, components, MAX_COMPONENTS, "components", 1, |item| {
        component_of(m, item)
    })?;
    let reducing = reducing_of::<T>(reducing)?;
    let (delta, tau) = (T::get(delta)?, T::get(tau)?);
    let owned_pairs = bounded(m, pairs, MAX_PAIRS, "pairs", 9, |item| pair_of(m, item, 9))?;
    let (mut ideal_dx, mut residual_dx) = (vec![T::ZERO; x.len()], vec![T::ZERO; x.len()]);
    let result = m.py().detach(|| {
        let borrowed: Vec<Component<'_, T>> = owned.iter().map(OwnedComponent::as_core).collect();
        let dep: Vec<DeparturePair<'_, T>> = owned_pairs.iter().map(OwnedPair::as_core).collect();
        mixture_alpha_departure(
            &x,
            &borrowed,
            reducing,
            &dep,
            delta,
            tau,
            &mut ideal_dx,
            &mut residual_dx,
        )
    });
    let names = [
        "x",
        "components",
        "n",
        "reducing",
        "delta",
        "tau",
        "ideal_dx",
        "residual_dx",
        "out",
        "pairs",
    ];
    finish(m, result, &names, |out| {
        mixture_result(m, out, &ideal_dx, &residual_dx)
    })
}

/// `departure` of the core.
fn departure_of<T: Real>(
    m: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    pairs: &Bound<'_, PyAny>,
    delta: &Bound<'_, PyAny>,
    tau: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let x = fractions::<T>(m, x)?;
    let owned_pairs = bounded(m, pairs, MAX_PAIRS, "pairs", 2, |item| pair_of(m, item, 2))?;
    let (delta, tau) = (T::get(delta)?, T::get(tau)?);
    let mut dx = vec![T::ZERO; x.len()];
    let result = m.py().detach(|| {
        let dep: Vec<DeparturePair<'_, T>> = owned_pairs.iter().map(OwnedPair::as_core).collect();
        departure(&x, &dep, delta, tau, &mut dx)
    });
    let names = ["x", "n", "pairs", "pairs_len", "delta", "tau", "dx", "out"];
    finish(m, result, &names, |out| departure_result(m, out, &dx))
}

/// Defines the f64 and `_f32` Python mixture functions over one generic form.
macro_rules! mix_forms {
    ($($f64:ident, $f32:ident = $imp:ident($($arg:ident),*);)*) => {
        $(
            mix_forms!(@one $f64, f64, $imp, ($($arg),*));
            mix_forms!(@one $f32, f32, $imp, ($($arg),*));
        )*
        /// Adds every mixture function to the module and returns the names.
        ///
        /// # Errors
        /// Returns the Python error of the module update.
        pub(crate) fn add(m: &Bound<'_, PyModule>) -> PyResult<Vec<&'static str>> {
            let mut names = Vec::new();
            $(
                m.setattr(stringify!($f64), wrap_pyfunction!($f64, m)?)?;
                m.setattr(stringify!($f32), wrap_pyfunction!($f32, m)?)?;
                names.push(stringify!($f64));
                names.push(stringify!($f32));
            )*
            Ok(names)
        }
    };
    (@one $name:ident, $t:ty, $imp:ident, ($($arg:ident),*)) => {
        #[doc = concat!("Evaluate ", stringify!($name), " in molar SI units; inputs are mappings and sequences.")]
        ///
        /// # Errors
        /// Raises the class of the C status, as the ctypes package does.
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($arg),*))]
        fn $name(m: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $imp::<$t>(m, $($arg),*)
        }
    };
}

mix_forms! {
    reducing_gerg, reducing_gerg_f32 = reducing_gerg_of(x, pure, pairs);
    reducing_lj, reducing_lj_f32 = reducing_lj_of(x, pure, pairs);
    mixture_alpha, mixture_alpha_f32 = mixture_alpha_of(x, components, reducing, delta, tau);
    mixture_alpha_departure, mixture_alpha_departure_f32 =
        mixture_alpha_departure_of(x, components, reducing, delta, tau, pairs);
    departure, departure_f32 = departure_of(x, pairs, delta, tau);
}
