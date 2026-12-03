//! Stateless C interface. Matrices are row-major, with the first qubit most significant.
//! Outputs are written only on success; returned strings are static and NUL-terminated.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_unitary::{Complex, Error, EulerAngles, Float, Mat2, Mat4};
#[cfg(all(not(feature = "std"), not(test)))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    // A firmware image links one Rust static library, which must hold the handler.
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_UNITARY_OK: i32 = 0;
/// The core reported `Error::InvalidInput`.
pub const RM_UNITARY_INVALID_INPUT: i32 = 1;
/// The core reported `Error::NoValue`.
pub const RM_UNITARY_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_UNITARY_NULL_POINTER: i32 = 3;
/// A core call panicked (with the `std` feature).
pub const RM_UNITARY_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_UNITARY_UNKNOWN_ERROR: i32 = 5;
/// Maximum dimension accepted by the core slice functions.
pub const RM_UNITARY_MAX_DIM: usize = ricemath_unitary::MAX_DIM;
/// The expected count is present.
pub const RM_UNITARY_DETAIL_EXPECTED: u32 = 1;
/// The found count is present.
pub const RM_UNITARY_DETAIL_FOUND: u32 = 2;
/// The index is present.
pub const RM_UNITARY_DETAIL_INDEX: u32 = 4;
/// The expected real value is present.
pub const RM_UNITARY_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found real value is present.
pub const RM_UNITARY_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned details shared by both floating-point precisions.
/// Numeric fields are valid only when their corresponding `set` bit is set; otherwise zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitaryErrorDetail {
    /// Encoded status, including the C argument position when known.
    pub code: i32,
    /// Valid numeric fields; currently always zero.
    pub set: u32,
    /// Expected count, if present.
    pub expected: u64,
    /// Observed count, if present.
    pub found: u64,
    /// Index, if present.
    pub index: u64,
    /// Expected real value, if present.
    pub expected_value: f64,
    /// Observed real value, if present.
    pub found_value: f64,
    /// Core argument name, as terminated UTF-8.
    pub field: [c_char; 32],
    /// Explanation, as terminated UTF-8.
    pub reason: [c_char; 128],
}
/// Small error carried until the C boundary writes the caller's detail struct.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
impl Fault {
    /// Build terminated UTF-8 details without numeric fields.
    #[must_use]
    pub fn detail(&self) -> RmUnitaryErrorDetail {
        let mut detail = RmUnitaryErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(self.field, &mut detail.field);
        copy_text(self.reason, &mut detail.reason);
        detail
    }
}
fn copy_text(text: &str, target: &mut [c_char]) {
    let mut len = text.len().min(target.len().saturating_sub(1));
    while !text.is_char_boundary(len) {
        len = len.saturating_sub(1);
    }
    for (slot, byte) in target.iter_mut().zip(text.bytes().take(len)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
/// Preserve the core field and reason alongside the encoded C status.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
// Called only with the optional writable, nonoverlapping pointer from the C boundary.
fn finish(result: Result<(), Fault>, detail: *mut RmUnitaryErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the C caller guarantees alignment and a disjoint writable struct.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
}
macro_rules! c_struct {
    ($name:ident, $core:ident, $doc:literal, {$($field:ident: $field_doc:literal),*}) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<T> { $(#[doc = $field_doc] pub $field: T,)* }
        impl<T> From<$core<T>> for $name<T> {
            fn from(value: $core<T>) -> Self { Self { $($field: value.$field,)* } }
        }
    };
}
c_struct!(RmUnitaryComplex, Complex, "A C complex number.", {
    re: "Real part.",
    im: "Imaginary part."
});
impl<T> From<RmUnitaryComplex<T>> for Complex<T> {
    fn from(z: RmUnitaryComplex<T>) -> Self {
        Self { re: z.re, im: z.im }
    }
}
macro_rules! matrix {
    ($name:ident, $core:ident, $n:literal, $doc:literal) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<T> {
            /// Row-major entries, `m[row][column]`; basis index is `2 q0 + q1` for two qubits.
            pub m: [[RmUnitaryComplex<T>; $n]; $n],
        }
        impl<T: Float> From<$core<T>> for $name<T> {
            fn from(m: $core<T>) -> Self {
                let zero = Complex::<T>::zero().into();
                let mut out = Self {
                    m: [[zero; $n]; $n],
                };
                for (to, from) in out.m.iter_mut().flatten().zip(m.iter().flatten()) {
                    *to = (*from).into();
                }
                out
            }
        }
        impl<T: Float> From<$name<T>> for $core<T> {
            fn from(m: $name<T>) -> Self {
                let mut out = [[Complex::zero(); $n]; $n];
                for (to, from) in out.iter_mut().flatten().zip(m.m.iter().flatten()) {
                    *to = (*from).into();
                }
                out
            }
        }
    };
}
matrix!(RmUnitaryMat2, Mat2, 2, "A row-major one-qubit C matrix.");
matrix!(RmUnitaryMat4, Mat4, 4, "A row-major two-qubit C matrix.");
c_struct!(RmUnitaryEulerAngles, EulerAngles, "Euler decomposition angles, all in radians.", {
    theta: "Middle rotation angle.",
    phi: "Last (left) rotation angle.",
    lambda: "First (right) rotation angle.",
    phase: "Global phase."
});
/// Symmetric unitary eigen decomposition, with phases in radians.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitarySymmetricEigen<T> {
    /// Eigenvalue phases in ascending order.
    pub phases: [T; 4],
    /// Real orthogonal eigenvectors in columns, row-major.
    pub o: [[T; 4]; 4],
}
impl<T> From<ricemath_unitary::SymmetricEigen<T>> for RmUnitarySymmetricEigen<T> {
    fn from(value: ricemath_unitary::SymmetricEigen<T>) -> Self {
        Self {
            phases: value.phases,
            o: value.o,
        }
    }
}
/// No chamber move (unused entry).
pub const RM_UNITARY_MOVE_NONE: i32 = 0;
/// Shift a coordinate by a multiple of pi/2.
pub const RM_UNITARY_MOVE_SHIFT: i32 = 1;
/// Swap two coordinates.
pub const RM_UNITARY_MOVE_SWAP: i32 = 2;
/// Flip the signs of two coordinates.
pub const RM_UNITARY_MOVE_FLIP: i32 = 3;
/// Maximum number of chamber moves.
pub const RM_UNITARY_MAX_MOVES: usize = ricemath_unitary::MAX_MOVES;
/// One step of a Weyl chamber reduction.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitaryChamberMove {
    /// One of the `RM_UNITARY_MOVE` constants.
    pub kind: i32,
    /// Shift axis or first coordinate index.
    pub a: i32,
    /// Shift multiple or second coordinate index.
    pub b: i32,
}
impl From<ricemath_unitary::ChamberMove> for RmUnitaryChamberMove {
    fn from(value: ricemath_unitary::ChamberMove) -> Self {
        use ricemath_unitary::ChamberMove;
        // Core coordinate indices are at most two; MAX preserves an invalid index if extended.
        let index = |i| i32::try_from(i).unwrap_or(i32::MAX);
        let (kind, a, b) = match value {
            ChamberMove::None => (RM_UNITARY_MOVE_NONE, 0, 0),
            ChamberMove::Shift { axis, k } => (RM_UNITARY_MOVE_SHIFT, index(axis), k),
            ChamberMove::Swap { i, j } => (RM_UNITARY_MOVE_SWAP, index(i), index(j)),
            ChamberMove::Flip { i, j } => (RM_UNITARY_MOVE_FLIP, index(i), index(j)),
        };
        Self { kind, a, b }
    }
}
/// Weyl chamber reduction; phases and coordinates are in radians.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitaryChamberReduction<T> {
    /// Adjusted half phases, summing to zero.
    pub theta: [T; 4],
    /// Coordinates before reduction.
    pub raw: [T; 3],
    /// Weyl chamber coordinates.
    pub c: [T; 3],
    /// Reduction steps in order, followed by unused entries.
    pub moves: [RmUnitaryChamberMove; RM_UNITARY_MAX_MOVES],
    /// Number of used steps.
    pub count: u32,
}
impl<T> From<ricemath_unitary::ChamberReduction<T>> for RmUnitaryChamberReduction<T> {
    fn from(value: ricemath_unitary::ChamberReduction<T>) -> Self {
        Self {
            theta: value.theta,
            raw: value.raw,
            c: value.c,
            moves: value.moves.map(Into::into),
            count: u32::try_from(value.count).unwrap_or(u32::MAX),
        }
    }
}
/// Product of two one-qubit operators and a global phase in radians.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitaryLocalFactors<T> {
    /// Global phase in radians.
    pub phase: T,
    /// Operator on the first qubit.
    pub a: RmUnitaryMat2<T>,
    /// Operator on the second qubit.
    pub b: RmUnitaryMat2<T>,
}
impl<T: Float> From<ricemath_unitary::LocalFactors<T>> for RmUnitaryLocalFactors<T> {
    fn from(value: ricemath_unitary::LocalFactors<T>) -> Self {
        Self {
            phase: value.phase,
            a: value.a.into(),
            b: value.b.into(),
        }
    }
}
/// KAK decomposition with coordinates and global phase in radians.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitaryKakDecomposition<T> {
    /// Global phase in radians.
    pub phase: T,
    /// Left operator on the first qubit.
    pub a0: RmUnitaryMat2<T>,
    /// Left operator on the second qubit.
    pub a1: RmUnitaryMat2<T>,
    /// Weyl chamber coordinates in radians.
    pub c: [T; 3],
    /// Right operator on the first qubit.
    pub b0: RmUnitaryMat2<T>,
    /// Right operator on the second qubit.
    pub b1: RmUnitaryMat2<T>,
}
impl<T: Float> From<ricemath_unitary::KakDecomposition<T>> for RmUnitaryKakDecomposition<T> {
    fn from(value: ricemath_unitary::KakDecomposition<T>) -> Self {
        Self {
            phase: value.phase,
            a0: value.a0.into(),
            a1: value.a1.into(),
            c: value.c,
            b0: value.b0.into(),
            b1: value.b1.into(),
        }
    }
}
/// Encode an error kind plus 256 times its one-based argument position, if known.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let mut indexed = inputs.iter().zip(1_i32..);
            let pos = indexed.find_map(|(input, pos)| (*input == *name).then_some(256 * pos));
            RM_UNITARY_INVALID_INPUT + pos.unwrap_or(0)
        }
        Error::NoValue { .. } => RM_UNITARY_NO_VALUE,
        _ => RM_UNITARY_UNKNOWN_ERROR,
    }
}
fn invoke(inputs: &[&str], f: impl FnOnce() -> Result<(), Error>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| Fault {
        code: RM_UNITARY_PANIC,
        field: "",
        reason: "the library had an internal error",
    })?;
    #[cfg(not(feature = "std"))]
    let result = f();
    result.map_err(|e| fault_of(&e, inputs))
}
macro_rules! ctype {
    (T, $t:ty) => { $t };
    (Out3, $t:ty) => { $t };
    (Out4, $t:ty) => { $t };
    (Bool, $t:ty) => { i32 };
    (Count, $t:ty) => { u32 };
    (ChamberReduction, $t:ty) => { RmUnitaryChamberReduction<$t> };
    (LocalFactors, $t:ty) => { RmUnitaryLocalFactors<$t> };
    (KakDecomposition, $t:ty) => { RmUnitaryKakDecomposition<$t> };
    (Complex, $t:ty) => { RmUnitaryComplex<$t> };
    (Mat2, $t:ty) => { RmUnitaryMat2<$t> };
    (Mat4, $t:ty) => { RmUnitaryMat4<$t> };
    (SymmetricEigen, $t:ty) => { RmUnitarySymmetricEigen<$t> };
    (EulerAngles, $t:ty) => { RmUnitaryEulerAngles<$t> };
}
macro_rules! argument {
    (type In3, $t:ty) => { *const $t };
    (type In4, $t:ty) => { *const $t };
    (type T, $t:ty) => { $t };
    (type $kind:ident, $t:ty) => { *const ctype!($kind, $t) };
    (null T, $arg:ident) => { false };
    (null $kind:ident, $arg:ident) => { $arg.is_null() };
    (read In3, $arg:ident, $t:ty) => {{
        // SAFETY: checked non-null; the caller supplies three aligned initialized values.
        unsafe { $arg.cast::<[$t; 3]>().read() }
    }};
    (read In4, $arg:ident, $t:ty) => {{
        // SAFETY: checked non-null; the caller supplies four aligned initialized values.
        unsafe { $arg.cast::<[$t; 4]>().read() }
    }};
    (read T, $arg:ident, $t:ty) => { $arg };
    (read $kind:ident, $arg:ident, $t:ty) => {{
        // SAFETY: export checked non-null; the caller guarantees an aligned readable struct.
        let value = unsafe { $arg.read() };
        ricemath_unitary::$kind::from(value)
    }};
    (borrow In3, $arg:ident) => { $arg };
    (borrow In4, $arg:ident) => { $arg };
    (borrow T, $arg:ident) => { $arg };
    (borrow $kind:ident, $arg:ident) => { &$arg };
}
macro_rules! output {
    (Out4, $out:ident, $value:ident) => {{
        // SAFETY: checked non-null; the caller supplies four aligned writable values.
        unsafe { $out.cast::<[_; 4]>().write($value) };
    }};
    (Out3, $out:ident, $value:ident) => {{
        // SAFETY: checked non-null; the caller supplies three aligned writable values.
        unsafe { $out.cast::<[_; 3]>().write($value) };
    }};
    ($kind:ident, $out:ident, $value:ident) => {{
        // SAFETY: checked non-null; the caller supplies an aligned writable result struct.
        unsafe { $out.write($value.into()) };
    }};
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, $module:ident::$core:ident, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        export!(@one $doc, $f64, f64, $module::$core, ($($arg: $kind),*) -> $out);
        export!(@one $doc, $f32, f32, $module::$core, ($($arg: $kind),*) -> $out);
    };
    (@one $doc:literal, $name:ident, $t:ty, $module:ident::$core:ident, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null inputs must be aligned and readable for one struct or the full array:
        /// `phases` has four values and `c` has three. Non-null output must be aligned
        /// and writable for one result struct, four values for `Out4`, or three for coordinate/invariant
        /// results. Inputs are copied before output.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does
        /// not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: argument!(type $kind, $t),)* out: *mut ctype!($out, $t), detail: *mut RmUnitaryErrorDetail) -> i32 {
            let result = if let Some(((field, _), pos)) = [$( (stringify!($arg), argument!(null $kind, $arg)),)* ("out", out.is_null())].into_iter().zip(1_i32..).find(|((_, is_null), _)| *is_null) {
                Err(Fault { code: RM_UNITARY_NULL_POINTER + 256 * pos, field, reason: "the pointer is null" })
            } else {
                invoke(&[$(stringify!($arg),)* "out"], || {
                    $(let $arg = argument!(read $kind, $arg, $t);)*
                    let value = ricemath_unitary::$module::$core($(argument!(borrow $kind, $arg)),*)?;
                    output!($out, out, value);
                    Ok(())
                })
            };
            finish(result, detail)
        }
    };
}
export!("X rotation; theta is in radians.", rm_unitary_rx, rm_unitary_rx_f32, gates::rx, (theta: T) -> Mat2);
export!("Y rotation; theta is in radians.", rm_unitary_ry, rm_unitary_ry_f32, gates::ry, (theta: T) -> Mat2);
export!("Z rotation; theta is in radians.", rm_unitary_rz, rm_unitary_rz_f32, gates::rz, (theta: T) -> Mat2);
export!("U3 gate; angles are in radians.", rm_unitary_u3, rm_unitary_u3_f32, gates::u3, (theta: T, phi: T, lambda: T) -> Mat2);
export!("Canonical gate; a, b and c are in radians.", rm_unitary_canonical_gate, rm_unitary_canonical_gate_f32, gates::canonical_gate, (a: T, b: T, c: T) -> Mat4);
export!("Kronecker product of dimensionless matrices.", rm_unitary_kron, rm_unitary_kron_f32, gates::kron, (a: Mat2, b: Mat2) -> Mat4);
export!("ZYZ decomposition; output angles are in radians.", rm_unitary_zyz_angles, rm_unitary_zyz_angles_f32, euler_zyz::zyz_angles, (u: Mat2) -> EulerAngles);
export!("U3 decomposition; output angles are in radians.", rm_unitary_u3_angles, rm_unitary_u3_angles_f32, euler_zyz::u3_angles, (u: Mat2) -> EulerAngles);
export!("ZXZ decomposition; output angles are in radians.", rm_unitary_zxz_angles, rm_unitary_zxz_angles_f32, euler_zxz::zxz_angles, (u: Mat2) -> EulerAngles);
export!("Change a dimensionless operator to the magic basis.", rm_unitary_magic_basis, rm_unitary_magic_basis_f32, special::magic_basis, (u: Mat4) -> Mat4);
export!("Change a dimensionless operator from the magic basis.", rm_unitary_from_magic_basis, rm_unitary_from_magic_basis_f32, special::from_magic_basis, (y: Mat4) -> Mat4);
export!("Symmetric unitary eigen decomposition; phases are in radians.", rm_unitary_symmetric_unitary_eigen, rm_unitary_symmetric_unitary_eigen_f32, symunitary::symmetric_unitary_eigen, (m: Mat4) -> SymmetricEigen);
export!("Reduce four phases in radians to the Weyl chamber.", rm_unitary_weyl_chamber, rm_unitary_weyl_chamber_f32, chamber::weyl_chamber, (phases: In4) -> ChamberReduction);
export!("Weyl chamber coordinates in radians (three output values).", rm_unitary_weyl_coordinates, rm_unitary_weyl_coordinates_f32, weyl::weyl_coordinates, (u: Mat4) -> Out3);
export!("Dimensionless invariants: re G1, im G1, G2 (three output values).", rm_unitary_makhlin_invariants, rm_unitary_makhlin_invariants_f32, invariants::makhlin_invariants, (u: Mat4) -> Out3);
export!("Dimensionless invariants from three Weyl coordinates in radians.", rm_unitary_makhlin_from_weyl, rm_unitary_makhlin_from_weyl_f32, invariants::makhlin_from_weyl, (c: In3) -> Out3);
export!("KAK decomposition; coordinates and global phase are in radians.", rm_unitary_kak_decompose, rm_unitary_kak_decompose_f32, kak::kak_decompose, (u: Mat4) -> KakDecomposition);
export!("Kronecker factors; global phase is in radians.", rm_unitary_kron_factor, rm_unitary_kron_factor_f32, local::kron_factor, (u: Mat4) -> LocalFactors);
// C callers guarantee readable, aligned entries for bounded lengths; long slices are not read.
unsafe fn copy_slice<T: Float>(
    input: (*const RmUnitaryComplex<T>, usize),
    buffer: &mut [Complex<T>; 256],
) -> &[Complex<T>] {
    let (ptr, len) = input;
    if len > buffer.len() {
        return &[];
    }
    // SAFETY: the boundary checked non-null; the caller guarantees len initialized entries.
    let source = unsafe { core::slice::from_raw_parts(ptr, len) };
    for (to, from) in buffer.iter_mut().zip(source) {
        *to = (*from).into();
    }
    buffer.get(..len).unwrap_or(&[])
}
// The exported boundary supplies valid pointers or null, and disjoint writable output.
unsafe fn slice_call<T: Float, R, C: From<R>>(
    d: usize,
    u: (*const RmUnitaryComplex<T>, usize),
    v: Option<(*const RmUnitaryComplex<T>, usize)>,
    out: *mut C,
    core: impl FnOnce(usize, &[Complex<T>], &[Complex<T>]) -> Result<R, Error>,
) -> Result<(), Fault> {
    let inputs: &[&str] = if v.is_some() {
        &["d", "u", "u_len", "v", "v_len", "out"]
    } else {
        &["d", "u", "u_len", "out"]
    };
    for (field, null, pos) in [
        ("u", u.0.is_null(), 2),
        ("v", v.is_some_and(|p| p.0.is_null()), 4),
        ("out", out.is_null(), if v.is_some() { 6 } else { 4 }),
    ] {
        if null {
            return Err(Fault {
                code: RM_UNITARY_NULL_POINTER + 256 * pos,
                field,
                reason: "the pointer is null",
            });
        }
    }
    invoke(inputs, || {
        let mut ub = [Complex::zero(); 256];
        let mut vb = [Complex::zero(); 256];
        // SAFETY: all required pointers passed the null checks; the C caller supplies readable entries.
        let us = unsafe { copy_slice(u, &mut ub) };
        let vs = if let Some(v) = v {
            // SAFETY: the same checked boundary contract applies to v.
            unsafe { copy_slice(v, &mut vb) }
        } else {
            &[]
        };
        let value = core(d, us, vs)?;
        // SAFETY: checked non-null above; the caller supplies aligned writable storage.
        unsafe { out.write(value.into()) };
        Ok(())
    })
}
macro_rules! slice_export {
    ($doc:literal, $f64:ident, $f32:ident, $module:ident::$core:ident, ($($v:ident, $v_len:ident)?) -> $out:ident) => {
        slice_export!(@one $doc, $f64, f64, $module::$core, ($($v, $v_len)?) -> $out);
        slice_export!(@one $doc, $f32, f32, $module::$core, ($($v, $v_len)?) -> $out);
    };
    (@one $doc:literal, $name:ident, $t:ty, $module:ident::$core:ident, ($($v:ident, $v_len:ident)?) -> $out:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null slice pointers must be aligned and readable for their lengths when at most
        /// 256 entries. Non-null output must be aligned and writable for one value. Inputs are
        /// copied before output. `detail` is null or aligned, writable and disjoint from all
        /// arguments; each call in progress uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(d: usize, u: *const RmUnitaryComplex<$t>, u_len: usize, $($v: *const RmUnitaryComplex<$t>, $v_len: usize,)? out: *mut ctype!($out, $t), detail: *mut RmUnitaryErrorDetail) -> i32 {
            let v = None$(.or(Some(($v, $v_len))))?;
            // SAFETY: forwards the documented C pointer contract to the shared boundary helper.
            let result = unsafe { slice_call(d, (u, u_len), v, out, |d, u, _v| ricemath_unitary::$module::$core(d, u $(, {let _ = stringify!($v); _v})?)) };
            finish(result, detail)
        }
    };
}
slice_export!("Dimensionless unitarity defect of a row-major operator.", rm_unitary_unitarity_defect, rm_unitary_unitarity_defect_f32, overlap::unitarity_defect, () -> T);
slice_export!("Dimensionless trace overlap of row-major operators.", rm_unitary_trace_overlap, rm_unitary_trace_overlap_f32, overlap::trace_overlap, (v, v_len) -> Complex);
slice_export!("Dimensionless process fidelity.", rm_unitary_process_fidelity, rm_unitary_process_fidelity_f32, fidelity::process_fidelity, (v, v_len) -> T);
slice_export!("Dimensionless average gate fidelity.", rm_unitary_average_gate_fidelity, rm_unitary_average_gate_fidelity_f32, fidelity::average_gate_fidelity, (v, v_len) -> T);
slice_export!("Dimensionless average gate infidelity.", rm_unitary_average_gate_infidelity, rm_unitary_average_gate_infidelity_f32, fidelity::average_gate_infidelity, (v, v_len) -> T);
slice_export!("Dimensionless Frobenius distance.", rm_unitary_frobenius_distance, rm_unitary_frobenius_distance_f32, distance::frobenius_distance, (v, v_len) -> T);
slice_export!("Dimensionless distance up to global phase.", rm_unitary_phase_invariant_distance, rm_unitary_phase_invariant_distance_f32, distance::phase_invariant_distance, (v, v_len) -> T);
macro_rules! special_export {
    ($name:ident, $t:ty) => {
        /// Special unitary polar factor and global phase in radians: `u = exp(i g) x`.
        ///
        /// # Safety
        /// Non-null input must be aligned and readable for one struct. Non-null outputs must
        /// be aligned and writable for one value each and must not overlap each other.
        /// `detail` is null or aligned, writable and disjoint from all arguments. Each call
        /// in progress uses its own detail struct. Inputs are copied before output.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            u: *const RmUnitaryMat4<$t>,
            out_x: *mut RmUnitaryMat4<$t>,
            out_g: *mut $t,
            detail: *mut RmUnitaryErrorDetail,
        ) -> i32 {
            let result = if let Some(((field, _), pos)) = [
                ("u", u.is_null()),
                ("out_x", out_x.is_null()),
                ("out_g", out_g.is_null()),
            ]
            .into_iter()
            .zip(1_i32..)
            .find(|((_, null), _)| *null)
            {
                Err(Fault {
                    code: RM_UNITARY_NULL_POINTER + 256 * pos,
                    field,
                    reason: "the pointer is null",
                })
            } else {
                invoke(&["u", "out_x", "out_g"], || {
                    // SAFETY: checked non-null; the caller guarantees an aligned readable struct.
                    let u = Mat4::from(unsafe { u.read() });
                    let (x, g) = ricemath_unitary::special_unitary(&u)?;
                    // SAFETY: both checked non-null; the caller guarantees disjoint writable outputs.
                    unsafe {
                        out_x.write(x.into());
                        out_g.write(g);
                    }
                    Ok(())
                })
            };
            finish(result, detail)
        }
    };
}
special_export!(rm_unitary_special_unitary, f64);
special_export!(rm_unitary_special_unitary_f32, f32);
/// Extract the kind from an encoded status.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitary_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static NUL-terminated name of a status kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitary_error_kind_name(code: i32) -> *const c_char {
    match rm_unitary_error_kind(code) {
        RM_UNITARY_OK => c"ok",
        RM_UNITARY_INVALID_INPUT => c"invalid_input",
        RM_UNITARY_NO_VALUE => c"no_value",
        RM_UNITARY_NULL_POINTER => c"null_pointer",
        RM_UNITARY_PANIC => c"panic",
        RM_UNITARY_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the static NUL-terminated core version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitary_version() -> *const c_char {
    static VERSION: [u8; ricemath_unitary::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_unitary::VERSION.len() + 1];
        let mut rest = ricemath_unitary::VERSION.as_bytes();
        let mut target: &mut [u8] = &mut bytes;
        while let ([head, tail @ ..], [slot, slots @ ..]) = (rest, target) {
            *slot = *head;
            rest = tail;
            target = slots;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use super::{
        RmUnitaryComplex as CComplex, RmUnitaryEulerAngles as CEuler, RmUnitaryMat2 as C2,
        RmUnitaryMat4 as C4,
    };
    use core::mem::{offset_of, size_of};
    use ricemath_unitary::{euler_zxz, euler_zyz, gates};
    macro_rules! call {
        ($f:ident($($arg:expr),* $(,)?)) => {{
            // SAFETY: test arguments are live aligned objects or deliberately null pointers.
            unsafe { $f($($arg,)* core::ptr::null_mut()) }
        }};
    }
    fn text<const N: usize>(bytes: &[c_char; N], expected: &str) {
        let bytes = bytes.map(|b| {
            let [byte] = b.to_ne_bytes();
            byte
        });
        let end = bytes.iter().position(|b| *b == 0).expect("terminator");
        assert_eq!(
            core::str::from_utf8(bytes.get(..end).expect("text")),
            Ok(expected)
        );
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
    }
    fn check_detail(d: &RmUnitaryErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0);
        assert_eq!(d.found_value.to_bits(), 0);
        text(&d.field, field);
        text(&d.reason, reason);
    }
    fn dirty_detail() -> RmUnitaryErrorDetail {
        RmUnitaryErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: u64::MAX,
            found: u64::MAX,
            index: u64::MAX,
            expected_value: 7.0,
            found_value: 8.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmUnitaryErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmUnitaryErrorDetail, code),
                offset_of!(RmUnitaryErrorDetail, set),
                offset_of!(RmUnitaryErrorDetail, expected),
                offset_of!(RmUnitaryErrorDetail, found),
                offset_of!(RmUnitaryErrorDetail, index),
                offset_of!(RmUnitaryErrorDetail, expected_value),
                offset_of!(RmUnitaryErrorDetail, found_value),
                offset_of!(RmUnitaryErrorDetail, field),
                offset_of!(RmUnitaryErrorDetail, reason),
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_UNITARY_DETAIL_EXPECTED,
                RM_UNITARY_DETAIL_FOUND,
                RM_UNITARY_DETAIL_INDEX,
                RM_UNITARY_DETAIL_EXPECTED_VALUE,
                RM_UNITARY_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }
    #[test]
    fn core_faults_and_text_boundaries() {
        let e = Error::InvalidInput {
            name: "phi",
            reason: "must be finite",
        };
        check_detail(
            &fault_of(&e, &["theta", "phi", "lambda", "out"]).detail(),
            513,
            "phi",
            "must be finite",
        );
        check_detail(
            &fault_of(&e, &["theta"]).detail(),
            1,
            "phi",
            "must be finite",
        );
        let reason = "not a product of one-qubit operators";
        check_detail(
            &fault_of(&Error::NoValue { reason }, &[]).detail(),
            2,
            "",
            reason,
        );
        for (field, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let d = Fault {
                code: 1,
                field,
                reason: field,
            }
            .detail();
            check_detail(&d, 1, expected, field);
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut d = dirty_detail();
        let result = invoke(&[], || panic!("test panic"));
        assert_eq!(finish(result, &raw mut d), 4);
        check_detail(&d, 4, "", "the library had an internal error");
    }
    #[cfg(feature = "std")]
    #[test]
    fn independent_threads() {
        let threads = [0, 1, 2, 3].map(|i| {
            std::thread::spawn(move || {
                let mut d = dirty_detail();
                let mut out64 = C2::from([[Complex::<f64>::zero(); 2]; 2]);
                let mut out32 = C2::from([[Complex::<f32>::zero(); 2]; 2]);
                let code = match i {
                    // SAFETY: both pointers refer to live disjoint writable objects.
                    0 => unsafe { rm_unitary_rx(f64::NAN, &raw mut out64, &raw mut d) },
                    // SAFETY: both pointers refer to live disjoint writable objects.
                    1 => unsafe {
                        rm_unitary_u3_f32(0.0, f32::NAN, 0.0, &raw mut out32, &raw mut d)
                    },
                    // SAFETY: both pointers refer to live disjoint writable objects.
                    2 => unsafe { rm_unitary_u3(0.0, 0.0, f64::NAN, &raw mut out64, &raw mut d) },
                    // SAFETY: output is deliberately null; details are writable.
                    _ => unsafe { rm_unitary_rx_f32(0.0, core::ptr::null_mut(), &raw mut d) },
                };
                (code, d)
            })
        });
        for ((thread, name), code) in threads
            .into_iter()
            .zip(["theta", "phi", "lambda", "out"])
            .zip([257, 513, 769, 515])
        {
            let (actual, d) = thread.join().expect("thread");
            assert_eq!(actual, code);
            let reason = if name == "out" {
                "the pointer is null"
            } else {
                "must be finite"
            };
            check_detail(&d, code, name, reason);
        }
    }

    macro_rules! failed {
        ($d:ident, $ptr:ident, $with:ident, $code:expr, $field:literal, $reason:literal, $f:ident($($arg:expr),*)) => {{
            $d = dirty_detail();
            // SAFETY: pointers refer to live disjoint objects, or are null.
            assert_eq!(unsafe { $f($($arg,)* $ptr) }, $code);
            if $with { check_detail(&$d, $code, $field, $reason); }
            else { assert_eq!($d, dirty_detail()); }
        }};
    }
    macro_rules! precision {
        ($module:ident, $t:ty; $rx:ident, $ry:ident, $rz:ident, $u3:ident, $can:ident, $kron:ident, $zyz:ident, $ua:ident, $zxz:ident) => {
            mod $module {
                use super::*;
                fn matrix<const N: usize>(a: [[CComplex<$t>; N]; N], b: [[Complex<$t>; N]; N]) {
                    for (x, y) in a.iter().flatten().zip(b.iter().flatten()) {
                        assert_eq!(x.re.to_bits(), y.re.to_bits());
                        assert_eq!(x.im.to_bits(), y.im.to_bits());
                    }
                }
                fn angles(a: CEuler<$t>, b: EulerAngles<$t>) {
                    for (x, y) in [a.theta, a.phi, a.lambda, a.phase]
                        .into_iter()
                        .zip([b.theta, b.phi, b.lambda, b.phase])
                    {
                        assert_eq!(x.to_bits(), y.to_bits());
                    }
                }
                #[test]
                fn core_bits() -> Result<(), Error> {
                    let mut out = C2::from([[Complex::zero(); 2]; 2]);
                    for theta in [0.0, 0.5, <$t as Float>::PI] {
                        assert_eq!(call!($rx(theta, &mut out)), 0);
                        matrix(out.m, gates::rx(theta)?);
                        assert_eq!(call!($ry(theta, &mut out)), 0);
                        matrix(out.m, gates::ry(theta)?);
                        assert_eq!(call!($rz(theta, &mut out)), 0);
                        matrix(out.m, gates::rz(theta)?);
                    }
                    assert_eq!(call!($rx(0.0, &mut out)), 0);
                    for (i, row) in out.m.iter().enumerate() {
                        for (j, z) in row.iter().enumerate() {
                            let expected: $t = if i == j { 1.0 } else { 0.0 };
                            assert_eq!(z.re.to_bits(), expected.to_bits());
                            assert_eq!(z.im.abs().to_bits(), <$t as Float>::ZERO.to_bits());
                        }
                    }
                    assert_eq!(call!($u3(0.1, 0.2, 0.3, &mut out)), 0);
                    matrix(out.m, gates::u3(0.1, 0.2, 0.3)?);
                    let mut large = C4::from([[Complex::zero(); 4]; 4]);
                    assert_eq!(call!($can(0.1, 0.2, 0.3, &mut large)), 0);
                    matrix(large.m, gates::canonical_gate(0.1, 0.2, 0.3)?);
                    let a = C2::from(gates::rx(0.5)?);
                    let b = C2::from(gates::ry(0.3)?);
                    assert_eq!(call!($kron(&a, &b, &mut large)), 0);
                    matrix(large.m, gates::kron(&a.into(), &b.into())?);
                    for u in [gates::u3(0.1, 0.2, 0.3)?, gates::rz(0.7)?] {
                        let input = C2::from(u);
                        let mut out = CEuler::from(EulerAngles::default());
                        assert_eq!(call!($zyz(&input, &mut out)), 0);
                        angles(out, euler_zyz::zyz_angles(&u)?);
                        assert_eq!(call!($ua(&input, &mut out)), 0);
                        angles(out, euler_zyz::u3_angles(&u)?);
                        assert_eq!(call!($zxz(&input, &mut out)), 0);
                        angles(out, euler_zxz::zxz_angles(&u)?);
                    }
                    Ok(())
                }
                #[test]
                fn errors() -> Result<(), Error> {
                    let marker = C2::from([[Complex::<$t>::new(7.0, 8.0); 2]; 2]);
                    let mut out = marker;
                    assert_eq!(call!($rx(<$t>::NAN, &mut out)), 257);
                    matrix(out.m, marker.into());
                    assert_eq!(call!($u3(0.1, <$t>::INFINITY, 0.3, &mut out)), 513);
                    matrix(out.m, marker.into());
                    let mut large = C4::from([[Complex::real(7.0); 4]; 4]);
                    let saved = large;
                    let bad = C2::from([[Complex::new(<$t>::NAN, 0.0); 2]; 2]);
                    assert_eq!(call!($kron(&marker, &bad, &mut large)), 513);
                    matrix(large.m, saved.into());
                    let mut bad = gates::rx(0.0)?;
                    for z in bad.iter_mut().flatten() {
                        *z = z.scale(1.01);
                    }
                    let mut expected = EulerAngles::default();
                    expected.theta = 7.0;
                    let mut out = CEuler::from(expected);
                    assert_eq!(call!($zyz(&bad.into(), &mut out)), 257);
                    angles(out, expected);
                    assert_eq!(call!($kron(core::ptr::null(), &marker, &mut large)), 259);
                    matrix(large.m, saved.into());
                    assert_eq!(call!($rx(0.0, core::ptr::null_mut())), 515);
                    let null = core::ptr::null();
                    assert_eq!(call!($kron(null, null, core::ptr::null_mut())), 259);
                    assert_eq!(call!($kron(&marker, core::ptr::null(), &mut large)), 515);
                    Ok(())
                }
                #[test]
                fn caller_details() -> Result<(), Error> {
                    let marker = C2::from([[Complex::<$t>::new(7.0, 8.0); 2]; 2]);
                    let mut large = C4::from([[Complex::<$t>::real(7.0); 4]; 4]);
                    let saved = large;
                    let bad = C2::from([[Complex::new(<$t>::NAN, 0.0); 2]; 2]);
                    let mut u = gates::rx(0.0)?;
                    for z in u.iter_mut().flatten() {
                        *z = z.scale(1.01);
                    }
                    let u = C2::from(u);
                    let angles_marker = EulerAngles {
                        theta: 7.0,
                        ..EulerAngles::default()
                    };
                    let mut a = CEuler::from(angles_marker);
                    for with_detail in [true, false] {
                        let mut out = marker;
                        let mut d = dirty_detail();
                        let ptr = if with_detail {
                            &raw mut d
                        } else {
                            core::ptr::null_mut()
                        };
                        failed!(
                            d,
                            ptr,
                            with_detail,
                            257,
                            "theta",
                            "must be finite",
                            $rx(<$t>::NAN, &mut out)
                        );
                        matrix(out.m, marker.into());
                        failed!(
                            d,
                            ptr,
                            with_detail,
                            513,
                            "b",
                            "each entry must be finite",
                            $kron(&marker, &bad, &mut large)
                        );
                        matrix(large.m, saved.into());
                        failed!(
                            d,
                            ptr,
                            with_detail,
                            257,
                            "u",
                            "must be unitary",
                            $zyz(&u, &mut a)
                        );
                        angles(a, angles_marker);
                        failed!(
                            d,
                            ptr,
                            with_detail,
                            515,
                            "out",
                            "the pointer is null",
                            $rx(0.0, core::ptr::null_mut())
                        );
                        failed!(
                            d,
                            ptr,
                            with_detail,
                            259,
                            "a",
                            "the pointer is null",
                            $kron(core::ptr::null(), &marker, &mut large)
                        );
                        matrix(large.m, saved.into());
                        // SAFETY: output and detail are live disjoint writable objects.
                        assert_eq!(unsafe { $rx(0.5, &mut out, &mut d) }, 0);
                        check_detail(&d, 0, "", "");
                    }
                    Ok(())
                }
                #[test]
                fn layout() {
                    let unit = size_of::<$t>();
                    assert_eq!(size_of::<CComplex<$t>>(), 2 * unit);
                    assert_eq!(offset_of!(CComplex<$t>, im), unit);
                    assert_eq!(size_of::<C2<$t>>(), 8 * unit);
                    assert_eq!(size_of::<C4<$t>>(), 32 * unit);
                    let m2 = C2::from([[Complex::<$t>::zero(); 2]; 2]);
                    let m4 = C4::from([[Complex::<$t>::zero(); 4]; 4]);
                    let base2 = core::ptr::addr_of!(m2) as usize;
                    let base4 = core::ptr::addr_of!(m4) as usize;
                    assert_eq!(core::ptr::addr_of!(m2.m[1][0]) as usize - base2, 4 * unit);
                    assert_eq!(core::ptr::addr_of!(m4.m[1][0]) as usize - base4, 8 * unit);
                    assert_eq!(size_of::<CEuler<$t>>(), 4 * unit);
                    assert_eq!(offset_of!(CEuler<$t>, phase), 3 * unit);
                }
            }
        };
    }
    precision!(double, f64; rm_unitary_rx, rm_unitary_ry, rm_unitary_rz, rm_unitary_u3, rm_unitary_canonical_gate, rm_unitary_kron, rm_unitary_zyz_angles, rm_unitary_u3_angles, rm_unitary_zxz_angles );
    precision!(single, f32; rm_unitary_rx_f32, rm_unitary_ry_f32, rm_unitary_rz_f32, rm_unitary_u3_f32, rm_unitary_canonical_gate_f32, rm_unitary_kron_f32, rm_unitary_zyz_angles_f32, rm_unitary_u3_angles_f32, rm_unitary_zxz_angles_f32 );
    macro_rules! slice_precision {
        ($module:ident, $t:ty; $defect:ident, $trace:ident, $pf:ident, $af:ident, $ai:ident, $fd:ident, $pd:ident, $su:ident, $magic:ident, $from:ident, $eigen:ident) => {
            mod $module {
                use super::*;
                type CCall = unsafe extern "C" fn(
                    usize,
                    *const CComplex<$t>,
                    usize,
                    *const CComplex<$t>,
                    usize,
                    *mut $t,
                    *mut RmUnitaryErrorDetail,
                ) -> i32;
                type CoreCall = fn(usize, &[Complex<$t>], &[Complex<$t>]) -> Result<$t, Error>;
                fn matrix(a: C4<$t>, b: Mat4<$t>) {
                    for (x, y) in a.m.iter().flatten().zip(b.iter().flatten()) {
                        assert_eq!(
                            (x.re.to_bits(), x.im.to_bits()),
                            (y.re.to_bits(), y.im.to_bits())
                        );
                    }
                }
                #[test]
                fn slice_bits() -> Result<(), Error> {
                    let a = gates::rx::<$t>(0.5)?;
                    let b = gates::ry::<$t>(0.3)?;
                    let g = gates::canonical_gate::<$t>(0.1, 0.2, 0.3)?;
                    let k = gates::kron(&a, &b)?;
                    let mut u = [Complex::zero(); 16];
                    let mut v = u;
                    for (d, left, right) in [
                        (2, a.as_flattened(), b.as_flattened()),
                        (4, g.as_flattened(), k.as_flattened()),
                    ] {
                        for (to, from) in u.iter_mut().zip(left) {
                            *to = *from;
                        }
                        for (to, from) in v.iter_mut().zip(right) {
                            *to = *from;
                        }
                        let cu = u.map(CComplex::from);
                        let cv = v.map(CComplex::from);
                        let n = d * d;
                        let us = u.get(..n).expect("u");
                        let vs = v.get(..n).expect("v");
                        let mut out: $t = 7.0;
                        assert_eq!(call!($defect(d, cu.as_ptr(), n, &mut out)), 0);
                        assert_eq!(
                            out.to_bits(),
                            ricemath_unitary::unitarity_defect(d, us)?.to_bits()
                        );
                        let mut z = CComplex::from(Complex::<$t>::zero());
                        assert_eq!(call!($trace(d, cu.as_ptr(), n, cv.as_ptr(), n, &mut z)), 0);
                        let expected = ricemath_unitary::trace_overlap(d, us, vs)?;
                        assert_eq!(
                            (z.re.to_bits(), z.im.to_bits()),
                            (expected.re.to_bits(), expected.im.to_bits())
                        );
                        let calls: [(CCall, CoreCall); 5] = [
                            ($pf, ricemath_unitary::process_fidelity::<$t>),
                            ($af, ricemath_unitary::average_gate_fidelity::<$t>),
                            ($ai, ricemath_unitary::average_gate_infidelity::<$t>),
                            ($fd, ricemath_unitary::frobenius_distance::<$t>),
                            ($pd, ricemath_unitary::phase_invariant_distance::<$t>),
                        ];
                        for (c, core) in calls {
                            assert_eq!(call!(c(d, cu.as_ptr(), n, cv.as_ptr(), n, &mut out)), 0);
                            assert_eq!(out.to_bits(), core(d, us, vs)?.to_bits());
                        }
                    }
                    Ok(())
                }
                #[test]
                fn special_bits_and_layout() -> Result<(), Error> {
                    let g = gates::canonical_gate::<$t>(0.1, 0.2, 0.3)?;
                    let k = gates::kron(&gates::rx::<$t>(0.5)?, &gates::ry::<$t>(0.3)?)?;
                    let mut out = C4::from([[Complex::<$t>::zero(); 4]; 4]);
                    let mut phase: $t = 7.0;
                    for u in [g, k] {
                        let input = C4::from(u);
                        assert_eq!(call!($su(&input, &mut out, &mut phase)), 0);
                        let (x, p) = ricemath_unitary::special_unitary(&u)?;
                        matrix(out, x);
                        assert_eq!(phase.to_bits(), p.to_bits());
                        assert_eq!(call!($magic(&input, &mut out)), 0);
                        matrix(out, ricemath_unitary::magic_basis(&u)?);
                    }
                    let y = ricemath_unitary::magic_basis(&g)?;
                    assert_eq!(call!($from(&C4::from(y), &mut out)), 0);
                    matrix(out, ricemath_unitary::from_magic_basis(&y)?);
                    let mut m = [[Complex::zero(); 4]; 4];
                    for (i, row) in m.iter_mut().enumerate() {
                        for (j, z) in row.iter_mut().enumerate() {
                            for yr in &y {
                                *z = *z + yr[i] * yr[j];
                            }
                        }
                    }
                    let expected = ricemath_unitary::symmetric_unitary_eigen(&m)?;
                    let mut eigen = RmUnitarySymmetricEigen::from(
                        ricemath_unitary::SymmetricEigen::<$t>::default(),
                    );
                    assert_eq!(call!($eigen(&C4::from(m), &mut eigen)), 0);
                    for (x, y) in eigen
                        .phases
                        .iter()
                        .chain(eigen.o.iter().flatten())
                        .zip(expected.phases.iter().chain(expected.o.iter().flatten()))
                    {
                        assert_eq!(x.to_bits(), y.to_bits());
                    }
                    assert_eq!(
                        size_of::<RmUnitarySymmetricEigen<$t>>(),
                        20 * size_of::<$t>()
                    );
                    assert_eq!(
                        offset_of!(RmUnitarySymmetricEigen<$t>, o),
                        4 * size_of::<$t>()
                    );
                    Ok(())
                }
                #[test]
                fn slice_and_special_errors() -> Result<(), Error> {
                    let a = C2::from(gates::rx::<$t>(0.5)?);
                    let u = a.m.as_flattened();
                    let long = [CComplex::from(Complex::<$t>::zero()); 300];
                    let mut v = a.m;
                    v[0][0].re = <$t>::NAN;
                    let mut out: $t = 7.0;
                    for (d, up, n, vp, vn, code) in [
                        (0, u.as_ptr(), 4, u.as_ptr(), 4, 257),
                        (17, u.as_ptr(), 4, u.as_ptr(), 4, 257),
                        (2, u.as_ptr(), 3, u.as_ptr(), 4, 513),
                        (2, long.as_ptr(), 300, u.as_ptr(), 4, 513),
                        (2, u.as_ptr(), 4, v.as_flattened().as_ptr(), 4, 1025),
                        (2, u.as_ptr(), 4, core::ptr::null(), 0, 1027),
                    ] {
                        assert_eq!(call!($pf(d, up, n, vp, vn, &mut out)), code);
                        assert_eq!(out.to_bits(), <$t as Float>::from_f64(7.0).to_bits());
                    }
                    let mut bad = [[Complex::<$t>::zero(); 4]; 4];
                    for (i, row) in bad.iter_mut().enumerate() {
                        row[i] = Complex::real(1.01);
                    }
                    let bad = C4::from(bad);
                    let saved = C4::from([[Complex::<$t>::real(7.0); 4]; 4]);
                    let mut x = saved;
                    assert_eq!(call!($su(&bad, &mut x, &mut out)), 257);
                    matrix(x, saved.into());
                    assert_eq!(out.to_bits(), <$t as Float>::from_f64(7.0).to_bits());
                    for with_detail in [true, false] {
                        let mut d = dirty_detail();
                        let ptr = if with_detail {
                            &raw mut d
                        } else {
                            core::ptr::null_mut()
                        };
                        failed!(
                            d,
                            ptr,
                            with_detail,
                            513,
                            "u",
                            "has the wrong length",
                            $pf(2, long.as_ptr(), 300, u.as_ptr(), 4, &mut out)
                        );
                        failed!(
                            d,
                            ptr,
                            with_detail,
                            771,
                            "out_g",
                            "the pointer is null",
                            $su(&bad, &mut x, core::ptr::null_mut())
                        );
                        matrix(x, saved.into());
                        assert_eq!(out.to_bits(), <$t as Float>::from_f64(7.0).to_bits());
                    }
                    Ok(())
                }
            }
        };
    }
    slice_precision!(slice_double, f64; rm_unitary_unitarity_defect, rm_unitary_trace_overlap, rm_unitary_process_fidelity, rm_unitary_average_gate_fidelity, rm_unitary_average_gate_infidelity, rm_unitary_frobenius_distance, rm_unitary_phase_invariant_distance, rm_unitary_special_unitary, rm_unitary_magic_basis, rm_unitary_from_magic_basis, rm_unitary_symmetric_unitary_eigen);
    slice_precision!(slice_single, f32; rm_unitary_unitarity_defect_f32, rm_unitary_trace_overlap_f32, rm_unitary_process_fidelity_f32, rm_unitary_average_gate_fidelity_f32, rm_unitary_average_gate_infidelity_f32, rm_unitary_frobenius_distance_f32, rm_unitary_phase_invariant_distance_f32, rm_unitary_special_unitary_f32, rm_unitary_magic_basis_f32, rm_unitary_from_magic_basis_f32, rm_unitary_symmetric_unitary_eigen_f32);
    #[test]
    fn statuses_and_text() {
        let unknown = Error::InvalidInput {
            name: "other",
            reason: "r",
        };
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(error_code(&unknown, &["u"]), 1);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (513, c"invalid_input"),
            (99, c"unknown"),
        ] {
            assert_eq!(rm_unitary_error_kind(code), code & 255);
            // SAFETY: the function returns a static terminated string.
            let actual = unsafe { core::ffi::CStr::from_ptr(rm_unitary_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
        // SAFETY: the function returns a static terminated version string.
        let version = unsafe { core::ffi::CStr::from_ptr(rm_unitary_version()) };
        assert_eq!(version.to_bytes(), ricemath_unitary::VERSION.as_bytes());
        assert_eq!(RM_UNITARY_MAX_DIM, 16);
    }
    macro_rules! decomposition_precision {
        ($module:ident, $t:ty; $chamber:ident, $weyl:ident, $inv:ident, $from:ident, $kak:ident, $local:ident) => {
            mod $module {
                use super::*;
                type CCall =
                    unsafe extern "C" fn(*const C4<$t>, *mut $t, *mut RmUnitaryErrorDetail) -> i32;
                type CoreCall = fn(&Mat4<$t>) -> Result<[$t; 3], Error>;
                fn bits(a: impl IntoIterator<Item = $t>, b: impl IntoIterator<Item = $t>) {
                    assert!(
                        a.into_iter()
                            .map(<$t>::to_bits)
                            .eq(b.into_iter().map(<$t>::to_bits))
                    );
                }
                fn matrix(a: C2<$t>, b: Mat2<$t>) {
                    bits(
                        a.m.into_iter().flatten().flat_map(|z| [z.re, z.im]),
                        b.into_iter().flatten().flat_map(|z| [z.re, z.im]),
                    );
                }
                fn reduction(
                    a: RmUnitaryChamberReduction<$t>,
                    b: ricemath_unitary::ChamberReduction<$t>,
                ) {
                    bits(a.theta, b.theta);
                    bits(a.raw, b.raw);
                    bits(a.c, b.c);
                    assert_eq!(usize::try_from(a.count), Ok(b.count));
                    for (x, y) in a.moves.into_iter().zip(b.moves) {
                        let expected = match y {
                            ricemath_unitary::ChamberMove::None => (0, 0, 0),
                            ricemath_unitary::ChamberMove::Shift { axis, k } => {
                                (1, i32::try_from(axis).unwrap(), k)
                            }
                            ricemath_unitary::ChamberMove::Swap { i, j } => {
                                (2, i32::try_from(i).unwrap(), i32::try_from(j).unwrap())
                            }
                            ricemath_unitary::ChamberMove::Flip { i, j } => {
                                (3, i32::try_from(i).unwrap(), i32::try_from(j).unwrap())
                            }
                        };
                        assert_eq!((x.kind, x.a, x.b), expected);
                    }
                }
                fn kak_bits(
                    a: RmUnitaryKakDecomposition<$t>,
                    b: ricemath_unitary::KakDecomposition<$t>,
                ) {
                    bits([a.phase], [b.phase]);
                    bits(a.c, b.c);
                    for (x, y) in [(a.a0, b.a0), (a.a1, b.a1), (a.b0, b.b0), (a.b1, b.b1)] {
                        matrix(x, y);
                    }
                }
                fn local_bits(a: RmUnitaryLocalFactors<$t>, b: ricemath_unitary::LocalFactors<$t>) {
                    bits([a.phase], [b.phase]);
                    matrix(a.a, b.a);
                    matrix(a.b, b.b);
                }
                #[test]
                fn decomposition_bits() -> Result<(), Error> {
                    let g = gates::canonical_gate::<$t>(0.1, 0.2, 0.3)?;
                    let k = gates::kron(&gates::rx::<$t>(0.5)?, &gates::ry::<$t>(0.3)?)?;
                    for u in [g, k] {
                        let input = C4::from(u);
                        let mut out = [7.0; 3];
                        let calls: [(CCall, CoreCall); 2] = [
                            ($weyl, ricemath_unitary::weyl_coordinates::<$t>),
                            ($inv, ricemath_unitary::makhlin_invariants::<$t>),
                        ];
                        for (c, core) in calls {
                            assert_eq!(call!(c(&input, out.as_mut_ptr())), 0);
                            bits(out, core(&u)?);
                        }
                        let mut out = RmUnitaryKakDecomposition::from(
                            ricemath_unitary::KakDecomposition::<$t>::default(),
                        );
                        assert_eq!(call!($kak(&input, &mut out)), 0);
                        kak_bits(out, ricemath_unitary::kak_decompose(&u)?);
                    }
                    let mut out = RmUnitaryLocalFactors::from(
                        ricemath_unitary::LocalFactors::<$t>::default(),
                    );
                    assert_eq!(call!($local(&C4::from(k), &mut out)), 0);
                    local_bits(out, ricemath_unitary::kron_factor(&k)?);
                    let c: [$t; 3] = [0.3, 0.2, 0.1];
                    let mut out = [7.0; 3];
                    assert_eq!(call!($from(c.as_ptr(), out.as_mut_ptr())), 0);
                    bits(out, ricemath_unitary::makhlin_from_weyl(c)?);
                    let y = ricemath_unitary::magic_basis(&g)?;
                    let mut m = [[Complex::zero(); 4]; 4];
                    for (i, row) in m.iter_mut().enumerate() {
                        for (j, z) in row.iter_mut().enumerate() {
                            for yr in &y {
                                *z = *z + yr[i] * yr[j];
                            }
                        }
                    }
                    let phases = ricemath_unitary::symmetric_unitary_eigen(&m)?.phases;
                    let mut out = RmUnitaryChamberReduction::from(
                        ricemath_unitary::ChamberReduction::<$t>::default(),
                    );
                    assert_eq!(call!($chamber(phases.as_ptr(), &mut out)), 0);
                    reduction(out, ricemath_unitary::weyl_chamber(phases)?);
                    Ok(())
                }
                #[test]
                fn decomposition_errors() -> Result<(), Error> {
                    let phases: [$t; 4] = [0.5, 0.0, 0.0, 0.0];
                    let marker = ricemath_unitary::ChamberReduction {
                        theta: [7.0; 4],
                        ..Default::default()
                    };
                    let mut out = RmUnitaryChamberReduction::from(marker);
                    let g = C4::from(gates::canonical_gate::<$t>(0.1, 0.2, 0.3)?);
                    let local_marker = ricemath_unitary::LocalFactors {
                        phase: 7.0,
                        ..Default::default()
                    };
                    let mut local = RmUnitaryLocalFactors::from(local_marker);
                    for with in [true, false] {
                        let mut d = dirty_detail();
                        let ptr = if with {
                            &raw mut d
                        } else {
                            core::ptr::null_mut()
                        };
                        failed!(
                            d,
                            ptr,
                            with,
                            257,
                            "phases",
                            "must be the phases of a matrix of determinant 1",
                            $chamber(phases.as_ptr(), &mut out)
                        );
                        reduction(out, marker);
                        failed!(
                            d,
                            ptr,
                            with,
                            2,
                            "",
                            "not a product of one-qubit operators",
                            $local(&g, &mut local)
                        );
                        local_bits(local, local_marker);
                        // SAFETY: all pointers refer to disjoint live objects of the required sizes.
                        assert_eq!(unsafe { $chamber([0.0; 4].as_ptr(), &mut out, ptr) }, 0);
                        if with {
                            check_detail(&d, 0, "", "");
                        }
                        out = marker.into();
                    }
                    assert_eq!(call!($chamber(core::ptr::null(), &mut out)), 259);
                    reduction(out, marker);
                    let mut array: [$t; 3] = [7.0; 3];
                    assert_eq!(
                        call!($from([<$t>::NAN, 0.0, 0.0].as_ptr(), array.as_mut_ptr())),
                        257
                    );
                    bits(array, [7.0; 3]);
                    let mut bad = gates::canonical_gate::<$t>(0.0, 0.0, 0.0)?;
                    for z in bad.iter_mut().flatten() {
                        *z = z.scale(1.01);
                    }
                    let marker = ricemath_unitary::KakDecomposition {
                        phase: 7.0,
                        ..Default::default()
                    };
                    let mut out = RmUnitaryKakDecomposition::from(marker);
                    assert_eq!(call!($kak(&C4::from(bad), &mut out)), 257);
                    kak_bits(out, marker);
                    assert_eq!(call!($kak(&g, core::ptr::null_mut())), 515);
                    Ok(())
                }
                #[test]
                fn decomposition_layouts() {
                    let n = size_of::<$t>();
                    assert_eq!(size_of::<RmUnitaryChamberMove>(), 12);
                    assert_eq!(offset_of!(RmUnitaryChamberMove, b), 8);
                    assert_eq!(
                        [
                            RM_UNITARY_MOVE_NONE,
                            RM_UNITARY_MOVE_SHIFT,
                            RM_UNITARY_MOVE_SWAP,
                            RM_UNITARY_MOVE_FLIP
                        ],
                        [0, 1, 2, 3]
                    );
                    assert_eq!(RM_UNITARY_MAX_MOVES, 10);
                    assert_eq!(
                        size_of::<RmUnitaryChamberReduction<$t>>(),
                        if n == 8 { 208 } else { 164 }
                    );
                    assert_eq!(
                        [
                            offset_of!(RmUnitaryChamberReduction<$t>, theta),
                            offset_of!(RmUnitaryChamberReduction<$t>, raw),
                            offset_of!(RmUnitaryChamberReduction<$t>, c),
                            offset_of!(RmUnitaryChamberReduction<$t>, moves),
                            offset_of!(RmUnitaryChamberReduction<$t>, count)
                        ],
                        [0, 4 * n, 7 * n, 10 * n, 10 * n + 120]
                    );
                    assert_eq!(size_of::<RmUnitaryLocalFactors<$t>>(), 17 * n);
                    assert_eq!(
                        [
                            offset_of!(RmUnitaryLocalFactors<$t>, phase),
                            offset_of!(RmUnitaryLocalFactors<$t>, a),
                            offset_of!(RmUnitaryLocalFactors<$t>, b)
                        ],
                        [0, n, 9 * n]
                    );
                    assert_eq!(size_of::<RmUnitaryKakDecomposition<$t>>(), 36 * n);
                    assert_eq!(
                        [
                            offset_of!(RmUnitaryKakDecomposition<$t>, phase),
                            offset_of!(RmUnitaryKakDecomposition<$t>, a0),
                            offset_of!(RmUnitaryKakDecomposition<$t>, a1),
                            offset_of!(RmUnitaryKakDecomposition<$t>, c),
                            offset_of!(RmUnitaryKakDecomposition<$t>, b0),
                            offset_of!(RmUnitaryKakDecomposition<$t>, b1)
                        ],
                        [0, n, 9 * n, 17 * n, 20 * n, 28 * n]
                    );
                }
            }
        };
    }
    decomposition_precision!(decomp64, f64; rm_unitary_weyl_chamber, rm_unitary_weyl_coordinates, rm_unitary_makhlin_invariants, rm_unitary_makhlin_from_weyl, rm_unitary_kak_decompose, rm_unitary_kron_factor);
    decomposition_precision!(decomp32, f32; rm_unitary_weyl_chamber_f32, rm_unitary_weyl_coordinates_f32, rm_unitary_makhlin_invariants_f32, rm_unitary_makhlin_from_weyl_f32, rm_unitary_kak_decompose_f32, rm_unitary_kron_factor_f32);
}

export!("`xyx_angles`; angles in radians, other values dimensionless.", rm_unitary_xyx_angles, rm_unitary_xyx_angles_f32, euler_zxz::xyx_angles, (u: Mat2) -> EulerAngles);
export!("`xzx_angles`; angles in radians, other values dimensionless.", rm_unitary_xzx_angles, rm_unitary_xzx_angles_f32, euler_zxz::xzx_angles, (u: Mat2) -> EulerAngles);
export!("`yzy_angles`; angles in radians, other values dimensionless.", rm_unitary_yzy_angles, rm_unitary_yzy_angles_f32, euler_zxz::yzy_angles, (u: Mat2) -> EulerAngles);
export!("`zsx_angles`; angles in radians, other values dimensionless.", rm_unitary_zsx_angles, rm_unitary_zsx_angles_f32, euler_zyz::zsx_angles, (u: Mat2) -> Out4);
export!("`psx_angles`; angles in radians, other values dimensionless.", rm_unitary_psx_angles, rm_unitary_psx_angles_f32, euler_zyz::psx_angles, (u: Mat2) -> Out4);
export!("`rxx`; angles in radians, other values dimensionless.", rm_unitary_rxx, rm_unitary_rxx_f32, gates::rxx, (theta: T) -> Mat4);
export!("`ryy`; angles in radians, other values dimensionless.", rm_unitary_ryy, rm_unitary_ryy_f32, gates::ryy, (theta: T) -> Mat4);
export!("`rzz`; angles in radians, other values dimensionless.", rm_unitary_rzz, rm_unitary_rzz_f32, gates::rzz, (theta: T) -> Mat4);
export!("`cphase`; angles in radians, other values dimensionless.", rm_unitary_cphase, rm_unitary_cphase_f32, gates::cphase, (phi: T) -> Mat4);
export!("`fsim`; angles in radians, other values dimensionless.", rm_unitary_fsim, rm_unitary_fsim_f32, gates::fsim, (theta: T, phi: T) -> Mat4);
export!("`controlled`; angles in radians, other values dimensionless.", rm_unitary_controlled, rm_unitary_controlled_f32, gates::controlled, (u: Mat2) -> Mat4);
export!("`entangling_power_from_weyl`; angles in radians, other values dimensionless.", rm_unitary_entangling_power_from_weyl, rm_unitary_entangling_power_from_weyl_f32, invariants::entangling_power_from_weyl, (c: In3) -> T);
export!("`entangling_power`; angles in radians, other values dimensionless.", rm_unitary_entangling_power, rm_unitary_entangling_power_f32, invariants::entangling_power, (u: Mat4) -> T);
export!("`locally_equivalent`; angles in radians, other values dimensionless.", rm_unitary_locally_equivalent, rm_unitary_locally_equivalent_f32, invariants::locally_equivalent, (u: Mat4, v: Mat4, tol: T) -> Bool);
export!("`operator_schmidt_from_weyl`; angles in radians, other values dimensionless.", rm_unitary_operator_schmidt_from_weyl, rm_unitary_operator_schmidt_from_weyl_f32, local::operator_schmidt_from_weyl, (c: In3) -> Out4);
export!("`operator_entanglement_from_weyl`; angles in radians, other values dimensionless.", rm_unitary_operator_entanglement_from_weyl, rm_unitary_operator_entanglement_from_weyl_f32, local::operator_entanglement_from_weyl, (c: In3) -> T);
export!("`operator_entanglement`; angles in radians, other values dimensionless.", rm_unitary_operator_entanglement, rm_unitary_operator_entanglement_f32, local::operator_entanglement, (u: Mat4) -> T);

export!("`diamond_distance_one_qubit`; angles in radians, other values dimensionless.", rm_unitary_diamond_distance_one_qubit, rm_unitary_diamond_distance_one_qubit_f32, distance::diamond_distance_one_qubit, (u: Mat2, v: Mat2) -> T);
export!("`canonical_overlap`; angles in radians, other values dimensionless.", rm_unitary_canonical_overlap, rm_unitary_canonical_overlap_f32, fidelity::canonical_overlap, (c: In3, e: In3) -> Complex);
export!("`canonical_process_fidelity`; angles in radians, other values dimensionless.", rm_unitary_canonical_process_fidelity, rm_unitary_canonical_process_fidelity_f32, fidelity::canonical_process_fidelity, (c: In3, e: In3) -> T);
export!("`canonical_average_gate_infidelity`; angles in radians, other values dimensionless.", rm_unitary_canonical_average_gate_infidelity, rm_unitary_canonical_average_gate_infidelity_f32, fidelity::canonical_average_gate_infidelity, (c: In3, e: In3) -> T);
export!("`three_cnot_angles`; angles in radians, other values dimensionless.", rm_unitary_three_cnot_angles, rm_unitary_three_cnot_angles_f32, kak::three_cnot_angles, (c: In3) -> Out3);
export!("`three_cnot_circuit`; angles in radians, other values dimensionless.", rm_unitary_three_cnot_circuit, rm_unitary_three_cnot_circuit_f32, kak::three_cnot_circuit, (angles: In3) -> Mat4);
export!("`synthesize`; angles in radians, other values dimensionless.", rm_unitary_synthesize, rm_unitary_synthesize_f32, kak::synthesize, (u: Mat4) -> Mat4);
export!("`mirror_weyl_coordinates`; angles in radians, other values dimensionless.", rm_unitary_mirror_weyl_coordinates, rm_unitary_mirror_weyl_coordinates_f32, weyl::mirror_weyl_coordinates, (u: Mat4) -> Out3);
export!("`mirror_from_weyl`; angles in radians, other values dimensionless.", rm_unitary_mirror_from_weyl, rm_unitary_mirror_from_weyl_f32, weyl::mirror_from_weyl, (c: In3) -> Out3);
export!("`cnot_count_from_weyl`; angles in radians, other values dimensionless.", rm_unitary_cnot_count_from_weyl, rm_unitary_cnot_count_from_weyl_f32, weyl::cnot_count_from_weyl, (c: In3, tol: T) -> Count);
export!("`cnot_count`; angles in radians, other values dimensionless.", rm_unitary_cnot_count, rm_unitary_cnot_count_f32, weyl::cnot_count, (u: Mat4, tol: T) -> Count);
export!("`is_perfect_entangler`; angles in radians, other values dimensionless.", rm_unitary_is_perfect_entangler, rm_unitary_is_perfect_entangler_f32, weyl::is_perfect_entangler, (c: In3) -> Bool);
/// Diamond distance from 1 to 16 finite eigenvalue phases in radians.
///
/// # Safety
/// Non-null phases must point to `phases_len` aligned values when the length is 1 to 16.
/// Non-null out and detail must be aligned writable disjoint storage; detail may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitary_diamond_distance_from_phases(
    phases: *const f64,
    phases_len: usize,
    out: *mut f64,
    detail: *mut RmUnitaryErrorDetail,
) -> i32 {
    let result = if phases.is_null() || out.is_null() {
        let (field, code) = if phases.is_null() {
            ("phases", 259)
        } else {
            ("out", 771)
        };
        Err(Fault {
            code,
            field,
            reason: "the pointer is null",
        })
    } else {
        invoke(&["phases", "phases_len", "out"], || {
            let values = if (1..=16).contains(&phases_len) {
                // SAFETY: non-null checked above; caller provides the bounded readable array.
                unsafe { core::slice::from_raw_parts(phases, phases_len) }
            } else {
                &[]
            };
            let value = ricemath_unitary::distance::diamond_distance_from_phases(values)?;
            // SAFETY: non-null checked above; caller provides disjoint writable output.
            unsafe { out.write(value) };
            Ok(())
        })
    };
    finish(result, detail)
}

/// Diamond distance from 1 to 16 finite eigenvalue phases in radians.
///
/// # Safety
/// Non-null phases must point to `phases_len` aligned values when the length is 1 to 16.
/// Non-null out and detail must be aligned writable disjoint storage; detail may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitary_diamond_distance_from_phases_f32(
    phases: *const f32,
    phases_len: usize,
    out: *mut f32,
    detail: *mut RmUnitaryErrorDetail,
) -> i32 {
    let result = if phases.is_null() || out.is_null() {
        let (field, code) = if phases.is_null() {
            ("phases", 259)
        } else {
            ("out", 771)
        };
        Err(Fault {
            code,
            field,
            reason: "the pointer is null",
        })
    } else {
        invoke(&["phases", "phases_len", "out"], || {
            let values = if (1..=16).contains(&phases_len) {
                // SAFETY: non-null checked above; caller provides the bounded readable array.
                unsafe { core::slice::from_raw_parts(phases, phases_len) }
            } else {
                &[]
            };
            let value = ricemath_unitary::distance::diamond_distance_from_phases(values)?;
            // SAFETY: non-null checked above; caller provides disjoint writable output.
            unsafe { out.write(value) };
            Ok(())
        })
    };
    finish(result, detail)
}
