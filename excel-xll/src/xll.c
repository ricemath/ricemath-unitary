/* Native Excel entry points over the checked C library. */
#include <stdint.h>
#include <corecrt.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_unitary.h"
#include <string.h>
#include <math.h>
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 cells[41];
static XLOPER12 *scalar(double value) { result.xltype = xltypeNum; result.val.num = value; return &result; }
static int dimension(double value, size_t *out) { if (!isfinite(value) || value < 0 || value > RM_UNITARY_MAX_DIM || trunc(value) != value) { return 0; } *out = (size_t)value; return 1; }
static size_t range_length(const XLOPER12 *value) { if (value == NULL || value->xltype != xltypeMulti || value->val.array.rows <= 0 || value->val.array.columns <= 0 || value->val.array.rows > 512 || value->val.array.columns > 512) { return 513; } return (size_t)value->val.array.rows * (size_t)value->val.array.columns; }
static int excel(int function, XLOPER12 *output, int count, XLOPER12 **args) {
    return callback == NULL ? 1 : callback(function, count, args, output);
}
static XLOPER12 *error_result(int32_t status) { int32_t kind = rm_unitary_error_kind(status); result.xltype = xltypeErr; result.val.err = kind == RM_UNITARY_INVALID_INPUT || kind == RM_UNITARY_NO_VALUE ? xlerrNum : xlerrValue; return &result; }
static XLOPER12 *numbers(const double *values, size_t count) { if (count > sizeof cells / sizeof *cells) { return error_result(RM_UNITARY_UNKNOWN_ERROR); } for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; } result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result; }
static int32_t slice(XLOPER12 *input, double *values, size_t length, int matrix) {
    XLOPER12 converted = {0}; XLOPER12 type = {0};
    XLOPER12 *args[] = {input, &type}; int32_t status = RM_UNITARY_INVALID_INPUT;
    type.xltype = xltypeInt; type.val.w = xltypeMulti;
    if (input == NULL || excel(xlCoerce, &converted, 2, args) != xlretSuccess) { return RM_UNITARY_UNKNOWN_ERROR; }
    if ((converted.xltype & 0x0FFFU) == xltypeMulti && converted.val.array.lparray != NULL &&
        converted.val.array.rows > 0 && converted.val.array.columns > 0 &&
        (size_t)converted.val.array.rows <= length && (size_t)converted.val.array.columns <= length &&
        (size_t)converted.val.array.rows * (size_t)converted.val.array.columns == length &&
        (matrix == 0 || (converted.val.array.rows == 2 * matrix && converted.val.array.columns == 4 * matrix))) {
        status = RM_UNITARY_OK;
        for (size_t i = 0; i < length; ++i) {
            const XLOPER12 *cell = &converted.val.array.lparray[i];
            if (cell->xltype == xltypeNum) { values[i] = cell->val.num; }
            else if (cell->xltype == xltypeInt) { values[i] = (double)cell->val.w; }
            else { status = RM_UNITARY_INVALID_INPUT; break; }
        }
    }
    XLOPER12 *release[] = {&converted}; (void)excel(xlFree, NULL, 1, release); return status;
}
static size_t flatten_chamber(const rm_unitary_chamber_reduction *out, double *values) {
    if (out->count > RM_UNITARY_MAX_MOVES) { return 0; }
    memcpy(values, out->theta, sizeof out->theta); memcpy(values + 4, out->raw, sizeof out->raw); memcpy(values + 7, out->c, sizeof out->c);
    for (size_t i = 0; i < out->count; ++i) { values[10 + 3*i] = (double)out->moves[i].kind; values[11 + 3*i] = (double)out->moves[i].a; values[12 + 3*i] = (double)out->moves[i].b; }
    values[10 + 3*out->count] = (double)out->count; return 11 + 3*out->count;
}
typedef int32_t (*Fn_euler)(const rm_unitary_mat2 *, rm_unitary_euler_angles *, rm_unitary_error_detail *);
static XLOPER12 *euler(XLOPER12 *x, Fn_euler function) { rm_unitary_mat2 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 8, 1); if (read_a != 0) { return error_result(read_a); } if (8 > 8) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_euler_angles out = {0}; int32_t status = function(&a, &out, NULL); if (status != 0) { return error_result(status); } double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_chamber)(const double *, rm_unitary_chamber_reduction *, rm_unitary_error_detail *);
static XLOPER12 *chamber(XLOPER12 *x, Fn_chamber function) { double a[4] = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 4, 0); if (read_a != 0) { return error_result(read_a); } if (4 > 4) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_chamber_reduction out = {0}; int32_t status = function(a, &out, NULL); if (status != 0) { return error_result(status); } double output[41] = {0}; size_t width = flatten_chamber(&out, output); return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_s2)(double, rm_unitary_mat2 *, rm_unitary_error_detail *);
static XLOPER12 *s2(double x, Fn_s2 function) { rm_unitary_mat2 out = {0}; int32_t status = function(x, &out, NULL); if (status != 0) { return error_result(status); } double output[8]; memcpy(output, &out, sizeof output); size_t width = 8; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_sss2)(double, double, double, rm_unitary_mat2 *, rm_unitary_error_detail *);
static XLOPER12 *sss2(double x, double y, double z, Fn_sss2 function) { rm_unitary_mat2 out = {0}; int32_t status = function(x, y, z, &out, NULL); if (status != 0) { return error_result(status); } double output[8]; memcpy(output, &out, sizeof output); size_t width = 8; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_sss4)(double, double, double, rm_unitary_mat4 *, rm_unitary_error_detail *);
static XLOPER12 *sss4(double x, double y, double z, Fn_sss4 function) { rm_unitary_mat4 out = {0}; int32_t status = function(x, y, z, &out, NULL); if (status != 0) { return error_result(status); } double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_s4)(double, rm_unitary_mat4 *, rm_unitary_error_detail *);
static XLOPER12 *s4(double x, Fn_s4 function) { rm_unitary_mat4 out = {0}; int32_t status = function(x, &out, NULL); if (status != 0) { return error_result(status); } double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_ss4)(double, double, rm_unitary_mat4 *, rm_unitary_error_detail *);
static XLOPER12 *ss4(double x, double y, Fn_ss4 function) { rm_unitary_mat4 out = {0}; int32_t status = function(x, y, &out, NULL); if (status != 0) { return error_result(status); } double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_mm4)(const rm_unitary_mat2 *, const rm_unitary_mat2 *, rm_unitary_mat4 *, rm_unitary_error_detail *);
static XLOPER12 *mm4(XLOPER12 *x, XLOPER12 *y, Fn_mm4 function) { rm_unitary_mat2 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 8, 1); if (read_a != 0) { return error_result(read_a); } if (8 > 8) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_mat2 b = {0}; int32_t read_b = slice(y, (double *)(void *)&b, 8, 1); if (read_b != 0) { return error_result(read_b); } if (8 > 8) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_mat4 out = {0}; int32_t status = function(&a, &b, &out, NULL); if (status != 0) { return error_result(status); } double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_m24)(const rm_unitary_mat2 *, rm_unitary_mat4 *, rm_unitary_error_detail *);
static XLOPER12 *m24(XLOPER12 *x, Fn_m24 function) { rm_unitary_mat2 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 8, 1); if (read_a != 0) { return error_result(read_a); } if (8 > 8) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_mat4 out = {0}; int32_t status = function(&a, &out, NULL); if (status != 0) { return error_result(status); } double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_m43)(const rm_unitary_mat4 *, const double *, rm_unitary_error_detail *);
static XLOPER12 *m43(XLOPER12 *x, Fn_m43 function) { rm_unitary_mat4 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 32, 2); if (read_a != 0) { return error_result(read_a); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); } double out[3] = {0}; int32_t status = function(&a, out, NULL); if (status != 0) { return error_result(status); } double output[3]; memcpy(output, &out, sizeof output); size_t width = 3; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_v33)(const double *, const double *, rm_unitary_error_detail *);
static XLOPER12 *v33(XLOPER12 *x, Fn_v33 function) { double a[3] = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 3, 0); if (read_a != 0) { return error_result(read_a); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); } double out[3] = {0}; int32_t status = function(a, out, NULL); if (status != 0) { return error_result(status); } double output[3]; memcpy(output, &out, sizeof output); size_t width = 3; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_v3s)(const double *, double *, rm_unitary_error_detail *);
static XLOPER12 *v3s(XLOPER12 *x, Fn_v3s function) { double a[3] = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 3, 0); if (read_a != 0) { return error_result(read_a); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); } double out = {0}; int32_t status = function(a, &out, NULL); if (status != 0) { return error_result(status); } double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_m4s)(const rm_unitary_mat4 *, double *, rm_unitary_error_detail *);
static XLOPER12 *m4s(XLOPER12 *x, Fn_m4s function) { rm_unitary_mat4 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 32, 2); if (read_a != 0) { return error_result(read_a); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); } double out = {0}; int32_t status = function(&a, &out, NULL); if (status != 0) { return error_result(status); } double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_mms)(const rm_unitary_mat4 *, const rm_unitary_mat4 *, double, int32_t *, rm_unitary_error_detail *);
static XLOPER12 *mms(XLOPER12 *x, XLOPER12 *y, double z, Fn_mms function) { rm_unitary_mat4 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 32, 2); if (read_a != 0) { return error_result(read_a); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_mat4 b = {0}; int32_t read_b = slice(y, (double *)(void *)&b, 32, 2); if (read_b != 0) { return error_result(read_b); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); }  int32_t out = {0}; int32_t status = function(&a, &b, z, &out, NULL); if (status != 0) { return error_result(status); } double output[] = {(double)out}; size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_local)(const rm_unitary_mat4 *, rm_unitary_local_factors *, rm_unitary_error_detail *);
static XLOPER12 *local(XLOPER12 *x, Fn_local function) { rm_unitary_mat4 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 32, 2); if (read_a != 0) { return error_result(read_a); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_local_factors out = {0}; int32_t status = function(&a, &out, NULL); if (status != 0) { return error_result(status); } double output[17]; memcpy(output, &out, sizeof output); size_t width = 17; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_v34)(const double *, const double *, rm_unitary_error_detail *);
static XLOPER12 *v34(XLOPER12 *x, Fn_v34 function) { double a[3] = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 3, 0); if (read_a != 0) { return error_result(read_a); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); } double out[4] = {0}; int32_t status = function(a, out, NULL); if (status != 0) { return error_result(status); } double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_dus)(size_t, const rm_unitary_complex *, size_t, double *, rm_unitary_error_detail *);
static XLOPER12 *dus(double x, XLOPER12 *y, Fn_dus function) { size_t d = 0; if (!dimension(x, &d)) { return error_result(RM_UNITARY_INVALID_INPUT); } size_t na = range_length(y); rm_unitary_complex a[512] = {0}; int32_t read_a = slice(y, (double *)(void *)&a, na, 0); if (read_a != 0) { return error_result(read_a); } if (na > 512) { return error_result(RM_UNITARY_INVALID_INPUT); } double out = {0}; int32_t status = function(d, a, na / 2, &out, NULL); if (status != 0) { return error_result(status); } double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_duvs)(size_t, const rm_unitary_complex *, size_t, const rm_unitary_complex *, size_t, double *, rm_unitary_error_detail *);
static XLOPER12 *duvs(double x, XLOPER12 *y, XLOPER12 *z, Fn_duvs function) { size_t d = 0; if (!dimension(x, &d)) { return error_result(RM_UNITARY_INVALID_INPUT); } size_t na = range_length(y); rm_unitary_complex a[512] = {0}; int32_t read_a = slice(y, (double *)(void *)&a, na, 0); if (read_a != 0) { return error_result(read_a); } if (na > 512) { return error_result(RM_UNITARY_INVALID_INPUT); } size_t nb = range_length(z); rm_unitary_complex b[512] = {0}; int32_t read_b = slice(z, (double *)(void *)&b, nb, 0); if (read_b != 0) { return error_result(read_b); } if (nb > 512) { return error_result(RM_UNITARY_INVALID_INPUT); } double out = {0}; int32_t status = function(d, a, na / 2, b, nb / 2, &out, NULL); if (status != 0) { return error_result(status); } double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_duvc)(size_t, const rm_unitary_complex *, size_t, const rm_unitary_complex *, size_t, rm_unitary_complex *, rm_unitary_error_detail *);
static XLOPER12 *duvc(double x, XLOPER12 *y, XLOPER12 *z, Fn_duvc function) { size_t d = 0; if (!dimension(x, &d)) { return error_result(RM_UNITARY_INVALID_INPUT); } size_t na = range_length(y); rm_unitary_complex a[512] = {0}; int32_t read_a = slice(y, (double *)(void *)&a, na, 0); if (read_a != 0) { return error_result(read_a); } if (na > 512) { return error_result(RM_UNITARY_INVALID_INPUT); } size_t nb = range_length(z); rm_unitary_complex b[512] = {0}; int32_t read_b = slice(z, (double *)(void *)&b, nb, 0); if (read_b != 0) { return error_result(read_b); } if (nb > 512) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_complex out = {0}; int32_t status = function(d, a, na / 2, b, nb / 2, &out, NULL); if (status != 0) { return error_result(status); } double output[2]; memcpy(output, &out, sizeof output); size_t width = 2; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_m22s)(const rm_unitary_mat2 *, const rm_unitary_mat2 *, double *, rm_unitary_error_detail *);
static XLOPER12 *m22s(XLOPER12 *x, XLOPER12 *y, Fn_m22s function) { rm_unitary_mat2 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 8, 1); if (read_a != 0) { return error_result(read_a); } if (8 > 8) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_mat2 b = {0}; int32_t read_b = slice(y, (double *)(void *)&b, 8, 1); if (read_b != 0) { return error_result(read_b); } if (8 > 8) { return error_result(RM_UNITARY_INVALID_INPUT); } double out = {0}; int32_t status = function(&a, &b, &out, NULL); if (status != 0) { return error_result(status); } double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_phases)(const double *, size_t, double *, rm_unitary_error_detail *);
static XLOPER12 *phases(XLOPER12 *x, Fn_phases function) { double a[16] = {0}; size_t length = range_length(x); int32_t read_a = slice(x, (double *)(void *)&a, length, 0); if (read_a != 0) { return error_result(read_a); } if (length > 16) { return error_result(RM_UNITARY_INVALID_INPUT); } double out = {0}; int32_t status = function(a, length, &out, NULL); if (status != 0) { return error_result(status); } double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_vvs)(const double *, const double *, double *, rm_unitary_error_detail *);
static XLOPER12 *vvs(XLOPER12 *x, XLOPER12 *y, Fn_vvs function) { double a[3] = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 3, 0); if (read_a != 0) { return error_result(read_a); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); } double b[3] = {0}; int32_t read_b = slice(y, (double *)(void *)&b, 3, 0); if (read_b != 0) { return error_result(read_b); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); } double out = {0}; int32_t status = function(a, b, &out, NULL); if (status != 0) { return error_result(status); } double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_vvc)(const double *, const double *, rm_unitary_complex *, rm_unitary_error_detail *);
static XLOPER12 *vvc(XLOPER12 *x, XLOPER12 *y, Fn_vvc function) { double a[3] = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 3, 0); if (read_a != 0) { return error_result(read_a); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); } double b[3] = {0}; int32_t read_b = slice(y, (double *)(void *)&b, 3, 0); if (read_b != 0) { return error_result(read_b); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_complex out = {0}; int32_t status = function(a, b, &out, NULL); if (status != 0) { return error_result(status); } double output[2]; memcpy(output, &out, sizeof output); size_t width = 2; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_special)(const rm_unitary_mat4 *, rm_unitary_mat4 *, double *, rm_unitary_error_detail *);
static XLOPER12 *special(XLOPER12 *x, Fn_special function) { rm_unitary_mat4 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 32, 2); if (read_a != 0) { return error_result(read_a); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); } double phase = 0; rm_unitary_mat4 out = {0}; int32_t status = function(&a, &out, &phase, NULL); if (status != 0) { return error_result(status); } double output[33]; memcpy(output, &out, sizeof out); output[32] = phase; size_t width = 33; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_m44)(const rm_unitary_mat4 *, rm_unitary_mat4 *, rm_unitary_error_detail *);
static XLOPER12 *m44(XLOPER12 *x, Fn_m44 function) { rm_unitary_mat4 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 32, 2); if (read_a != 0) { return error_result(read_a); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_mat4 out = {0}; int32_t status = function(&a, &out, NULL); if (status != 0) { return error_result(status); } double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_eigen)(const rm_unitary_mat4 *, rm_unitary_symmetric_eigen *, rm_unitary_error_detail *);
static XLOPER12 *eigen(XLOPER12 *x, Fn_eigen function) { rm_unitary_mat4 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 32, 2); if (read_a != 0) { return error_result(read_a); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_symmetric_eigen out = {0}; int32_t status = function(&a, &out, NULL); if (status != 0) { return error_result(status); } double output[20]; memcpy(output, &out, sizeof output); size_t width = 20; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_kak)(const rm_unitary_mat4 *, rm_unitary_kak_decomposition *, rm_unitary_error_detail *);
static XLOPER12 *kak(XLOPER12 *x, Fn_kak function) { rm_unitary_mat4 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 32, 2); if (read_a != 0) { return error_result(read_a); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_kak_decomposition out = {0}; int32_t status = function(&a, &out, NULL); if (status != 0) { return error_result(status); } double output[36]; memcpy(output, &out, sizeof output); size_t width = 36; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_v34m)(const double *, rm_unitary_mat4 *, rm_unitary_error_detail *);
static XLOPER12 *v34m(XLOPER12 *x, Fn_v34m function) { double a[3] = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 3, 0); if (read_a != 0) { return error_result(read_a); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); } rm_unitary_mat4 out = {0}; int32_t status = function(a, &out, NULL); if (status != 0) { return error_result(status); } double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_v3su)(const double *, double, uint32_t *, rm_unitary_error_detail *);
static XLOPER12 *v3su(XLOPER12 *x, double y, Fn_v3su function) { double a[3] = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 3, 0); if (read_a != 0) { return error_result(read_a); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); }  uint32_t out = {0}; int32_t status = function(a, y, &out, NULL); if (status != 0) { return error_result(status); } double output[] = {(double)out}; size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_m4su)(const rm_unitary_mat4 *, double, uint32_t *, rm_unitary_error_detail *);
static XLOPER12 *m4su(XLOPER12 *x, double y, Fn_m4su function) { rm_unitary_mat4 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 32, 2); if (read_a != 0) { return error_result(read_a); } if (32 > 32) { return error_result(RM_UNITARY_INVALID_INPUT); }  uint32_t out = {0}; int32_t status = function(&a, y, &out, NULL); if (status != 0) { return error_result(status); } double output[] = {(double)out}; size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_v3b)(const double *, int32_t *, rm_unitary_error_detail *);
static XLOPER12 *v3b(XLOPER12 *x, Fn_v3b function) { double a[3] = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 3, 0); if (read_a != 0) { return error_result(read_a); } if (3 > 3) { return error_result(RM_UNITARY_INVALID_INPUT); } int32_t out = {0}; int32_t status = function(a, &out, NULL); if (status != 0) { return error_result(status); } double output[] = {(double)out}; size_t width = 1; return width == 1 ? scalar(output[0]) : numbers(output, width); }
typedef int32_t (*Fn_m2v4)(const rm_unitary_mat2 *, const double *, rm_unitary_error_detail *);
static XLOPER12 *m2v4(XLOPER12 *x, Fn_m2v4 function) { rm_unitary_mat2 a = {0}; int32_t read_a = slice(x, (double *)(void *)&a, 8, 1); if (read_a != 0) { return error_result(read_a); } if (8 > 8) { return error_result(RM_UNITARY_INVALID_INPUT); } double out[4] = {0}; int32_t status = function(&a, out, NULL); if (status != 0) { return error_result(status); } double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; return width == 1 ? scalar(output[0]) : numbers(output, width); }
#define DEFINE_euler(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return euler(x, rm_unitary_##fn); }
#define TYPE_euler "QQ$"
#define LABEL_euler "x"
#define DEFINE_chamber(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return chamber(x, rm_unitary_##fn); }
#define TYPE_chamber "QQ$"
#define LABEL_chamber "x"
#define DEFINE_s2(fn) __declspec(dllexport) XLOPER12 *xll_##fn(double x); XLOPER12 *xll_##fn(double x) { return s2(x, rm_unitary_##fn); }
#define TYPE_s2 "QB$"
#define LABEL_s2 "x"
#define DEFINE_sss2(fn) __declspec(dllexport) XLOPER12 *xll_##fn(double x, double y, double z); XLOPER12 *xll_##fn(double x, double y, double z) { return sss2(x, y, z, rm_unitary_##fn); }
#define TYPE_sss2 "QBBB$"
#define LABEL_sss2 "x,y,z"
#define DEFINE_sss4(fn) __declspec(dllexport) XLOPER12 *xll_##fn(double x, double y, double z); XLOPER12 *xll_##fn(double x, double y, double z) { return sss4(x, y, z, rm_unitary_##fn); }
#define TYPE_sss4 "QBBB$"
#define LABEL_sss4 "x,y,z"
#define DEFINE_s4(fn) __declspec(dllexport) XLOPER12 *xll_##fn(double x); XLOPER12 *xll_##fn(double x) { return s4(x, rm_unitary_##fn); }
#define TYPE_s4 "QB$"
#define LABEL_s4 "x"
#define DEFINE_ss4(fn) __declspec(dllexport) XLOPER12 *xll_##fn(double x, double y); XLOPER12 *xll_##fn(double x, double y) { return ss4(x, y, rm_unitary_##fn); }
#define TYPE_ss4 "QBB$"
#define LABEL_ss4 "x,y"
#define DEFINE_mm4(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y); XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y) { return mm4(x, y, rm_unitary_##fn); }
#define TYPE_mm4 "QQQ$"
#define LABEL_mm4 "x,y"
#define DEFINE_m24(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return m24(x, rm_unitary_##fn); }
#define TYPE_m24 "QQ$"
#define LABEL_m24 "x"
#define DEFINE_m43(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return m43(x, rm_unitary_##fn); }
#define TYPE_m43 "QQ$"
#define LABEL_m43 "x"
#define DEFINE_v33(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return v33(x, rm_unitary_##fn); }
#define TYPE_v33 "QQ$"
#define LABEL_v33 "x"
#define DEFINE_v3s(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return v3s(x, rm_unitary_##fn); }
#define TYPE_v3s "QQ$"
#define LABEL_v3s "x"
#define DEFINE_m4s(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return m4s(x, rm_unitary_##fn); }
#define TYPE_m4s "QQ$"
#define LABEL_m4s "x"
#define DEFINE_mms(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y, double z); XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y, double z) { return mms(x, y, z, rm_unitary_##fn); }
#define TYPE_mms "QQQB$"
#define LABEL_mms "x,y,z"
#define DEFINE_local(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return local(x, rm_unitary_##fn); }
#define TYPE_local "QQ$"
#define LABEL_local "x"
#define DEFINE_v34(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return v34(x, rm_unitary_##fn); }
#define TYPE_v34 "QQ$"
#define LABEL_v34 "x"
#define DEFINE_dus(fn) __declspec(dllexport) XLOPER12 *xll_##fn(double x, XLOPER12 *y); XLOPER12 *xll_##fn(double x, XLOPER12 *y) { return dus(x, y, rm_unitary_##fn); }
#define TYPE_dus "QBQ$"
#define LABEL_dus "x,y"
#define DEFINE_duvs(fn) __declspec(dllexport) XLOPER12 *xll_##fn(double x, XLOPER12 *y, XLOPER12 *z); XLOPER12 *xll_##fn(double x, XLOPER12 *y, XLOPER12 *z) { return duvs(x, y, z, rm_unitary_##fn); }
#define TYPE_duvs "QBQQ$"
#define LABEL_duvs "x,y,z"
#define DEFINE_duvc(fn) __declspec(dllexport) XLOPER12 *xll_##fn(double x, XLOPER12 *y, XLOPER12 *z); XLOPER12 *xll_##fn(double x, XLOPER12 *y, XLOPER12 *z) { return duvc(x, y, z, rm_unitary_##fn); }
#define TYPE_duvc "QBQQ$"
#define LABEL_duvc "x,y,z"
#define DEFINE_m22s(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y); XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y) { return m22s(x, y, rm_unitary_##fn); }
#define TYPE_m22s "QQQ$"
#define LABEL_m22s "x,y"
#define DEFINE_phases(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return phases(x, rm_unitary_##fn); }
#define TYPE_phases "QQ$"
#define LABEL_phases "x"
#define DEFINE_vvs(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y); XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y) { return vvs(x, y, rm_unitary_##fn); }
#define TYPE_vvs "QQQ$"
#define LABEL_vvs "x,y"
#define DEFINE_vvc(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y); XLOPER12 *xll_##fn(XLOPER12 *x, XLOPER12 *y) { return vvc(x, y, rm_unitary_##fn); }
#define TYPE_vvc "QQQ$"
#define LABEL_vvc "x,y"
#define DEFINE_special(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return special(x, rm_unitary_##fn); }
#define TYPE_special "QQ$"
#define LABEL_special "x"
#define DEFINE_m44(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return m44(x, rm_unitary_##fn); }
#define TYPE_m44 "QQ$"
#define LABEL_m44 "x"
#define DEFINE_eigen(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return eigen(x, rm_unitary_##fn); }
#define TYPE_eigen "QQ$"
#define LABEL_eigen "x"
#define DEFINE_kak(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return kak(x, rm_unitary_##fn); }
#define TYPE_kak "QQ$"
#define LABEL_kak "x"
#define DEFINE_v34m(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return v34m(x, rm_unitary_##fn); }
#define TYPE_v34m "QQ$"
#define LABEL_v34m "x"
#define DEFINE_v3su(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x, double y); XLOPER12 *xll_##fn(XLOPER12 *x, double y) { return v3su(x, y, rm_unitary_##fn); }
#define TYPE_v3su "QQB$"
#define LABEL_v3su "x,y"
#define DEFINE_m4su(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x, double y); XLOPER12 *xll_##fn(XLOPER12 *x, double y) { return m4su(x, y, rm_unitary_##fn); }
#define TYPE_m4su "QQB$"
#define LABEL_m4su "x,y"
#define DEFINE_v3b(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return v3b(x, rm_unitary_##fn); }
#define TYPE_v3b "QQ$"
#define LABEL_v3b "x"
#define DEFINE_m2v4(fn) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *x); XLOPER12 *xll_##fn(XLOPER12 *x) { return m2v4(x, rm_unitary_##fn); }
#define TYPE_m2v4 "QQ$"
#define LABEL_m2v4 "x"
#define UDF(fn, id, shape, help) DEFINE_##shape(fn)
#include "udf_list.h"
#undef UDF
static int text(XLOPER12 *value, XCHAR *buffer, const char *ascii) {
    size_t length = strlen(ascii); if (length > 255) { return 0; }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)ascii[i]; }
    value->xltype = xltypeStr; value->val.str = buffer; return 1;
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *name, const char *argument, const char *signature, const char *help) {
    XCHAR strings[10][256]; XLOPER12 values[10] = {0}; XLOPER12 *args[11] = {module}; XLOPER12 registered = {0};
    const char *const labels[] = {procedure, signature, name, argument, "1", "ricemath unitary", "", "", help, "Four finite phases (radians), or unitary 2 by 4 re, im pairs."};
    for (size_t i = 0; i < 10; ++i) {
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        else if (text(&values[i], strings[i], labels[i]) == 0) { return 0; }
        args[i + 1] = &values[i];
    }
    return excel(xlfRegister, &registered, 11, args) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int xlAutoOpen(void);
int xlAutoOpen(void) {
    HMODULE host = GetModuleHandleW(NULL);
    FARPROC address = host == NULL ? NULL : GetProcAddress(host, "MdCallBack12");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0}; int ok = 1;
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
#define UDF(fn, id, shape, help) ok = register_udf(&module, "xll_" #fn, "UNITARY." #id, LABEL_##shape, TYPE_##shape, help) && ok;
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, NULL, 1, release); return ok;
}
__declspec(dllexport) int xlAutoClose(void);
int xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[] = {16, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 'u', 'n', 'i', 't', 'a', 'r', 'y'};
    result.xltype = xltypeErr; result.val.err = xlerrValue;
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1.0) || (action->xltype == xltypeInt && action->val.w == 1))) { result.xltype = xltypeStr; result.val.str = name; }
    return &result;
}
