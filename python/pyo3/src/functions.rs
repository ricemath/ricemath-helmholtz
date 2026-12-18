//! The numerical functions of `pyrmathhelmholtz._native_pyo3`, with the names, parameter names and
//! defaults of the ctypes package `pyrmathhelmholtz`.
//!
//! Source modules done here: `ideal` and `residual` (the derivative functions) and `ancillary`
//! (with `ancillary_temperature` of `saturation_p`). Each function has an f64 form and an `_f32`
//! form. Inputs are mappings and sequences of mappings, as in the ctypes package; a sequence is
//! any object with a length that iterates (a list, a tuple or a buffer such as `array.array`).
//! The pure math runs with the GIL released.

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyTuple};
use rh::residual::DoubleExpTerm;
use rh::{
    AncillaryTerm, Derivs, Error, Float, GaussTerm, Ideal, IdealPower, NonAnalyticTerm,
    PlanckEinstein, PowerTerm, Residual,
};
use ricemath_helmholtz as rh;

use crate::{core_error, status_error};

/// The largest term count of one coefficient array of the C library.
const MAX_TERMS: usize = 64;

/// A value that a mapping field or an argument gives, converted as the ctypes field type does.
pub(crate) trait Value: Sized {
    /// Converts the Python object.
    ///
    /// # Errors
    /// Returns the Python error of the conversion.
    fn get(obj: &Bound<'_, PyAny>) -> PyResult<Self>;
}

impl Value for f64 {
    fn get(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract()
    }
}

impl Value for f32 {
    fn get(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract()
    }
}

impl Value for u32 {
    fn get(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract()
    }
}

/// The float types of the two forms.
pub(crate) trait Real: Float + Value + Send + Sync + 'static {
    /// The name suffix of the result classes (`""` or `"_f32"`).
    const SUFFIX: &'static str;
    /// The value as a Python float (exact).
    fn wide(self) -> f64;
}

impl Real for f64 {
    const SUFFIX: &'static str = "";
    fn wide(self) -> f64 {
        self
    }
}

impl Real for f32 {
    const SUFFIX: &'static str = "_f32";
    fn wide(self) -> f64 {
        f64::from(self)
    }
}

/// Raises `TypeError` as `build` of the ctypes package when `item` is not a mapping.
///
/// # Errors
/// Returns `TypeError` for a non-mapping.
pub(crate) fn mapping(item: &Bound<'_, PyAny>) -> PyResult<()> {
    let abc = item.py().import("collections.abc")?.getattr("Mapping")?;
    if item.is_instance(&abc)? {
        Ok(())
    } else {
        Err(PyTypeError::new_err("C structures require a mapping"))
    }
}

/// The required field `name` of a mapping.
///
/// # Errors
/// Returns `KeyError` for a missing field or the conversion error.
pub(crate) fn field<V: Value>(item: &Bound<'_, PyAny>, name: &str) -> PyResult<V> {
    V::get(&item.get_item(name)?)
}

/// The optional sequence field `name` of a mapping (an empty tuple when it is missing).
///
/// # Errors
/// Returns the error of the `get` call.
pub(crate) fn optional<'py>(item: &Bound<'py, PyAny>, name: &str) -> PyResult<Bound<'py, PyAny>> {
    item.call_method1("get", (name, PyTuple::empty(item.py())))
}

/// The exception of the C library for a fault at the zero-based input `position`.
///
/// # Errors
/// Returns the Python error if the construction fails.
pub(crate) fn fault(
    m: &Bound<'_, PyModule>,
    kind: i32,
    position: usize,
    name: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let status = i32::try_from(position + 1)
        .ok()
        .and_then(|k| k.checked_mul(256))
        .map_or(kind, |k| kind + k);
    status_error(m, status, name, reason)
}

/// The exception of a core error found by a coefficient check of the input at `position`.
///
/// # Errors
/// Returns the Python error if the construction fails.
fn fault_of(m: &Bound<'_, PyModule>, error: &Error, position: usize) -> PyResult<PyErr> {
    match error {
        Error::InvalidInput { name, reason } => fault(m, 1, position, name, reason),
        _ => core_error(m, error, &[]),
    }
}

/// Raises the core error of a probe call, as `check_fields` of the C library.
///
/// # Errors
/// Returns the exception for an invalid input.
fn probe<V>(m: &Bound<'_, PyModule>, result: &Result<V, Error>, position: usize) -> PyResult<()> {
    match result {
        Err(error @ Error::InvalidInput { .. }) => Err(fault_of(m, error, position)?),
        _ => Ok(()),
    }
}

/// The terms of a sequence, converted by `convert`; more than 64 terms is an invalid input.
///
/// # Errors
/// Returns the conversion error, or the exception of the C library for too many terms.
pub(crate) fn terms<R>(
    m: &Bound<'_, PyModule>,
    obj: &Bound<'_, PyAny>,
    name: &str,
    position: usize,
    convert: fn(&Bound<'_, PyAny>) -> PyResult<R>,
) -> PyResult<Vec<R>> {
    let len = obj.len()?;
    let items = obj
        .try_iter()?
        .map(|item| item.and_then(|item| convert(&item)))
        .collect::<PyResult<Vec<R>>>()?;
    if len > MAX_TERMS {
        return Err(fault(
            m,
            1,
            position,
            name,
            "the array has more than 64 terms",
        )?);
    }
    Ok(items)
}

/// Defines the conversion of one term mapping to its core type.
macro_rules! term_of {
    ($name:ident: $ty:ident { $($f:ident),* }) => {
        #[doc = concat!("A `", stringify!($ty), "` from a mapping.")]
        pub(crate) fn $name<T: Real>(item: &Bound<'_, PyAny>) -> PyResult<$ty<T>> {
            mapping(item)?;
            Ok($ty { $($f: field(item, stringify!($f))?,)* })
        }
    };
}
term_of!(ideal_power: IdealPower { n, t });
term_of!(planck: PlanckEinstein { v, theta });
term_of!(power_term: PowerTerm { n, d, t, l, gamma });
term_of!(gauss_term: GaussTerm { n, d, t, eta, beta, gamma, epsilon });
term_of!(nonanalytic_term: NonAnalyticTerm { n, a, b, beta, big_a, big_b, big_c, big_d });
term_of!(ancillary_term: AncillaryTerm { n, t });
term_of!(double_exp_term: DoubleExpTerm { n, d, t, ld, gd, lt, gt });

/// The result object of a derivative set: the frozen dataclass of the module.
///
/// # Errors
/// Returns the Python error of the construction.
pub(crate) fn derivs<T: Real>(m: &Bound<'_, PyModule>, d: &Derivs<T>) -> PyResult<Py<PyAny>> {
    let class = m.getattr(format!("_derivs{}", T::SUFFIX))?;
    let values = (
        d.a.wide(),
        d.a_d.wide(),
        d.a_t.wide(),
        d.a_dd.wide(),
        d.a_dt.wide(),
        d.a_tt.wide(),
    );
    Ok(class.call1(values)?.unbind())
}

/// A scalar result as a Python float.
fn scalar<T: Real>(m: &Bound<'_, PyModule>, v: T) -> Py<PyAny> {
    PyFloat::new(m.py(), v.wide()).into_any().unbind()
}

/// The result, or the exception of the core error for these input names.
///
/// # Errors
/// Returns the exception of the core error.
pub(crate) fn finish<V>(
    m: &Bound<'_, PyModule>,
    result: Result<V, Error>,
    inputs: &[&str],
    convert: impl FnOnce(V) -> PyResult<Py<PyAny>>,
) -> PyResult<Py<PyAny>> {
    match result {
        Ok(v) => convert(v),
        Err(error) => Err(core_error(m, &error, inputs)?),
    }
}

/// `alpha0` of the core.
///
/// # Errors
/// Raises the class of the C status.
fn alpha0_of<T: Real>(
    m: &Bound<'_, PyModule>,
    ideal: &Bound<'_, PyAny>,
    delta: &Bound<'_, PyAny>,
    tau: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    mapping(ideal)?;
    let a1: T = field(ideal, "a1")?;
    let a2: T = field(ideal, "a2")?;
    let c: T = field(ideal, "c")?;
    let power = terms(m, &optional(ideal, "power")?, "power", 0, ideal_power::<T>)?;
    let planck = terms(m, &optional(ideal, "planck")?, "planck", 0, planck::<T>)?;
    let (delta, tau) = (T::get(delta)?, T::get(tau)?);
    let model = Ideal {
        a1,
        a2,
        c,
        power: &power,
        planck: &planck,
    };
    model.check().or_else(|e| Err(fault_of(m, &e, 0)?))?;
    let result = m.py().detach(|| rh::alpha0(&model, delta, tau));
    finish(m, result, &["model", "delta", "tau", "out"], |d| {
        derivs(m, &d)
    })
}

/// `alphar` of the core.
///
/// # Errors
/// Raises the class of the C status.
fn alphar_of<T: Real>(
    m: &Bound<'_, PyModule>,
    res: &Bound<'_, PyAny>,
    delta: &Bound<'_, PyAny>,
    tau: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    mapping(res)?;
    let power = terms(m, &optional(res, "power")?, "power", 0, power_term::<T>)?;
    let gauss = terms(m, &optional(res, "gauss")?, "gauss", 0, gauss_term::<T>)?;
    let nonanalytic = terms(
        m,
        &optional(res, "nonanalytic")?,
        "nonanalytic",
        0,
        nonanalytic_term::<T>,
    )?;
    let (delta, tau) = (T::get(delta)?, T::get(tau)?);
    let model = Residual {
        power: &power,
        gauss: &gauss,
        nonanalytic: &nonanalytic,
    };
    model.check().or_else(|e| Err(fault_of(m, &e, 0)?))?;
    let result = m.py().detach(|| rh::alphar(&model, delta, tau));
    finish(m, result, &["model", "delta", "tau", "out"], |d| {
        derivs(m, &d)
    })
}

/// Defines the generic form of a single-sum residual term function.
macro_rules! residual_terms {
    ($name:ident, $core:ident, $convert:ident, $field:ident) => {
        #[doc = concat!("`", stringify!($core), "` of the core.")]
        ///
        /// # Errors
        /// Raises the class of the C status.
        fn $name<T: Real>(
            m: &Bound<'_, PyModule>,
            list: &Bound<'_, PyAny>,
            delta: &Bound<'_, PyAny>,
            tau: &Bound<'_, PyAny>,
        ) -> PyResult<Py<PyAny>> {
            let list = terms(m, list, "terms", 0, $convert::<T>)?;
            let (delta, tau) = (T::get(delta)?, T::get(tau)?);
            let mut model = Residual {
                power: &[],
                gauss: &[],
                nonanalytic: &[],
            };
            model.$field = &list;
            model.check().or_else(|e| Err(fault_of(m, &e, 0)?))?;
            let result = m.py().detach(|| rh::$core(&list, delta, tau));
            finish(
                m,
                result,
                &["terms", "terms_len", "delta", "tau", "out"],
                |d| derivs(m, &d),
            )
        }
    };
}
residual_terms!(power_terms_of, power_terms, power_term, power);
residual_terms!(gauss_terms_of, gauss_terms, gauss_term, gauss);
residual_terms!(
    nonanalytic_terms_of,
    nonanalytic_terms,
    nonanalytic_term,
    nonanalytic
);

/// `sinh_cosh_terms` of the core.
///
/// # Errors
/// Raises the class of the C status.
fn sinh_cosh_terms_of<T: Real>(
    m: &Bound<'_, PyModule>,
    sinh: &Bound<'_, PyAny>,
    cosh: &Bound<'_, PyAny>,
    tau: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let sinh = terms(m, sinh, "sinh", 0, planck::<T>)?;
    let cosh = terms(m, cosh, "cosh", 2, planck::<T>)?;
    let tau = T::get(tau)?;
    probe(m, &rh::ideal::sinh_cosh_terms(&sinh, &[], T::ONE), 0)?;
    probe(m, &rh::ideal::sinh_cosh_terms(&[], &cosh, T::ONE), 2)?;
    let result = m
        .py()
        .detach(|| rh::ideal::sinh_cosh_terms(&sinh, &cosh, tau));
    finish(
        m,
        result,
        &["sinh", "sinh_len", "cosh", "cosh_len", "tau", "out"],
        |d| derivs(m, &d),
    )
}

/// `double_exp_terms` of the core.
///
/// # Errors
/// Raises the class of the C status.
fn double_exp_terms_of<T: Real>(
    m: &Bound<'_, PyModule>,
    list: &Bound<'_, PyAny>,
    delta: &Bound<'_, PyAny>,
    tau: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let list = terms(m, list, "terms", 0, double_exp_term::<T>)?;
    let (delta, tau) = (T::get(delta)?, T::get(tau)?);
    let half = T::from_f64(0.5);
    probe(m, &rh::residual::double_exp_terms(&list, half, T::ONE), 0)?;
    let result = m
        .py()
        .detach(|| rh::residual::double_exp_terms(&list, delta, tau));
    finish(
        m,
        result,
        &["terms", "terms_len", "delta", "tau", "out"],
        |d| derivs(m, &d),
    )
}

/// Defines the generic form of an ancillary function with the critical value `crit`.
macro_rules! ancillary {
    ($name:ident, $core:path, $crit:literal, $probe:expr) => {
        #[doc = concat!("`", stringify!($core), "` of the core.")]
        ///
        /// # Errors
        /// Raises the class of the C status.
        fn $name<T: Real>(
            m: &Bound<'_, PyModule>,
            list: &Bound<'_, PyAny>,
            t_crit: &Bound<'_, PyAny>,
            crit: &Bound<'_, PyAny>,
            t: &Bound<'_, PyAny>,
        ) -> PyResult<Py<PyAny>> {
            let list = terms(m, list, "terms", 0, ancillary_term::<T>)?;
            let (t_crit, crit, t) = (T::get(t_crit)?, T::get(crit)?, T::get(t)?);
            let check: fn(&[AncillaryTerm<T>]) -> Result<T, Error> = $probe;
            probe(m, &check(&list), 0)?;
            let result = m.py().detach(|| $core(&list, t_crit, crit, t));
            finish(
                m,
                result,
                &["terms", "terms_len", "t_crit", $crit, "t", "out"],
                |v| Ok(scalar(m, v)),
            )
        }
    };
}
ancillary!(
    ancillary_pressure_of,
    rh::ancillary_pressure,
    "p_crit",
    |l| rh::ancillary_pressure(l, T::ONE, T::ONE, T::from_f64(0.5))
);
ancillary!(
    ancillary_liquid_density_of,
    rh::ancillary_liquid_density,
    "rho_crit",
    |l| rh::ancillary_liquid_density(l, T::ONE, T::ONE, T::from_f64(0.5))
);
ancillary!(
    ancillary_vapor_density_of,
    rh::ancillary_vapor_density,
    "rho_crit",
    |l| rh::ancillary_vapor_density(l, T::ONE, T::ONE, T::from_f64(0.5))
);
ancillary!(
    ancillary_pressure_dt_of,
    rh::ancillary::ancillary_pressure_dt,
    "p_crit",
    |l| rh::ancillary::surface_tension(l, T::ONE, T::from_f64(0.5))
);
ancillary!(
    ancillary_liquid_density_dt_of,
    rh::ancillary::ancillary_liquid_density_dt,
    "rho_crit",
    |l| rh::ancillary::surface_tension(l, T::ONE, T::from_f64(0.5))
);
ancillary!(
    ancillary_vapor_density_dt_of,
    rh::ancillary::ancillary_vapor_density_dt,
    "rho_crit",
    |l| rh::ancillary::surface_tension(l, T::ONE, T::from_f64(0.5))
);

/// Defines the generic form of a surface tension function.
macro_rules! surface {
    ($name:ident, $core:path) => {
        #[doc = concat!("`", stringify!($core), "` of the core.")]
        ///
        /// # Errors
        /// Raises the class of the C status.
        fn $name<T: Real>(
            m: &Bound<'_, PyModule>,
            list: &Bound<'_, PyAny>,
            t_crit: &Bound<'_, PyAny>,
            t: &Bound<'_, PyAny>,
        ) -> PyResult<Py<PyAny>> {
            let list = terms(m, list, "terms", 0, ancillary_term::<T>)?;
            let (t_crit, t) = (T::get(t_crit)?, T::get(t)?);
            let half = T::from_f64(0.5);
            probe(m, &rh::ancillary::surface_tension(&list, T::ONE, half), 0)?;
            let result = m.py().detach(|| $core(&list, t_crit, t));
            finish(
                m,
                result,
                &["terms", "terms_len", "t_crit", "t", "out"],
                |v| Ok(scalar(m, v)),
            )
        }
    };
}
surface!(surface_tension_of, rh::ancillary::surface_tension);
surface!(surface_tension_dt_of, rh::ancillary::surface_tension_dt);

/// `ancillary_temperature` of the core.
///
/// # Errors
/// Raises the class of the C status.
fn ancillary_temperature_of<T: Real>(
    m: &Bound<'_, PyModule>,
    list: &Bound<'_, PyAny>,
    args: [&Bound<'_, PyAny>; 4],
) -> PyResult<Py<PyAny>> {
    let list = terms(m, list, "terms", 0, ancillary_term::<T>)?;
    let [t_crit, p_crit, t_min, p] = args;
    let (t_crit, p_crit) = (T::get(t_crit)?, T::get(p_crit)?);
    let (t_min, p) = (T::get(t_min)?, T::get(p)?);
    let half = T::from_f64(0.5);
    probe(m, &rh::ancillary::surface_tension(&list, T::ONE, half), 0)?;
    let result = m
        .py()
        .detach(|| rh::saturation_p::ancillary_temperature(&list, t_crit, p_crit, t_min, p));
    finish(
        m,
        result,
        &[
            "terms",
            "terms_len",
            "t_crit",
            "p_crit",
            "t_min",
            "p",
            "out",
        ],
        |v| Ok(scalar(m, v)),
    )
}

/// Defines the f64 and the `_f32` Python functions over one generic form.
macro_rules! forms {
    ($($f64:ident, $f32:ident = $imp:ident($($arg:ident),*) $(=> [$($arr:ident),*])?;)*) => {
        $(
            forms!(@one $f64, f64, $imp, ($($arg),*) $(, [$($arr),*])?);
            forms!(@one $f32, f32, $imp, ($($arg),*) $(, [$($arr),*])?);
        )*
        /// Adds every function to the module and returns the names.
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
        #[doc = concat!("Evaluate ", stringify!($name), " in molar SI units; inputs are mappings or term sequences.")]
        ///
        /// # Errors
        /// Raises the class of the C status, as the ctypes package does.
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($arg),*))]
        fn $name(m: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $imp::<$t>(m, $($arg),*)
        }
    };
    (@one $name:ident, $t:ty, $imp:ident, ($first:ident, $($arg:ident),*), [$($arr:ident),*]) => {
        #[doc = concat!("Evaluate ", stringify!($name), " in molar SI units; inputs are mappings or term sequences.")]
        ///
        /// # Errors
        /// Raises the class of the C status, as the ctypes package does.
        #[pyfunction]
        #[pyo3(pass_module, signature = ($first, $($arg),*))]
        fn $name(m: &Bound<'_, PyModule>, $first: &Bound<'_, PyAny>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $imp::<$t>(m, $first, [$($arr),*])
        }
    };
}

forms! {
    alpha0, alpha0_f32 = alpha0_of(ideal, delta, tau);
    alphar, alphar_f32 = alphar_of(res, delta, tau);
    power_terms, power_terms_f32 = power_terms_of(terms, delta, tau);
    gauss_terms, gauss_terms_f32 = gauss_terms_of(terms, delta, tau);
    nonanalytic_terms, nonanalytic_terms_f32 = nonanalytic_terms_of(terms, delta, tau);
    sinh_cosh_terms, sinh_cosh_terms_f32 = sinh_cosh_terms_of(sinh, cosh, tau);
    double_exp_terms, double_exp_terms_f32 = double_exp_terms_of(terms, delta, tau);
    ancillary_pressure, ancillary_pressure_f32 = ancillary_pressure_of(terms, t_crit, p_crit, t);
    ancillary_liquid_density, ancillary_liquid_density_f32 =
        ancillary_liquid_density_of(terms, t_crit, rho_crit, t);
    ancillary_vapor_density, ancillary_vapor_density_f32 =
        ancillary_vapor_density_of(terms, t_crit, rho_crit, t);
    ancillary_pressure_dt, ancillary_pressure_dt_f32 =
        ancillary_pressure_dt_of(terms, t_crit, p_crit, t);
    ancillary_liquid_density_dt, ancillary_liquid_density_dt_f32 =
        ancillary_liquid_density_dt_of(terms, t_crit, rho_crit, t);
    ancillary_vapor_density_dt, ancillary_vapor_density_dt_f32 =
        ancillary_vapor_density_dt_of(terms, t_crit, rho_crit, t);
    surface_tension, surface_tension_f32 = surface_tension_of(terms, t_crit, t);
    surface_tension_dt, surface_tension_dt_f32 = surface_tension_dt_of(terms, t_crit, t);
    ancillary_temperature, ancillary_temperature_f32 =
        ancillary_temperature_of(terms, t_crit, p_crit, t_min, p) => [t_crit, p_crit, t_min, p];
}
