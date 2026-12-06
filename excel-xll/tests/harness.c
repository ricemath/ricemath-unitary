/* Registration and UDF contract checks; independent Excel callback host. */
#include <stdint.h>
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <stringapiset.h>
#include <winnls.h>
#include "xll_abi.h"
#include "ricemath_unitary.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static int failures;
static unsigned registered[56];
static unsigned frees;
static int coerce_failure;
static const char *const names[] = {
#define UDF(fn, id, shape, help) #fn,
#include "udf_list.h"
#undef UDF
};
static const char *const ids[] = {
#define UDF(fn, id, shape, help) "UNITARY." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const signatures[] = {     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QB$",     "QB$",     "QB$",     "QBBB$",     "QBBB$",     "QQQ$",     "QB$",     "QB$",     "QB$",     "QB$",     "QBB$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQQB$",     "QQ$",     "QQ$",     "QBQ$",     "QBQQ$",     "QBQQ$",     "QBQQ$",     "QBQQ$",     "QBQQ$",     "QBQQ$",     "QQ$",     "QQQ$",     "QQQ$",     "QQQ$",     "QQQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQB$",     "QQB$",     "QQ$", }; 
static void check(int condition, const char *message) {
    if (!condition) { (void)fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static int matches(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        (size_t)value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR filename[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && count == 0 && result != NULL) {
        result->xltype = xltypeStr; result->val.str = filename; return xlretSuccess;
    }
    if (function == xlFree) { ++frees; return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL && result != NULL) {
        if (coerce_failure != 0) { return 1; }
        *result = *args[0]; return xlretSuccess;
    }
    if (function == xlfRegister && count == 11 && args != NULL && result != NULL) {
        for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) {
            if (matches(args[3], ids[i]) != 0) {
                char procedure[80];
                (void)snprintf(procedure, sizeof procedure, "xll_%s", names[i]);
                ++registered[i]; check(matches(args[1], procedure), "export name");
                check(matches(args[2], signatures[i]), "thread-safe type text");
                check(matches(args[6], "ricemath unitary"), "category");
                result->xltype = xltypeNum; result->val.num = (double)i + 1.0; return xlretSuccess;
            }
        }
    }
    check(0, "unexpected callback"); return 1;
}
typedef XLOPER12 *(*Udf)(XLOPER12 *);
static void verify_result(const XLOPER12 *result, const double *expected, size_t width) {
    check(result != NULL && result->xltype == xltypeMulti, "multi result");
    if (result == NULL || result->xltype != xltypeMulti) { return; }
    int shape = result->val.array.rows == 1 && result->val.array.columns == (int32_t)width && result->val.array.lparray != NULL;
    check(shape, "result shape"); if (shape == 0) { return; }
    for (size_t i = 0; i < width; ++i) {
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &result->val.array.lparray[i].val.num, sizeof actual_bits);
        memcpy(&expected_bits, &expected[i], sizeof expected_bits);
        check(result->val.array.lparray[i].xltype == xltypeNum && actual_bits == expected_bits, "C result bits");
    }
}
static int is_error(const XLOPER12 *value, int32_t code) {
    return value != NULL && value->xltype == xltypeErr && value->val.err == code;
}
static void exercise(HMODULE module, size_t row) {
    if (row >= sizeof names / sizeof *names) { check(0, "UDF row bound"); return; }
    double input[8] = {1, 0, 0, 0, 0, 0, 1, 0};
    double expected[41] = {0};
    size_t length = row == 0 ? 4 : 8;
    size_t width = 4;
    XLOPER12 cells[8] = {0};
    XLOPER12 argument = {0};
    char procedure[80]; Udf call = NULL;
    FARPROC address;
    int32_t status;
    if (row == 0) {
        rm_unitary_chamber_reduction output = {0};
        for (size_t i = 0; i < 4; ++i) { input[i] = (double)i - 1.5; }
        status = rm_unitary_weyl_chamber(input, &output, NULL);
        memcpy(expected, output.theta, sizeof output.theta);
        memcpy(expected + 4, output.raw, sizeof output.raw);
        memcpy(expected + 7, output.c, sizeof output.c);
        check(output.count <= RM_UNITARY_MAX_MOVES, "C move count");
        if (output.count > RM_UNITARY_MAX_MOVES) { return; }
        width = 11 + 3 * output.count;
        expected[width - 1] = (double)output.count;
        for (size_t i = 0; i < output.count; ++i) {
            expected[10 + 3 * i] = (double)output.moves[i].kind;
            expected[11 + 3 * i] = (double)output.moves[i].a;
            expected[12 + 3 * i] = (double)output.moves[i].b;
        }
    } else {
        rm_unitary_mat2 matrix = {0};
        check(rm_unitary_u3(0.7, 0.3, -0.4, &matrix, NULL) == 0, "construct input");
        for (size_t i = 0; i < 4; ++i) { input[2 * i] = matrix.m[i / 2][i % 2].re; input[2 * i + 1] = matrix.m[i / 2][i % 2].im; }
        rm_unitary_euler_angles output = {0};
        if (row == 1) { status = rm_unitary_zxz_angles(&matrix, &output, NULL); }
        else if (row == 2) { status = rm_unitary_xyx_angles(&matrix, &output, NULL); }
        else { status = rm_unitary_xzx_angles(&matrix, &output, NULL); }
        expected[0] = output.theta; expected[1] = output.phi;
        expected[2] = output.lambda; expected[3] = output.phase;
    }
    check(status == 0, "C baseline");
    for (size_t i = 0; i < length; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = input[i]; }
    argument.xltype = xltypeMulti; argument.val.array.lparray = cells;
    argument.val.array.rows = row == 0 ? 1 : 2; argument.val.array.columns = 4;
    (void)snprintf(procedure, sizeof procedure, "xll_%s", names[row]);
    address = GetProcAddress(module, procedure); memcpy((void *)&call, (const void *)&address, sizeof call);
    check(call != NULL, "UDF export"); if (call == NULL) { return; }
    const XLOPER12 *result = call(&argument);
    verify_result(result, expected, width);
    argument.val.array.columns = 3; result = call(&argument);
    check(is_error(result, xlerrNum), "wrong slice length");
    argument.val.array.columns = 4; cells[0].val.num = NAN; result = call(&argument);
    check(is_error(result, xlerrNum), "invalid numeric input");
    coerce_failure = 1; result = call(&argument); coerce_failure = 0;
    check(is_error(result, xlerrValue), "coercion failure");
}
/* Fixture replay and direct C baselines, included by the harness build. */
#include <stdlib.h>
#include <stdint.h>
#include <stddef.h>
#include <string.h>
static int dimension(double value, size_t *out) { if (!(value >= 0.0) || !(value <= (double)RM_UNITARY_MAX_DIM) || trunc(value) != value) { return 0; } *out = (size_t)value; return 1; }
static size_t flatten_chamber(const rm_unitary_chamber_reduction *out, double *values) {
    if (out->count > RM_UNITARY_MAX_MOVES) { return 0; }
    memcpy(values, out->theta, sizeof out->theta); memcpy(values + 4, out->raw, sizeof out->raw); memcpy(values + 7, out->c, sizeof out->c);
    for (size_t i = 0; i < out->count; ++i) { values[10 + 3*i] = (double)out->moves[i].kind; values[11 + 3*i] = (double)out->moves[i].a; values[12 + 3*i] = (double)out->moves[i].b; }
    values[10 + 3*out->count] = (double)out->count; return 11 + 3*out->count;
}
static int baseline_euler(int32_t (*function)(const rm_unitary_mat2 *, rm_unitary_euler_angles *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); rm_unitary_euler_angles out = {0}; int32_t status = function(&a, &out, NULL); double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_chamber(int32_t (*function)(const double *, rm_unitary_chamber_reduction *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[4] = {0}; memcpy(&a, input + 0, 4 * sizeof(double)); rm_unitary_chamber_reduction out = {0}; int32_t status = function(a, &out, NULL); double output[41] = {0}; size_t width = flatten_chamber(&out, output); memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_s2(int32_t (*function)(double, rm_unitary_mat2 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double x = input[0]; rm_unitary_mat2 out = {0}; int32_t status = function(x, &out, NULL); double output[8]; memcpy(output, &out, sizeof output); size_t width = 8; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_sss2(int32_t (*function)(double, double, double, rm_unitary_mat2 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double x = input[0]; double y = input[1]; double z = input[2]; rm_unitary_mat2 out = {0}; int32_t status = function(x, y, z, &out, NULL); double output[8]; memcpy(output, &out, sizeof output); size_t width = 8; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_sss4(int32_t (*function)(double, double, double, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double x = input[0]; double y = input[1]; double z = input[2]; rm_unitary_mat4 out = {0}; int32_t status = function(x, y, z, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_s4(int32_t (*function)(double, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double x = input[0]; rm_unitary_mat4 out = {0}; int32_t status = function(x, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_ss4(int32_t (*function)(double, double, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double x = input[0]; double y = input[1]; rm_unitary_mat4 out = {0}; int32_t status = function(x, y, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_mm4(int32_t (*function)(const rm_unitary_mat2 *, const rm_unitary_mat2 *, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); rm_unitary_mat2 b = {0}; memcpy(&b, input + 8, 8 * sizeof(double)); rm_unitary_mat4 out = {0}; int32_t status = function(&a, &b, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_m24(int32_t (*function)(const rm_unitary_mat2 *, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); rm_unitary_mat4 out = {0}; int32_t status = function(&a, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_m43(int32_t (*function)(const rm_unitary_mat4 *, const double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); double out[3] = {0}; int32_t status = function(&a, out, NULL); double output[3]; memcpy(output, &out, sizeof output); size_t width = 3; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_v33(int32_t (*function)(const double *, const double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double out[3] = {0}; int32_t status = function(a, out, NULL); double output[3]; memcpy(output, &out, sizeof output); size_t width = 3; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_v3s(int32_t (*function)(const double *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double out = {0}; int32_t status = function(a, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_m4s(int32_t (*function)(const rm_unitary_mat4 *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); double out = {0}; int32_t status = function(&a, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_mms(int32_t (*function)(const rm_unitary_mat4 *, const rm_unitary_mat4 *, double, int32_t *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_mat4 b = {0}; memcpy(&b, input + 32, 32 * sizeof(double)); double z = input[64]; int32_t out = {0}; int32_t status = function(&a, &b, z, &out, NULL); const double output[] = {(double)out}; size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_local(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_local_factors *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_local_factors out = {0}; int32_t status = function(&a, &out, NULL); double output[17]; memcpy(output, &out, sizeof output); size_t width = 17; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_v34(int32_t (*function)(const double *, const double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double out[4] = {0}; int32_t status = function(a, out, NULL); double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_dus(int32_t (*function)(size_t, const rm_unitary_complex *, size_t, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double x = input[0]; size_t d = 0; if (!dimension(x, &d)) { return 1; } size_t na = ((size_t)input[1]) * 2; rm_unitary_complex a[512] = {0}; memcpy(&a, input + 2, na * sizeof(double)); double out = {0}; int32_t status = function(d, a, na / 2, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_duvs(int32_t (*function)(size_t, const rm_unitary_complex *, size_t, const rm_unitary_complex *, size_t, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double x = input[0]; size_t d = 0; if (!dimension(x, &d)) { return 1; } size_t na = ((size_t)input[1]) * 2; rm_unitary_complex a[512] = {0}; memcpy(&a, input + 2, na * sizeof(double)); size_t nb = length - 2 - na; rm_unitary_complex b[512] = {0}; memcpy(&b, input + 2 + na, nb * sizeof(double)); double out = {0}; int32_t status = function(d, a, na / 2, b, nb / 2, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_duvc(int32_t (*function)(size_t, const rm_unitary_complex *, size_t, const rm_unitary_complex *, size_t, rm_unitary_complex *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double x = input[0]; size_t d = 0; if (!dimension(x, &d)) { return 1; } size_t na = ((size_t)input[1]) * 2; rm_unitary_complex a[512] = {0}; memcpy(&a, input + 2, na * sizeof(double)); size_t nb = length - 2 - na; rm_unitary_complex b[512] = {0}; memcpy(&b, input + 2 + na, nb * sizeof(double)); rm_unitary_complex out = {0}; int32_t status = function(d, a, na / 2, b, nb / 2, &out, NULL); double output[2]; memcpy(output, &out, sizeof output); size_t width = 2; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_m22s(int32_t (*function)(const rm_unitary_mat2 *, const rm_unitary_mat2 *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); rm_unitary_mat2 b = {0}; memcpy(&b, input + 8, 8 * sizeof(double)); double out = {0}; int32_t status = function(&a, &b, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_phases(int32_t (*function)(const double *, size_t, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[16] = {0}; memcpy(&a, input + 0, length * sizeof(double)); double out = {0}; int32_t status = function(a, length, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_vvs(int32_t (*function)(const double *, const double *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double b[3] = {0}; memcpy(&b, input + 3, 3 * sizeof(double)); double out = {0}; int32_t status = function(a, b, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_vvc(int32_t (*function)(const double *, const double *, rm_unitary_complex *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double b[3] = {0}; memcpy(&b, input + 3, 3 * sizeof(double)); rm_unitary_complex out = {0}; int32_t status = function(a, b, &out, NULL); double output[2]; memcpy(output, &out, sizeof output); size_t width = 2; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_special(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_mat4 *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); double phase = 0; rm_unitary_mat4 out = {0}; int32_t status = function(&a, &out, &phase, NULL); double output[33]; memcpy(output, &out, sizeof out); output[32] = phase; size_t width = 33; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_m44(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_mat4 out = {0}; int32_t status = function(&a, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_eigen(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_symmetric_eigen *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_symmetric_eigen out = {0}; int32_t status = function(&a, &out, NULL); double output[20]; memcpy(output, &out, sizeof output); size_t width = 20; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_kak(int32_t (*function)(const rm_unitary_mat4 *, rm_unitary_kak_decomposition *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); rm_unitary_kak_decomposition out = {0}; int32_t status = function(&a, &out, NULL); double output[36]; memcpy(output, &out, sizeof output); size_t width = 36; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_v34m(int32_t (*function)(const double *, rm_unitary_mat4 *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); rm_unitary_mat4 out = {0}; int32_t status = function(a, &out, NULL); double output[32]; memcpy(output, &out, sizeof output); size_t width = 32; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_v3su(int32_t (*function)(const double *, double, uint32_t *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double y = input[3]; uint32_t out = {0}; int32_t status = function(a, y, &out, NULL); const double output[] = {(double)out}; size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_m4su(int32_t (*function)(const rm_unitary_mat4 *, double, uint32_t *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); double y = input[32]; uint32_t out = {0}; int32_t status = function(&a, y, &out, NULL); const double output[] = {(double)out}; size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_v3b(int32_t (*function)(const double *, int32_t *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); int32_t out = {0}; int32_t status = function(a, &out, NULL); const double output[] = {(double)out}; size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int baseline_m2v4(int32_t (*function)(const rm_unitary_mat2 *, const double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) { (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); double out[4] = {0}; int32_t status = function(&a, out, NULL); double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; memcpy(expected, output, width * sizeof(double)); *count = width; return status; }
static int pack_range(XLOPER12 *value, XLOPER12 *storage, int kind, const double *input, size_t width) {
    if (width > 512) { return 0; }
    for (size_t j = 0; j < width; ++j) { storage[j].xltype = xltypeNum; storage[j].val.num = input[j]; }
    value->xltype = xltypeMulti; value->val.array.lparray = storage; value->val.array.rows = 1;
    if (kind == 8) { value->val.array.rows = 2; } else if (kind == 32) { value->val.array.rows = 4; }
    value->val.array.columns = (int32_t)(width / (size_t)value->val.array.rows); return 1;
}
static int pack(XLOPER12 *values, XLOPER12 storage[3][512], const int *descriptors, size_t count, const double *input, size_t length) {
    size_t offset = 0;
    for (size_t i = 0; i < count; ++i) {
        int kind = descriptors[i]; size_t width = 1;
        if (kind > 0) { width = (size_t)kind; }
        if (kind == -1) { width = i == 1 ? (size_t)input[1] * 2 : length - offset; }
        if (kind == -2) { width = length; }
        if (offset > length || width > length - offset) { return 0; }
        if (kind == 0) { values[i].xltype = xltypeNum; values[i].val.num = input[offset]; }
        else if (!pack_range(&values[i], storage[i], kind, input + offset, width)) { return 0; }
        offset += width; if (i == 0 && descriptors[count - 1] == -1) { offset = 2; }
    }
    return offset == length;
}
static const XLOPER12 *invoke_euler(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {8}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_chamber(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {4}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_s2(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {0}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(values[0].val.num); }
static const XLOPER12 *invoke_sss2(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(double, double, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {0, 0, 0}; if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, values[1].val.num, values[2].val.num); }
static const XLOPER12 *invoke_sss4(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(double, double, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {0, 0, 0}; if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, values[1].val.num, values[2].val.num); }
static const XLOPER12 *invoke_s4(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {0}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(values[0].val.num); }
static const XLOPER12 *invoke_ss4(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(double, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {0, 0}; if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, values[1].val.num); }
static const XLOPER12 *invoke_mm4(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {8, 8}; if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1]); }
static const XLOPER12 *invoke_m24(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {8}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_m43(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {32}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_v33(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {3}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_v3s(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {3}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_m4s(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {32}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_mms(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {32, 32, 0}; if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1], values[2].val.num); }
static const XLOPER12 *invoke_local(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {32}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_v34(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {3}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_dus(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(double, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {0, -1}; if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, &values[1]); }
static const XLOPER12 *invoke_duvs(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(double, XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {0, -1, -1}; if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, &values[1], &values[2]); }
static const XLOPER12 *invoke_duvc(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(double, XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {0, -1, -1}; if (!pack(values, storage, descriptors, 3, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(values[0].val.num, &values[1], &values[2]); }
static const XLOPER12 *invoke_m22s(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {8, 8}; if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1]); }
static const XLOPER12 *invoke_phases(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {-2}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_vvs(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {3, 3}; if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1]); }
static const XLOPER12 *invoke_vvc(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *, XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {3, 3}; if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0], &values[1]); }
static const XLOPER12 *invoke_special(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {32}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_m44(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {32}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_eigen(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {32}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_kak(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {32}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_v34m(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {3}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_v3su(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {3, 0}; if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0], values[1].val.num); }
static const XLOPER12 *invoke_m4su(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *, double) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {32, 0}; if (!pack(values, storage, descriptors, 2, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0], values[1].val.num); }
static const XLOPER12 *invoke_v3b(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {3}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static const XLOPER12 *invoke_m2v4(HMODULE module, const char *name, const double *input, size_t length) { XLOPER12 *(*function)(XLOPER12 *) = NULL; FARPROC address = GetProcAddress(module, name); XLOPER12 values[3] = {0}; XLOPER12 storage[3][512] = {0}; const int descriptors[] = {8}; if (!pack(values, storage, descriptors, 1, input, length)) { return NULL; } memcpy((void *)&function, (const void *)&address, sizeof function); return function == NULL ? NULL : function(&values[0]); }
static size_t decode(const char *text, double *values) {
    size_t count = 0; char *end = NULL;
    if (strcmp(text, "-") == 0) { return 0; }
    while (*text != '\0' && count < 1026) { uint64_t bits = strtoull(text, &end, 16); if (end == text || (*end != ',' && *end != '\0')) { return 1027; } memcpy(&values[count++], &bits, sizeof bits); text = *end == ',' ? end + 1 : end; }
    return *text == '\0' ? count : 1027;
}
static int same_bits(double a, double b) { uint64_t x = 0; uint64_t y = 0; memcpy(&x, &a, sizeof x); memcpy(&y, &b, sizeof y); return x == y; }
static int equal_result(const XLOPER12 *actual, int status, const double *expected, size_t width) {
    if (actual == NULL) { return 0; }
    if (status != 0) { return is_error(actual, rm_unitary_error_kind(status) <= RM_UNITARY_NO_VALUE ? xlerrNum : xlerrValue); }
    if (actual->xltype == xltypeNum) { return width == 1 && same_bits(actual->val.num, expected[0]); }
    if (actual->xltype != xltypeMulti || actual->val.array.rows != 1 || actual->val.array.columns != (int32_t)width || actual->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < width; ++i) { const XLOPER12 *cell = &actual->val.array.lparray[i]; if (cell->xltype != xltypeNum || !same_bits(cell->val.num, expected[i])) { return 0; } }
    return 1;
}
static int dispatch(HMODULE module, const char *name, const double *input, size_t length, int status, const double *expected, size_t width) {
    const struct { const char *name; const XLOPER12 *(*invoke)(HMODULE, const char *, const double *, size_t); const char *procedure; } rows[] = {
#define UDF(fn, id, shape, help) {#fn, invoke_##shape, "xll_" #fn},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof rows / sizeof *rows; ++i) { if (strcmp(name, rows[i].name) == 0) { return equal_result(rows[i].invoke(module, rows[i].procedure, input, length), status, expected, width); } }
    return -1;
}
static int replay_line(HMODULE module, char *line, const char **name, const char **row) {
        char *fields[8] = {0}; char *cursor = line;
        for (size_t i = 0; i < 8; ++i) { fields[i] = cursor; char *tab = strchr(cursor, '\t'); if (tab == NULL) { if (i != 7) { cursor = NULL; } break; } *tab = '\0'; cursor = tab + 1; }
        if (cursor == NULL || strcmp(fields[0], "R") != 0) { return 0; }
        if (strcmp(fields[1], "f64") != 0) { return 2; }
        double input[1026] = {0}; double expected[1026] = {0}; size_t length = decode(fields[4], input); size_t width = decode(fields[6], expected);
        if (strcmp(fields[2], "weyl_chamber") == 0 && width == 41 && expected[40] >= 0 && expected[40] <= 10) { width = 11 + 3 * (size_t)expected[40]; expected[width - 1] = expected[40]; }
        *name = fields[2]; *row = fields[3]; int status = (int)strtol(fields[5], NULL, 10); return length > 1026 || width > 1026 ? 0 : dispatch(module, fields[2], input, length, status, expected, width);
}
static int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); char line[65536]; size_t total = 0; size_t replayed = 0; size_t skipped = 0; size_t differences = 0; size_t end_count = 0; int ended = 0;
    if (file == NULL) { (void)fprintf(stderr, "Missing results file: %s\n", path); return 1; }
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { if (ended) { ++differences; } ended = 1; end_count = (size_t)strtoull(line + 4, NULL, 10); continue; }
        ++total; const char *name = "malformed"; const char *row = "unknown"; int match = ended ? 0 : replay_line(module, line, &name, &row);
        if (match == 2) { continue; }
        if (match < 0) { ++skipped; (void)printf("Unregistered fixture UDF: %s\n", name); continue; } ++replayed;
        if (!match && differences++ < 10) { (void)fprintf(stderr, "Replay difference: %s %s\n", name, row); }
    }
    int read_failed = ferror(file); (void)fclose(file);
    (void)printf("XLL replay: %llu f64 rows, %llu unregistered, %llu differences\n", (unsigned long long)replayed, (unsigned long long)skipped, (unsigned long long)differences);
    return read_failed || !ended || total != end_count || replayed == 0 || differences != 0;
}
enum { size_euler = 8 }; static void seed_euler(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_chamber = 4 }; static void seed_chamber(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_s2 = 1 }; static void seed_s2(double *input) { const double values[] = {0.3}; memcpy(input, values, sizeof values); } enum { size_sss2 = 3 }; static void seed_sss2(double *input) { const double values[] = {0.3, 0.4, -0.2}; memcpy(input, values, sizeof values); } enum { size_sss4 = 3 }; static void seed_sss4(double *input) { const double values[] = {0.2, 0.1, 0.05}; memcpy(input, values, sizeof values); } enum { size_s4 = 1 }; static void seed_s4(double *input) { const double values[] = {0.3}; memcpy(input, values, sizeof values); } enum { size_ss4 = 2 }; static void seed_ss4(double *input) { const double values[] = {0.3, 0.4}; memcpy(input, values, sizeof values); } enum { size_mm4 = 16 }; static void seed_mm4(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_m24 = 8 }; static void seed_m24(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_m43 = 32 }; static void seed_m43(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_v33 = 3 }; static void seed_v33(double *input) { const double values[] = {0.2, 0.1, 0.05}; memcpy(input, values, sizeof values); } enum { size_v3s = 3 }; static void seed_v3s(double *input) { const double values[] = {0.2, 0.1, 0.05}; memcpy(input, values, sizeof values); } enum { size_m4s = 32 }; static void seed_m4s(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_mms = 65 }; static void seed_mms(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_local = 32 }; static void seed_local(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_v34 = 3 }; static void seed_v34(double *input) { const double values[] = {0.2, 0.1, 0.05}; memcpy(input, values, sizeof values); } enum { size_dus = 10 }; static void seed_dus(double *input) { const double values[] = {2.0, 4.0, 1.0, 0, 0, 0, 0, 0, 1, 0}; memcpy(input, values, sizeof values); } enum { size_duvs = 18 }; static void seed_duvs(double *input) { const double values[] = {2.0, 4.0, 1.0, 0, 0, 0, 0, 0, 1, 0, 1.0, 0, 0, 0, 0, 0, 1, 0}; memcpy(input, values, sizeof values); } enum { size_duvc = 18 }; static void seed_duvc(double *input) { const double values[] = {2.0, 4.0, 1.0, 0, 0, 0, 0, 0, 1, 0, 1.0, 0, 0, 0, 0, 0, 1, 0}; memcpy(input, values, sizeof values); } enum { size_m22s = 16 }; static void seed_m22s(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_phases = 4 }; static void seed_phases(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_vvs = 6 }; static void seed_vvs(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_vvc = 6 }; static void seed_vvc(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_special = 32 }; static void seed_special(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_m44 = 32 }; static void seed_m44(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_eigen = 32 }; static void seed_eigen(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
enum { size_kak = 32 }; static void seed_kak(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_v34m = 3 }; static void seed_v34m(double *input) { const double values[] = {0.2, 0.1, 0.05}; memcpy(input, values, sizeof values); } enum { size_v3su = 4 }; static void seed_v3su(double *input) { const double values[] = {0.0, 0.0, 0.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_m4su = 33 }; static void seed_m4su(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0}; memcpy(input, values, sizeof values); } enum { size_v3b = 3 }; static void seed_v3b(double *input) { const double values[] = {0.2, 0.1, 0.05}; memcpy(input, values, sizeof values); } enum { size_m2v4 = 8 }; static void seed_m2v4(double *input) { const double values[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0}; memcpy(input, values, sizeof values); }
static void smoke(HMODULE module) {
    double input[1026] = {0}; double expected[41] = {0}; size_t width = 0; int status = 0;
#define UDF(fn, id, shape, help) seed_##shape(input); status = baseline_##shape(rm_unitary_##fn, input, size_##shape, expected, &width); check(status == 0, "C smoke baseline " #fn); check(dispatch(module, #fn, input, size_##shape, status, expected, width) == 1, "C smoke bits " #fn); input[0] = NAN; check(dispatch(module, #fn, input, size_##shape, RM_UNITARY_INVALID_INPUT, expected, 0) == 1, "NaN input " #fn);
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
/* Guide contract checks, included after the fixture replay helpers. */
static int docs_vector_line(char *line, size_t capacity, const char *label,
                            const XLOPER12 *value, size_t width) {
    if (value == NULL || value->xltype != xltypeMulti ||
        value->val.array.rows != 1 || value->val.array.columns != (int32_t)width ||
        value->val.array.lparray == NULL) { return 0; }
    int used = snprintf(line, capacity, "%s:", label);
    if (used < 0 || (size_t)used >= capacity) { return 0; }
    size_t offset = (size_t)used;
    for (size_t i = 0; i < width; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        if (cell->xltype != xltypeNum) { return 0; }
        used = snprintf(line + offset, capacity - offset, " %.12g", cell->val.num);
        if (used < 0 || (size_t)used >= capacity - offset) { return 0; }
        offset += (size_t)used;
    }
    return 1;
}
static int docs_example(HMODULE module, char lines[4][256]) {
    const double angle[] = {0.5};
    const double coordinates[] = {0.3, 0.2, 0.1};
    const double pair[] = {0.3, 0.2, 0.1, 0.2, 0.1, 0};
    const double invalid[] = {NAN};
    if (!docs_vector_line(lines[0], 256, "UNITARY.RX(0.5)",
                          invoke_s2(module, "xll_rx", angle, 1), 8) ||
        !docs_vector_line(lines[1], 256, "UNITARY.MAKHLIN_FROM_WEYL(c)",
                          invoke_v33(module, "xll_makhlin_from_weyl", coordinates, 3), 3)) { return 0; }
    const XLOPER12 *value = invoke_vvs(module, "xll_canonical_process_fidelity", pair, 6);
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    int used = snprintf(lines[2], 256, "UNITARY.CANONICAL_PROCESS_FIDELITY(c,d): %.12g", value->val.num);
    if (used < 0 || used >= 256 ||
        !is_error(invoke_s2(module, "xll_rx", invalid, 1), xlerrNum)) { return 0; }
    (void)snprintf(lines[3], 256, "UNITARY.RX(NaN): #NUM!");
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    return 1;
}
static void docs_trim(char *line, size_t size) {
    if (size == 0) { return; }
    size_t end = strcspn(line, "\r\n");
    if (end >= size) { end = size - 1; }
    line[end] = '\0';
}
static int docs_difference(size_t number, const char *expected, const char *actual) {
    (void)fprintf(stderr, "docs/excel-xll.md:%llu: first differing line\nexpected: %s\nactual:   %s\n",
                  (unsigned long long)number, expected, actual);
    return 0;
}
static int docs_output(FILE *file, size_t *number, const char *const lines[4]) {
    char line[1024];
    for (size_t i = 0; i < 6; ++i) {
        const char *expected = "```";
        if (i == 0) { expected = "```text"; }
        else if (i < 5) { expected = lines[i - 1]; }
        ++*number;
        if (fgets(line, sizeof line, file) == NULL) { return docs_difference(*number, expected, "<end of file>"); }
        docs_trim(line, sizeof line);
        if (strcmp(line, expected) != 0) { return docs_difference(*number, expected, line); }
    }
    return 1;
}
static int docs_function(const char *line, unsigned *seen) {
    if (strncmp(line, "| `UNITARY.", 11) != 0) { return 1; }
    for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) {
        char prefix[128];
        (void)snprintf(prefix, sizeof prefix, "| `%s` |", ids[i]);
        if (strncmp(line, prefix, strlen(prefix)) == 0) {
            ++seen[i]; return seen[i] == 1 && registered[i] == 1;
        }
    }
    return 0;
}
static int docs_read(FILE *file, const char *const lines[4]) {
    char line[1024]; size_t number = 0; unsigned blocks = 0;
    unsigned seen[sizeof ids / sizeof *ids] = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        ++number; docs_trim(line, sizeof line);
        if (!docs_function(line, seen)) { return docs_difference(number, "one registered Excel id per table row", line); }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++blocks;
            if (blocks != 1 || !docs_output(file, &number, lines)) { return 0; }
        }
    }
    if (ferror(file) != 0 || blocks != 1) {
        (void)fprintf(stderr, "docs/excel-xll.md: unreadable file or missing unique example marker\n"); return 0;
    }
    for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) {
        if (seen[i] != 1) { (void)fprintf(stderr, "docs/excel-xll.md: missing function %s\n", ids[i]); return 0; }
    }
    return 1;
}
static int docs_check(HMODULE module) {
    char lines[4][256] = {{0}};
    if (!docs_example(module, lines)) { (void)fprintf(stderr, "XLL guide example: unexpected UDF result\n"); return 0; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)fprintf(stderr, "docs/excel-xll.md: cannot open guide\n"); return 0; }
    const char *const expected[] = {lines[0], lines[1], lines[2], lines[3]};
    int ok = docs_read(file, expected);
    if (fclose(file) != 0) { return 0; }
    return ok;
}
int main(int argc, char **argv) {
    WCHAR path[1024]; int (*open_addin)(void) = NULL; FARPROC address;
    if (argc < 3 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    check(module != NULL, "load XLL"); if (module == NULL) { return 1; }
    address = GetProcAddress(module, "xlAutoOpen"); memcpy((void *)&open_addin, (const void *)&address, sizeof open_addin);
    check(open_addin != NULL, "xlAutoOpen export");
    if (open_addin != NULL) { check(open_addin() == 1, "xlAutoOpen"); }
    for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) { check(registered[i] == 1, "registered once"); if (i < 4) { exercise(module, i); } }
    coverage(); smoke(module); check(replay(module, argv[2]) == 0, "fixture replay");
    check(docs_check(module), "XLL guide");
    check(frees > 0, "Excel allocations freed");
    check(FreeLibrary(module) != 0, "unload XLL");
    (void)printf("XLL harness: %d failures, %u UDFs\n", failures, (unsigned)(sizeof ids / sizeof *ids));
    return failures == 0 ? 0 : 1;
}
