//! The Python extension module `pyrmathhelmholtz._native_pyo3` over `ricemath-helmholtz`.
//!
//! This part holds the exception classes. They have the names, base classes, fields and status
//! numbers of `python/pyrmathhelmholtz/_errors.py`. A core [`Error`] or a C status raises the class
//! that the ctypes layer raises for the same C status.

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use ricemath_helmholtz::Error;

mod functions;
mod keep;
mod mixture;

/// The Python source of the exception classes (`errors.py` next to this file).
const ERRORS_SOURCE: &core::ffi::CStr =
    match core::ffi::CStr::from_bytes_with_nul(concat!(include_str!("errors.py"), "\0").as_bytes())
    {
        Ok(source) => source,
        Err(_) => c"raise ImportError('errors.py holds a NUL byte')",
    };

/// The full name of this module; the classes carry it as `__module__`.
const MODULE_NAME: &str = "pyrmathhelmholtz._native_pyo3";

/// The class names, at the index of their status kind (0 is the base class).
pub const CLASS_NAMES: [&str; 7] = [
    "HelmholtzError",
    "InvalidInputError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The C status of the core error, as `error_code` of the C library: the kind, plus
/// `256 * (k + 1)` when an invalid input is the input at zero-based position `k` of `inputs`.
#[must_use]
pub fn status_of(error: &Error, inputs: &[&str]) -> i32 {
    match error {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|s| s == name)
            .and_then(|k| i32::try_from(k + 1).ok())
            .and_then(|k| k.checked_mul(256))
            .map_or(1, |k| 1 + k),
        Error::NoValue { .. } => 2,
        Error::NoConvergence { .. } => 3,
        _ => 6,
    }
}

/// The index into `ERRORS` of the class for this status, as `check` of the ctypes layer.
#[must_use]
pub fn class_index(status: i32) -> usize {
    let kind = status & 255;
    match usize::try_from(kind) {
        Ok(index) if (1..CLASS_NAMES.len()).contains(&index) => index,
        _ => 6,
    }
}

/// The exception for a C status, with the field name and reason of the detail.
///
/// # Errors
/// Returns the Python error if the class lookup or the construction fails.
pub(crate) fn status_error(
    m: &Bound<'_, PyModule>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let py = m.py();
    let errors = m.getattr("ERRORS")?;
    let class = errors.get_item(class_index(status))?;
    let fields = PyDict::new(py);
    fields.set_item("field", field.as_bytes())?;
    fields.set_item("reason", reason.as_bytes())?;
    fields.set_item("set", 0)?;
    let detail = py
        .import("types")?
        .getattr("SimpleNamespace")?
        .call((), Some(&fields))?;
    let value = class.call1((status, detail))?;
    Ok(PyErr::from_value(value))
}

/// The exception for a core error, raised as the C library reports it for these inputs.
///
/// # Errors
/// Returns the Python error if the class lookup or the construction fails.
pub fn core_error(m: &Bound<'_, PyModule>, error: &Error, inputs: &[&str]) -> PyResult<PyErr> {
    let (field, reason) = match error {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    status_error(m, status_of(error, inputs), field, reason)
}

/// Raises the class that the ctypes layer raises for `status`; returns `None` for status 0.
///
/// # Errors
/// Raises the class of the status when the status is not 0.
#[pyfunction]
#[pyo3(pass_module, signature = (status, field = "", reason = ""))]
fn check_status(m: &Bound<'_, PyModule>, status: i32, field: &str, reason: &str) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(status_error(m, status, field, reason)?)
}

/// Raises the class for a sample core error of `kind` (`invalid_input`, `no_value` or
/// `no_convergence`); an invalid input names `tau` of the inputs `fluid`, `delta`, `tau`.
///
/// # Errors
/// Raises the class of the core error, or `RuntimeError` for another kind.
#[pyfunction]
#[pyo3(pass_module)]
fn raise_core_error(m: &Bound<'_, PyModule>, kind: &str) -> PyResult<()> {
    let error = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "tau",
            reason: "is not finite",
        },
        "no_value" => Error::NoValue {
            reason: "the state is not stable",
        },
        "no_convergence" => Error::NoConvergence {
            reason: "the density solve",
        },
        _ => {
            return Err(PyRuntimeError::new_err(format!(
                "no sample core error of kind {kind}"
            )));
        }
    };
    Err(core_error(m, &error, &["fluid", "delta", "tau"])?)
}

/// Fills the module: the exception classes, `ERRORS`, `kind_name` and the raise functions.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    // Run the class source in a namespace whose `__name__` is this module, so that the classes
    // carry it as `__module__`; no second module enters `sys.modules`.
    let errors = PyDict::new(py);
    errors.set_item("__name__", MODULE_NAME)?;
    errors.set_item("__builtins__", py.import("builtins")?)?;
    py.run(ERRORS_SOURCE, Some(&errors), None)?;
    for name in CLASS_NAMES
        .iter()
        .chain(&["ERRORS", "KIND_NAMES", "kind_name"])
    {
        m.setattr(*name, errors.get_item(*name)?)?;
    }
    // The result classes of the derivative functions, as `RESULTS` of the ctypes package.
    let make = py.import("dataclasses")?.getattr("make_dataclass")?;
    let object = py.import("builtins")?.getattr("object")?;
    let frozen = PyDict::new(py);
    frozen.set_item("frozen", true)?;
    for name in ["derivs", "derivs_f32"] {
        let fields = ["a", "a_d", "a_t", "a_dd", "a_dt", "a_tt"].map(|f| (f, object.clone()));
        let class = make.call((name, PyList::new(py, fields)?), Some(&frozen))?;
        m.setattr(format!("_{name}"), class)?;
    }
    for (name, field_names) in [
        ("ReducingValues", ["t_r", "rho_r", "dt_dx", "drho_dx"]),
        (
            "MixtureValues",
            ["ideal", "residual", "ideal_dx", "residual_dx"],
        ),
    ] {
        let fields = field_names.map(|f| (f, object.clone()));
        let class = make.call((name, PyList::new(py, fields)?), Some(&frozen))?;
        m.setattr(format!("_{name}"), class)?;
    }
    let dep_fields = ["derivs", "dx"].map(|f| (f, object.clone()));
    let dep_class = make.call(
        ("DepartureValues", PyList::new(py, dep_fields)?),
        Some(&frozen),
    )?;
    m.setattr("_DepartureValues", dep_class)?;
    let mut names: Vec<&str> = CLASS_NAMES
        .iter()
        .chain(&["ERRORS", "check_status", "kind_name"])
        .copied()
        .collect();
    names.extend(functions::add(m)?);
    names.extend(mixture::add(m)?);
    // `setattr`, not `add`: `add` keeps its own `__all__`; this module sets `__all__` once.
    m.setattr("check_status", wrap_pyfunction!(check_status, m)?)?;
    m.setattr("raise_core_error", wrap_pyfunction!(raise_core_error, m)?)?;
    m.setattr("__all__", PyList::new(py, names)?)?;
    Ok(())
}
