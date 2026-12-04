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
static int baseline_m43(int32_t (*function)(const rm_unitary_mat4 *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat4 a = {0}; memcpy(&a, input + 0, 32 * sizeof(double)); double out[3] = {0}; int32_t status = function(&a, out, NULL); double output[3]; memcpy(output, &out, sizeof output); size_t width = 3; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_v33(int32_t (*function)(const double *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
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
static int baseline_v34(int32_t (*function)(const double *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[3] = {0}; memcpy(&a, input + 0, 3 * sizeof(double)); double out[4] = {0}; int32_t status = function(a, out, NULL); double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_dus(int32_t (*function)(double, const rm_unitary_complex *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; size_t d = 0; if (!dimension(x, &d)) { return 1; } size_t na = (length - 2) / 1; rm_unitary_complex b[512] = {0}; memcpy(&b, input + 1, na * sizeof(double)); double out = {0}; int32_t status = function(d, a, na / 2, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_duvs(int32_t (*function)(double, const rm_unitary_complex *, const rm_unitary_complex *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; size_t d = 0; if (!dimension(x, &d)) { return 1; } size_t na = (length - 2) / 2; rm_unitary_complex b[512] = {0}; memcpy(&b, input + 1, na * sizeof(double)); size_t nb = length - 2 - na; rm_unitary_complex a[512] = {0}; memcpy(&a, input + 2 + na, nb * sizeof(double)); double out = {0}; int32_t status = function(d, a, na / 2, b, nb / 2, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_duvc(int32_t (*function)(double, const rm_unitary_complex *, const rm_unitary_complex *, rm_unitary_complex *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double x = input[0]; size_t d = 0; if (!dimension(x, &d)) { return 1; } size_t na = (length - 2) / 2; rm_unitary_complex b[512] = {0}; memcpy(&b, input + 1, na * sizeof(double)); size_t nb = length - 2 - na; rm_unitary_complex a[512] = {0}; memcpy(&a, input + 2 + na, nb * sizeof(double)); rm_unitary_complex out = {0}; int32_t status = function(d, a, na / 2, b, nb / 2, &out, NULL); double output[2]; memcpy(output, &out, sizeof output); size_t width = 2; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_m22s(int32_t (*function)(const rm_unitary_mat2 *, const rm_unitary_mat2 *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); rm_unitary_mat2 b = {0}; memcpy(&b, input + 8, 8 * sizeof(double)); double out = {0}; int32_t status = function(&a, &b, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
static int baseline_phases(int32_t (*function)(const double *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; double a[16] = {0}; memcpy(&a, input + 0, length * sizeof(double)); double out = {0}; int32_t status = function(a, na, &out, NULL); double output[1]; memcpy(output, &out, sizeof output); size_t width = 1; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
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
static int baseline_m2v4(int32_t (*function)(const rm_unitary_mat2 *, double *, rm_unitary_error_detail *), const double *input, size_t length, double *expected, size_t *count) {
    (void)length; rm_unitary_mat2 a = {0}; memcpy(&a, input + 0, 8 * sizeof(double)); double out[4] = {0}; int32_t status = function(&a, out, NULL); double output[4]; memcpy(output, &out, sizeof output); size_t width = 4; memcpy(expected, output, width * sizeof(double)); *count = width; return status;
}
