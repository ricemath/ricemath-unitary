//! Conversions between Python values and core values, and the `export!` macro that makes the f64
//! and f32 forms of one function.
//!
//! Each input conversion follows the ctypes layer (`python/pyrmathunitary/_functions.py`): a matrix
//! with the wrong shape and a vector with the wrong length raise `ValueError`, each entry goes
//! through `complex(...)` or `float`, and a slice longer than the copy buffer of the C library
//! (256 entries) goes to the core as an empty slice. Slice inputs are read through the buffer
//! protocol when the object is a one-dimensional buffer of `f64`, `f32` or `u8` items.

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyComplex, PyFloat, PyTuple};
use ricemath_unitary::{
    ChamberMove, ChamberReduction, Complex, Error, EulerAngles, Float, KakDecomposition,
    LocalFactors, SymmetricEigen,
};

/// The length of the slice copy buffer of the C library.
const SLICE_LIMIT: usize = 256;

/// A real scalar argument (`float`).
pub(crate) fn real<T: Float>(value: &Bound<'_, PyAny>) -> PyResult<T> {
    Ok(T::from_f64(value.extract::<f64>()?))
}

/// A dimension argument (`int`).
pub(crate) fn dim(value: &Bound<'_, PyAny>) -> PyResult<usize> {
    value.extract::<usize>()
}

/// One complex entry, through the Python `complex` constructor as in the ctypes layer.
fn entry<T: Float>(value: &Bound<'_, PyAny>) -> PyResult<Complex<T>> {
    let z = value.py().get_type::<PyComplex>().call1((value,))?;
    Ok(Complex {
        re: T::from_f64(z.getattr("real")?.extract::<f64>()?),
        im: T::from_f64(z.getattr("imag")?.extract::<f64>()?),
    })
}

/// A square matrix of size `N`; a wrong shape raises `ValueError`.
fn matrix<T: Float, const N: usize>(value: &Bound<'_, PyAny>) -> PyResult<[[Complex<T>; N]; N]> {
    let shape_ok = value.len().ok() == Some(N)
        && value
            .try_iter()
            .and_then(|rows| {
                rows.map(|row| Ok(row?.len().ok() == Some(N)))
                    .collect::<PyResult<Vec<bool>>>()
            })
            .is_ok_and(|rows| rows.iter().all(|ok| *ok));
    if !shape_ok {
        return Err(PyValueError::new_err(format!(
            "matrix shape must be {N} x {N}"
        )));
    }
    let mut out = [[Complex {
        re: T::from_f64(0.0),
        im: T::from_f64(0.0),
    }; N]; N];
    for (out_row, row) in out.iter_mut().zip(value.try_iter()?) {
        for (slot, number) in out_row.iter_mut().zip(row?.try_iter()?) {
            *slot = entry(&number?)?;
        }
    }
    Ok(out)
}

/// A 2 x 2 complex matrix argument.
pub(crate) fn mat2<T: Float>(value: &Bound<'_, PyAny>) -> PyResult<[[Complex<T>; 2]; 2]> {
    matrix::<T, 2>(value)
}

/// A 4 x 4 complex matrix argument.
pub(crate) fn mat4<T: Float>(value: &Bound<'_, PyAny>) -> PyResult<[[Complex<T>; 4]; 4]> {
    matrix::<T, 4>(value)
}

/// A real vector of length `N`; a wrong length raises `ValueError`.
fn vector<T: Float, const N: usize>(value: &Bound<'_, PyAny>) -> PyResult<[T; N]> {
    if value.len()? != N {
        return Err(PyValueError::new_err(format!("vector length must be {N}")));
    }
    let mut out = [T::from_f64(0.0); N];
    for (slot, item) in out.iter_mut().zip(value.try_iter()?) {
        *slot = real(&item?)?;
    }
    Ok(out)
}

/// A real vector argument of length 3.
pub(crate) fn v3<T: Float>(value: &Bound<'_, PyAny>) -> PyResult<[T; 3]> {
    vector::<T, 3>(value)
}

/// A real vector argument of length 4.
pub(crate) fn v4<T: Float>(value: &Bound<'_, PyAny>) -> PyResult<[T; 4]> {
    vector::<T, 4>(value)
}

/// The real items of a one-dimensional buffer of `f64`, `f32` or `u8` items, or `None`.
fn buffer_items(value: &Bound<'_, PyAny>) -> Option<Vec<f64>> {
    let py = value.py();
    if let Ok(buffer) = PyBuffer::<f64>::get(value) {
        return (buffer.dimensions() == 1)
            .then(|| buffer.to_vec(py).ok())
            .flatten();
    }
    if let Ok(buffer) = PyBuffer::<f32>::get(value) {
        return (buffer.dimensions() == 1)
            .then(|| buffer.to_vec(py).ok())
            .flatten()
            .map(|items| items.into_iter().map(f64::from).collect());
    }
    if let Ok(buffer) = PyBuffer::<u8>::get(value) {
        return (buffer.dimensions() == 1)
            .then(|| buffer.to_vec(py).ok())
            .flatten()
            .map(|items| items.into_iter().map(f64::from).collect());
    }
    None
}

/// A row-major complex slice argument: a buffer of real items, or a sequence of numbers.
pub(crate) fn slice<T: Float>(value: &Bound<'_, PyAny>) -> PyResult<Vec<Complex<T>>> {
    let entries = if let Some(items) = buffer_items(value) {
        items
            .into_iter()
            .map(|x| Complex {
                re: T::from_f64(x),
                im: T::from_f64(0.0),
            })
            .collect()
    } else {
        let len = value.len()?;
        let mut entries = Vec::with_capacity(len);
        for number in value.try_iter()? {
            entries.push(entry(&number?)?);
        }
        entries
    };
    Ok(if entries.len() > SLICE_LIMIT {
        Vec::new()
    } else {
        entries
    })
}

/// The exception of a core error, with the argument position that the C library gives.
pub(crate) fn fail(module: &Bound<'_, PyModule>, error: &Error, inputs: &[&str]) -> PyErr {
    let position = match error {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|input| input == name)
            .and_then(|p| i32::try_from(p).ok()),
        _ => None,
    };
    crate::core_error(module, error, position)
}

/// A core result as a Python value: floats, complex numbers and tuples in the field order of the
/// records of the ctypes layer.
pub(crate) trait Out {
    /// Make the Python value.
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>>;
}

/// Make a tuple of Python values.
fn tuple<'py>(py: Python<'py>, items: Vec<Bound<'py, PyAny>>) -> PyResult<Bound<'py, PyAny>> {
    Ok(PyTuple::new(py, items)?.into_any())
}

impl Out for f64 {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        Ok(PyFloat::new(py, self).into_any())
    }
}

impl Out for f32 {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        Ok(PyFloat::new(py, f64::from(self)).into_any())
    }
}

impl Out for i64 {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        Ok(self.into_pyobject(py)?.into_any())
    }
}

impl Out for u32 {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        Ok(self.into_pyobject(py)?.into_any())
    }
}

impl Out for bool {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        Ok(self.into_pyobject(py)?.to_owned().into_any())
    }
}

impl<T: Float> Out for Complex<T> {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        Ok(PyComplex::from_doubles(py, self.re.to_f64(), self.im.to_f64()).into_any())
    }
}

impl<A: Out, const N: usize> Out for [A; N] {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let items = self
            .into_iter()
            .map(|a| a.out(py))
            .collect::<PyResult<Vec<_>>>()?;
        tuple(py, items)
    }
}

impl<A: Out, B: Out> Out for (A, B) {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let items = vec![self.0.out(py)?, self.1.out(py)?];
        tuple(py, items)
    }
}

impl<T: Out> Out for EulerAngles<T> {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let items = vec![
            self.theta.out(py)?,
            self.phi.out(py)?,
            self.lambda.out(py)?,
            self.phase.out(py)?,
        ];
        tuple(py, items)
    }
}

impl<T: Out> Out for SymmetricEigen<T> {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let items = vec![self.phases.out(py)?, self.o.out(py)?];
        tuple(py, items)
    }
}

impl Out for ChamberMove {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        // The kind numbers and the index field of the C header (`RM_UNITARY_MOVE_*`).
        let index = |i: usize| i64::try_from(i).unwrap_or(i64::from(i32::MAX));
        let (kind, a, b) = match self {
            ChamberMove::Shift { axis, k } => (1, index(axis), i64::from(k)),
            ChamberMove::Swap { i, j } => (2, index(i), index(j)),
            ChamberMove::Flip { i, j } => (3, index(i), index(j)),
            ChamberMove::None => (0, 0, 0),
        };
        [kind, a, b].out(py)
    }
}

impl<T: Out> Out for ChamberReduction<T> {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let moves = self
            .moves
            .into_iter()
            .take(self.count)
            .map(|m| m.out(py))
            .collect::<PyResult<Vec<_>>>()?;
        let count = i64::try_from(self.count).unwrap_or(i64::MAX);
        let items = vec![
            self.theta.out(py)?,
            self.raw.out(py)?,
            self.c.out(py)?,
            tuple(py, moves)?,
            count.out(py)?,
        ];
        tuple(py, items)
    }
}

impl<T: Float + Out> Out for LocalFactors<T> {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let items = vec![self.phase.out(py)?, self.a.out(py)?, self.b.out(py)?];
        tuple(py, items)
    }
}

impl<T: Float + Out> Out for KakDecomposition<T> {
    fn out(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        let items = vec![
            self.phase.out(py)?,
            self.a0.out(py)?,
            self.a1.out(py)?,
            self.c.out(py)?,
            self.b0.out(py)?,
            self.b1.out(py)?,
        ];
        tuple(py, items)
    }
}

/// A real slice argument (`rslice`): any sequence of numbers.
pub(crate) fn rslice<T: Float>(value: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    value.try_iter()?.map(|item| real(&item?)).collect()
}

/// Convert one argument by its kind.
macro_rules! take {
    (real, $t:ty, $x:expr) => {
        $crate::convert::real::<$t>($x)
    };
    (dim, $t:ty, $x:expr) => {
        $crate::convert::dim($x)
    };
    ($kind:ident, $t:ty, $x:expr) => {
        $crate::convert::$kind::<$t>($x)
    };
}

/// Pass one converted argument to the core: matrices and slices by reference.
macro_rules! pass {
    (mat2, $x:ident) => {
        &$x
    };
    (mat4, $x:ident) => {
        &$x
    };
    (slice, $x:ident) => {
        &$x
    };
    (rslice, $x:ident) => {
        &$x
    };
    ($kind:ident, $x:ident) => {
        $x
    };
}

/// Make the f64 form and the `_f32` form of one core function. The GIL is released around the
/// core call (pure math, no Python callback). `inputs` are the C argument names, so that an
/// error has the argument position of the C library.
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, [$($input:literal),*], ($($arg:ident: $kind:ident),*)) => {
        export!(@one $doc, $f64, f64, $core, [$($input),*], ($($arg: $kind),*));
        export!(@one $doc, $f32, f32, $core, [$($input),*], ($($arg: $kind),*));
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, [$($input:literal),*], ($($arg:ident: $kind:ident),*)) => {
        #[doc = concat!("Compute `", stringify!($name), "` in ", stringify!($t), " precision. ", $doc)]
        #[pyfunction(pass_module, signature = ($($arg),*))]
        pub(crate) fn $name<'py>(
            module: &Bound<'py, PyModule>,
            $($arg: &Bound<'py, PyAny>),*
        ) -> PyResult<Bound<'py, PyAny>> {
            $(let $arg = take!($kind, $t, $arg)?;)*
            let result = module.py().detach(move || $core($(pass!($kind, $arg)),*));
            match result {
                Ok(value) => $crate::convert::Out::out(value, module.py()),
                Err(error) => Err($crate::convert::fail(module, &error, &[$($input),*])),
            }
        }
    };
}

/// Add functions to the module.
macro_rules! add {
    ($module:ident; $($f:ident),*) => {
        $($module.add_function(wrap_pyfunction!($f, $module)?)?;)*
    };
}
