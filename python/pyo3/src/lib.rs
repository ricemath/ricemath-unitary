//! The Python extension module `pyrmathunitary._native_pyo3`: the core crate through pyo3.
//!
//! This first part holds the exception classes. They have the names, bases and fields of the
//! classes of the ctypes layer (`python/pyrmathunitary/_native.py`), and a status raises the same
//! class in both layers.
//!
//! The functions are every public function of the ctypes layer, in f64 and `_f32` forms with the
//! same names and parameters. They are grouped in files by the source module of the core crate.
#![forbid(unsafe_code)]

#[macro_use]
mod convert;
mod euler;
mod extra;
mod gates;
mod keep;
mod overlap;
mod special;
mod weyl;

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_unitary::Error;

/// The full name of the module, also the `__module__` of its classes.
const MODULE: &str = "pyrmathunitary._native_pyo3";

/// Status kind of an input that fails the validation rules (C `RM_UNITARY_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// Status kind of a result that does not exist (C `RM_UNITARY_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// Status kind of an error the core crate added after this module (C `RM_UNITARY_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 5;

/// The kind of an encoded status, as `rm_unitary_error_kind` of the C library gives it.
const fn kind(code: i32) -> i32 {
    code & 255
}

/// The name of a status kind, as `rm_unitary_error_kind_name` of the C library gives it.
const fn kind_name(code: i32) -> &'static str {
    match kind(code) {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        3 => "null_pointer",
        4 => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The one mapping from a status to the exception class name; `check` of the ctypes layer uses
/// the same table.
const fn class_name(code: i32) -> &'static str {
    match kind(code) {
        INVALID_INPUT => "InvalidInputError",
        NO_VALUE => "NoValueError",
        _ => "UnitaryError",
    }
}

/// The status of a core error, with the zero-based argument position when it is known.
fn status_of(error: &Error, position: Option<i32>) -> i32 {
    let base = match error {
        Error::InvalidInput { .. } => INVALID_INPUT,
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    };
    position.map_or(base, |p| base + 256 * (p + 1))
}

/// The argument name and the reason of a core error.
fn parts_of(error: &Error) -> (&'static str, &'static str) {
    match error {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } => ("", reason),
        _ => ("", "unknown error"),
    }
}

/// Make the exception of a status, with the fields of `UnitaryError` of the ctypes layer.
fn status_error(
    module: &Bound<'_, PyModule>,
    code: i32,
    name: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let status_name = kind_name(code);
    let class = module.getattr(class_name(code))?;
    let error = class.call1((format!("{status_name}: {name}: {reason}"),))?;
    error.setattr("code", code)?;
    error.setattr("status", kind(code))?;
    error.setattr("status_name", status_name)?;
    error.setattr(
        "position",
        if code >> 8 == 0 {
            None
        } else {
            Some((code >> 8) - 1)
        },
    )?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    Ok(PyErr::from_value(error))
}

/// Make the exception of a core error. The functions of the module raise their errors here.
fn core_error(module: &Bound<'_, PyModule>, error: &Error, position: Option<i32>) -> PyErr {
    let (name, reason) = parts_of(error);
    status_error(module, status_of(error, position), name, reason).unwrap_or_else(|e| e)
}

/// Raise the exception of an encoded C status (a test hook for the status mapping).
#[pyfunction(pass_module, name = "_raise_status")]
fn raise_status(module: &Bound<'_, PyModule>, code: i32, name: &str, reason: &str) -> PyResult<()> {
    Err(status_error(module, code, name, reason)?)
}

/// Raise the exception of a core error (a test hook): `InvalidInput` of argument `u` at position
/// 0, or `NoValue` when `no_value` is true.
#[pyfunction(pass_module, name = "_raise_core_error")]
fn raise_core_error(module: &Bound<'_, PyModule>, no_value: bool) -> PyResult<()> {
    let error = if no_value {
        Error::NoValue { reason: "no value" }
    } else {
        Error::InvalidInput {
            name: "u",
            reason: "must be unitary",
        }
    };
    Err(core_error(
        module,
        &error,
        if no_value { None } else { Some(0) },
    ))
}

/// Make a class with `type(name, bases, namespace)`, so that it can have two bases.
fn new_class<'py>(
    py: Python<'py>,
    name: &str,
    doc: &str,
    bases: &Bound<'py, PyTuple>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// Make the module: the exception classes and the test hooks.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let base_bases = PyTuple::new(py, [py.get_type::<PyException>()])?;
    let base = new_class(
        py,
        "UnitaryError",
        "A C status with the error details owned by this call.",
        &base_bases,
    )?;
    let invalid_bases = PyTuple::new(py, [base.clone(), py.get_type::<PyValueError>().into_any()])?;
    let invalid = new_class(
        py,
        "InvalidInputError",
        "An input fails the native validation rules.",
        &invalid_bases,
    )?;
    let no_value_bases = PyTuple::new(
        py,
        [base.clone(), py.get_type::<PyArithmeticError>().into_any()],
    )?;
    let no_value = new_class(
        py,
        "NoValueError",
        "The requested decomposition has no value.",
        &no_value_bases,
    )?;
    module.add("UnitaryError", base)?;
    module.add("InvalidInputError", invalid)?;
    module.add("NoValueError", no_value)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    gates::register(module)?;
    euler::register(module)?;
    special::register(module)?;
    weyl::register(module)?;
    overlap::register(module)?;
    extra::register(module)?;
    Ok(())
}
