/* Fixture replay and direct C baselines, included by the harness build. */
#include <stdlib.h>
#include <inttypes.h>
static int dimension(double value, size_t *out) { if (!isfinite(value) || value < 0 || value > RM_UNITARY_MAX_DIM || trunc(value) != value) { return 0; } *out = (size_t)value; return 1; }
static size_t flatten_chamber(const rm_unitary_chamber_reduction *out, double *values) {
    if (out->count > RM_UNITARY_MAX_MOVES) { return 0; }
    memcpy(values, out->theta, sizeof out->theta); memcpy(values + 4, out->raw, sizeof out->raw); memcpy(values + 7, out->c, sizeof out->c);
    for (size_t i = 0; i < out->count; ++i) { values[10 + 3*i] = (double)out->moves[i].kind; values[11 + 3*i] = (double)out->moves[i].a; values[12 + 3*i] = (double)out->moves[i].b; }
    values[10 + 3*out->count] = (double)out->count; return 11 + 3*out->count;
}
static int baseline_euler(int32_t (*function)(const rm_unitary_mat2 *, rm_unitary_euler_angles *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); rm_unitary_euler_angles out = {0}; int32_t status = function(&a, &out, NULL); double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_chamber(int32_t (*function)(const double *, rm_unitary_chamber_reduction *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[4] = {0}; memcpy(&a, input + 0, 4 * sizeof(double)); rm_unitary_chamber_reduction out = {0}; int32_t status = function(a, &out, NULL); double output[41] = {0}; size_t width = flatten_chamber(&out, output); memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_s2(int32_t (*function)(double, rm_unitary_mat2 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; rm_unitary_mat2 out = {0}; int32_t status = function(x, &out, NULL); double output[8]; memcpy(output, &out, sizeof output); size_t width = 8; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_sss2(int32_t (*function)(double, double, double, rm_unitary_mat2 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; double y = input[1]; double z = input[2]; rm_unitary_mat2 out = {0}; int32_t status = function(x, y, z, &out, NULL); double output[8]; memcpy(output, &out, sizeof output); size_t width = 8; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_sss4(int32_t (*function)(double, double, double, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; double y = input[1]; double z = input[2]; rm_unitary_mat4 out = {0}; int32_t status = function(x, y, z, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_s4(int32_t (*function)(double, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; rm_unitary_mat4 out = {0}; int32_t status = function(x, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_ss4(int32_t (*function)(double, double, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; double y = input[1]; rm_unitary_mat4 out = {0}; int32_t status = function(x, y, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_mm4(int32_t (*function)(const rm_unitary_mat2 *, const rm_unitary_mat2 *, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); rm_unitary_mat2 b = {0}; memcpy(&b, input + 8, 8 * sizeof(double)); rm_unitary_mat4 out = {0}; int32_t status = function(&a, &b, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_m24(int32_t (*function)(const rm_unitary_mat2 *, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); rm_unitary_mat4 out = {0}; int32_t status = function(&a, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_m43(int32_t (*function)(const rm_unitary_mat4 *, const double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); double out[3] = {0}; int32_t status = function(&a, out, NULL); double output[3]; memcpy(output, &out, sizeof output); size_t width = 3; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_v33(int32_t (*function)(const double *, const double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double out[3] = {0}; int32_t status = function(a, out, NULL); double output[3]; memcpy(output, &out, sizeof output); size_t width = 3; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_v3s(int32_t (*function)(const double *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double out = {0}; int32_t status = function(a, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_m4s(int32_t (*function)(const rm_unitary_mat4 *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); double out = {0}; int32_t status = function(&a, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_mms(int32_t (*function)(const rm_unitary_mat4 *, const rm_unitary_mat4 *, double, int32_t *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_mat4 b = {0}; memcpy(&b, input + 32, 32 * sizeof(double)); double z = input[64]; int32_t out = {0}; int32_t status = function(&a, &b, z, &out, NULL); double output[] = {(double)out}; size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_local(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_local_factors *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_local_factors out = {0}; int32_t status = function(&a, &out, NULL); double output[17]; memcpy(output, &out, sizeof output); size_t width = 17; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_v34(int32_t (*function)(const double *, const double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double out[4] = {0}; int32_t status = function(a, out, NULL); double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_dus(int32_t (*function)(size_t, const rm_unitary_complex *, size_t, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; size_t d = 0; if (!dimension(x, &d)) { return 1; } size_t na = ((size_t)input[1]) * 2; rm_unitary_complex a[512] = {0}; memcpy(&a, input + 2, na * sizeof(double)); double out = {0}; int32_t status = function(d, a, na / 2, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_duvs(int32_t (*function)(size_t, const rm_unitary_complex *, size_t, const rm_unitary_complex *, size_t, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; size_t d = 0; if (!dimension(x, &d)) { return 1; } size_t na = ((size_t)input[1]) * 2; rm_unitary_complex a[512] = {0}; memcpy(&a, input + 2, na * sizeof(double)); size_t nb = length - 2 - na; rm_unitary_complex b[512] = {0}; memcpy(&b, input + 2 + na, nb * sizeof(double)); double out = {0}; int32_t status = function(d, a, na / 2, b, nb / 2, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_duvc(int32_t (*function)(size_t, const rm_unitary_complex *, size_t, const rm_unitary_complex *, size_t, rm_unitary_complex *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; size_t d = 0; if (!dimension(x, &d)) { return 1; } size_t na = ((size_t)input[1]) * 2; rm_unitary_complex a[512] = {0}; memcpy(&a, input + 2, na * sizeof(double)); size_t nb = length - 2 - na; rm_unitary_complex b[512] = {0}; memcpy(&b, input + 2 + na, nb * sizeof(double)); rm_unitary_complex out = {0}; int32_t status = function(d, a, na / 2, b, nb / 2, &out, NULL); double output[2]; memcpy(output, &out, sizeof output); size_t width = 2; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_m22s(int32_t (*function)(const rm_unitary_mat2 *, const rm_unitary_mat2 *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); rm_unitary_mat2 b = {0}; memcpy(&b, input + 8, 8 * sizeof(double)); double out = {0}; int32_t status = function(&a, &b, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_phases(int32_t (*function)(const double *, size_t, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[16] = {0}; memcpy(&a, input + 0, length * sizeof(double)); double out = {0}; int32_t status = function(a, length, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_vvs(int32_t (*function)(const double *, const double *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double b[3] = {0}; memcpy(&b, input + 3, 3 * sizeof(double)); double out = {0}; int32_t status = function(a, b, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_vvc(int32_t (*function)(const double *, const double *, rm_unitary_complex *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double b[3] = {0}; memcpy(&b, input + 3, 3 * sizeof(double)); rm_unitary_complex out = {0}; int32_t status = function(a, b, &out, NULL); double output[2]; memcpy(output, &out, sizeof output); size_t width = 2; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_special(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_mat4 *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); double phase = 0; rm_unitary_mat4 out = {0}; int32_t status = function(&a, &out, &phase, NULL); double output[33]; memcpy(output, &out, sizeof out); output[32] = phase; size_t width = 33; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_m44(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_mat4 out = {0}; int32_t status = function(&a, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_eigen(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_symmetric_eigen *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_symmetric_eigen out = {0}; int32_t status = function(&a, &out, NULL); double output[20]; memcpy(output, &out, sizeof output); size_t width = 20; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_kak(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_kak_decomposition *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_kak_decomposition out = {0}; int32_t status = function(&a, &out, NULL); double output[36]; memcpy(output, &out, sizeof output); size_t width = 36; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_v34m(int32_t (*function)(const double *, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); rm_unitary_mat4 out = {0}; int32_t status = function(a, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_v3su(int32_t (*function)(const double *, double, uint32_t *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double y = input[3]; uint32_t out = {0}; int32_t status = function(a, y, &out, NULL); double output[] = {(double)out}; size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_m4su(int32_t (*function)(const rm_unitary_mat4 *, double, uint32_t *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); double y = input[32]; uint32_t out = {0}; int32_t status = function(&a, y, &out, NULL); double output[] = {(double)out}; size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_v3b(int32_t (*function)(const double *, int32_t *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); int32_t out = {0}; int32_t status = function(a, &out, NULL); double output[] = {(double)out}; size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_m2v4(int32_t (*function)(const rm_unitary_mat2 *, const double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); double out[4] = {0}; int32_t status = function(&a, out, NULL); double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int pack(XLOPER12 *values, XLOPER12 storage[3][512], const int *descriptors, size_t count, const double *input, size_t length) {
    size_t offset = 0;
    for (size_t i = 0; i < count; ++i) {
        int kind = descriptors[i]; size_t width = kind > 0 ? (size_t)kind : 1;
        if (kind == -1) { width = i == 1 ? (size_t)input[1] * 2 : length - offset; }
        if (kind == -2) { width = length; }
        if (kind == 0) { if (offset >= length) { return 0; } values[i].xltype = xltypeNum; values[i].val.num = input[offset++]; if (count > 1 && descriptors[1] == -1) { offset = 2; } continue; }
        if (width > 512 || offset > length || width > length - offset) { return 0; }
        for (size_t j = 0; j < width; ++j) { storage[i][j].xltype = xltypeNum; storage[i][j].val.num = input[offset + j]; }
        values[i].xltype = xltypeMulti; values[i].val.array.lparray = storage[i]; values[i].val.array.rows = kind == 8 ? 2 : kind == 32 ? 4 : 1;
        values[i].val.array.columns = (int32_t)(width / (size_t)values[i].val.array.rows); offset += width;
    }
    return offset == length;
}
static const XLOPER12 *invoke_euler(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {8};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_chamber(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {4};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_s2(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {0};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(values[0].val.num);
}
static const XLOPER12 *invoke_sss2(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(double, double, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {0, 0, 0};
    if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, values[1].val.num, values[2].val.num);
}
static const XLOPER12 *invoke_sss4(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(double, double, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {0, 0, 0};
    if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, values[1].val.num, values[2].val.num);
}
static const XLOPER12 *invoke_s4(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {0};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(values[0].val.num);
}
static const XLOPER12 *invoke_ss4(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(double, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {0, 0};
    if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, values[1].val.num);
}
static const XLOPER12 *invoke_mm4(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {8, 8};
    if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1]);
}
static const XLOPER12 *invoke_m24(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {8};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_m43(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {32};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_v33(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {3};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_v3s(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {3};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_m4s(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {32};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_mms(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {32, 32, 0};
    if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1], values[2].val.num);
}
static const XLOPER12 *invoke_local(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {32};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_v34(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {3};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_dus(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(double, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {0, -1};
    if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, &values[1]);
}
static const XLOPER12 *invoke_duvs(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(double, XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {0, -1, -1};
    if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, &values[1], &values[2]);
}
static const XLOPER12 *invoke_duvc(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(double, XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {0, -1, -1};
    if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, &values[1], &values[2]);
}
static const XLOPER12 *invoke_m22s(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {8, 8};
    if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1]);
}
static const XLOPER12 *invoke_phases(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {-2};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_vvs(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {3, 3};
    if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1]);
}
static const XLOPER12 *invoke_vvc(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {3, 3};
    if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1]);
}
static const XLOPER12 *invoke_special(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {32};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_m44(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {32};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_eigen(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {32};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_kak(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {32};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_v34m(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {3};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_v3su(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {3, 0};
    if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0], values[1].val.num);
}
static const XLOPER12 *invoke_m4su(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {32, 0};
    if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0], values[1].val.num);
}
static const XLOPER12 *invoke_v3b(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {3};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static const XLOPER12 *invoke_m2v4(HMODULE module, const char *name, const double *input, size_t length) {
    XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0};
    const int descriptors[] = {8};
    if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; }
    memcpy(&function, &address, sizeof function); return function == NULL ? NULL : function(&values[0]);
}
static size_t decode(char *text, double *values) {
    size_t count = 0; char *end = NULL;
    if (strcmp(text, "-") == 0) { return 0; }
    while (*text != '\0' && count < 1026) { uint64_t bits = strtoull(text, &end, 16); if (end == text || (*end != ',' && *end != '\0')) { return 1027; } memcpy(&values[count++], &bits, sizeof bits); text = *end == ',' ? end + 1 : end; }
    return *text == '\0' ? count : 1027;
}
static int equal_result(const XLOPER12 *actual, int status, const double *expected, size_t width) {
    if (actual == NULL) { return 0; }
    if (status != 0) { return is_error(actual, rm_unitary_error_kind(status) <= RM_UNITARY_NO_VALUE ? xlerrNum : xlerrValue); }
    if (actual->xltype == xltypeNum) { return width == 1 && memcmp(&actual->val.num, expected, sizeof(double)) == 0; }
    if (actual->xltype != xltypeMulti || actual->val.array.rows != 1 || actual->val.array.columns != (int32_t)width || actual->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < width; ++i) { const XLOPER12 *cell = &actual->val.array.lparray[i]; if (cell->xltype != xltypeNum || memcmp(&cell->val.num, expected + i, sizeof(double)) != 0) { return 0; } }
    return 1;
}
static int dispatch(HMODULE module, const char *name, const double *input, size_t length, int status, const double *expected, size_t width) {
#define UDF(fn, id, shape, help) if (strcmp(name, #fn) == 0) { return equal_result(invoke_##shape(module, "xll_" #fn, input, length), status, expected, width); }
#include "udf_list.h"
#undef UDF
    return -1;
}
static int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); char line[65536]; size_t total = 0, replayed = 0, skipped = 0, differences = 0, end_count = 0; int ended = 0;
    if (file == NULL) { (void)fprintf(stderr, "Missing results file: %s\n", path); return 1; }
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { if (ended) { ++differences; } ended = 1; end_count = (size_t)strtoull(line + 4, NULL, 10); continue; }
        char *fields[8] = {0}; char *cursor = line;
        for (size_t i = 0; i < 8; ++i) { fields[i] = cursor; char *tab = strchr(cursor, '\t'); if (tab == NULL) { if (i != 7) { cursor = NULL; } break; } *tab = '\0'; cursor = tab + 1; }
        if (cursor == NULL || strcmp(fields[0], "R") != 0 || ended) { ++differences; continue; }
        ++total; if (strcmp(fields[1], "f64") != 0) { continue; }
        double input[1026] = {0}, expected[1026] = {0}; size_t length = decode(fields[4], input), width = decode(fields[6], expected);
        int status = (int)strtol(fields[5], NULL, 10); int match = length > 1026 || width > 1026 ? 0 : dispatch(module, fields[2], input, length, status, expected, width);
        if (match < 0) { ++skipped; (void)printf("Unregistered fixture UDF: %s\n", fields[2]); continue; } ++replayed;
        if (!match && differences++ < 10) { (void)fprintf(stderr, "Replay difference: %s %s\n", fields[2], fields[3]); }
    }
    int read_failed = ferror(file); (void)fclose(file);
    (void)printf("XLL replay: %llu f64 rows, %llu unregistered, %llu differences\n", (unsigned long long)replayed, (unsigned long long)skipped, (unsigned long long)differences);
    return read_failed || !ended || total != end_count || replayed == 0 || differences != 0;
}
enum { size_euler = 8 }; static void seed_euler(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_chamber = 4 }; static void seed_chamber(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_s2 = 1 }; static void seed_s2(double *input) { const double values[] = {0.0}; memcpy(input, values, sizeof values); }
enum { size_sss2 = 3 }; static void seed_sss2(double *input) { const double values[] = {0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_sss4 = 3 }; static void seed_sss4(double *input) { const double values[] = {0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_s4 = 1 }; static void seed_s4(double *input) { const double values[] = {0.0}; memcpy(input, values, sizeof values); }
enum { size_ss4 = 2 }; static void seed_ss4(double *input) { const double values[] = {0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_mm4 = 16 }; static void seed_mm4(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_m24 = 8 }; static void seed_m24(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_m43 = 32 }; static void seed_m43(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_v33 = 3 }; static void seed_v33(double *input) { const double values[] = {0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_v3s = 3 }; static void seed_v3s(double *input) { const double values[] = {0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_m4s = 32 }; static void seed_m4s(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_mms = 65 }; static void seed_mms(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_local = 32 }; static void seed_local(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_v34 = 3 }; static void seed_v34(double *input) { const double values[] = {0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_dus = 10 }; static void seed_dus(double *input) { const double values[] = {2.0, 4.0, 1.0, 0, 0, 0, 0, 0, 1, 0}; memcpy(input, values, sizeof values); }
enum { size_duvs = 18 }; static void seed_duvs(double *input) { const double values[] = {2.0, 4.0, 1.0, 0, 0, 0, 0, 0, 1, 0, 1.0, 0, 0, 0, 0, 0, 1, 0}; memcpy(input, values, sizeof values); }
enum { size_duvc = 18 }; static void seed_duvc(double *input) { const double values[] = {2.0, 4.0, 1.0, 0, 0, 0, 0, 0, 1, 0, 1.0, 0, 0, 0, 0, 0, 1, 0}; memcpy(input, values, sizeof values); }
enum { size_m22s = 16 }; static void seed_m22s(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_phases = 4 }; static void seed_phases(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_vvs = 6 }; static void seed_vvs(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_vvc = 6 }; static void seed_vvc(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_special = 32 }; static void seed_special(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_m44 = 32 }; static void seed_m44(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_eigen = 32 }; static void seed_eigen(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_kak = 32 }; static void seed_kak(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_v34m = 3 }; static void seed_v34m(double *input) { const double values[] = {0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_v3su = 4 }; static void seed_v3su(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_m4su = 33 }; static void seed_m4su(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_v3b = 3 }; static void seed_v3b(double *input) { const double values[] = {0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_m2v4 = 8 }; static void seed_m2v4(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
static void smoke(HMODULE module) {
    double input[1026] = {0}, expected[41] = {0}; size_t width = 0; int status = 0;
#define UDF(fn, id, shape, help) seed_##shape(input); status = baseline_##shape(rm_unitary_##fn, input, size_##shape, expected, &width); check(status == 0, "C smoke baseline " #fn); check(dispatch(module, #fn, input, size_##shape, status, expected, width) == 1, "C smoke bits " #fn);
#include "udf_list.h"
#undef UDF
}
static void coverage(void) {
    FILE *file = fopen("capi/include/ricemath_unitary.h", "r"); char line[2048];
    check(file != NULL, "C header for export coverage"); if (file == NULL) { return; }
    while (fgets(line, sizeof line, file) != NULL) {
        char name[128] = {0}; if (sscanf(line, "int32_t rm_unitary_%127[^ (]", name) != 1 || strstr(name, "_f32") != NULL || strcmp(name, "error_kind") == 0) { continue; }
        int found = 0; for (size_t i = 0; i < sizeof names / sizeof *names; ++i) { if (strcmp(name, names[i]) == 0) { found = 1; } }
        if (!found) { (void)fprintf(stderr, "Missing UDF row: rm_unitary_%s\n", name); ++failures; }
    }
    check(ferror(file) == 0, "C header read"); (void)fclose(file);
}
