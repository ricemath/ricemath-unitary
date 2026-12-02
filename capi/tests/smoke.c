/* C99 ABI smoke checks for both floating-point precisions. */
#include "ricemath_unitary.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;
static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) { (void)printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define TYPE(name, suffix) rm_unitary_##name##suffix
#define FN(name, suffix) rm_unitary_##name##suffix
#define PRECISION(T, S, tolerance) static void FN(check_precision, S)(void) { \
    const size_t n = sizeof(T); \
    TYPE(mat2, S) u = {0}; \
    TYPE(mat4, S) v = {0}; \
    TYPE(complex, S) z = {0}; \
    TYPE(local_factors, S) local = {0}; \
    TYPE(complex, S) flat2[4] = {{0}}; \
    TYPE(complex, S) flat4[16] = {{0}}; \
    T out = (T)7; \
    CHECK(sizeof(TYPE(complex, S)) == 2 * n); \
    CHECK(offsetof(TYPE(complex, S), re) == 0); \
    CHECK(offsetof(TYPE(complex, S), im) == n); \
    CHECK(sizeof(TYPE(mat2, S)) == 8 * n); \
    CHECK(sizeof(TYPE(mat4, S)) == 32 * n); \
    CHECK(offsetof(TYPE(mat2, S), m[1][0]) == 4 * n); \
    CHECK(offsetof(TYPE(mat4, S), m[1][0]) == 8 * n); \
    CHECK(sizeof(TYPE(euler_angles, S)) == 4 * n); \
    CHECK(offsetof(TYPE(euler_angles, S), phase) == 3 * n); \
    CHECK(sizeof(TYPE(symmetric_eigen, S)) == 20 * n); \
    CHECK(offsetof(TYPE(symmetric_eigen, S), o) == 4 * n); \
    CHECK(sizeof(TYPE(chamber_reduction, S)) == (n == 8 ? 208 : 164)); \
    CHECK(offsetof(TYPE(chamber_reduction, S), theta) == 0); \
    CHECK(offsetof(TYPE(chamber_reduction, S), raw) == 4 * n); \
    CHECK(offsetof(TYPE(chamber_reduction, S), c) == 7 * n); \
    CHECK(offsetof(TYPE(chamber_reduction, S), moves) == 10 * n); \
    CHECK(offsetof(TYPE(chamber_reduction, S), count) == 10 * n + 120); \
    CHECK(sizeof(((TYPE(chamber_reduction, S) *)0)->count) == sizeof(uint32_t)); \
    CHECK(sizeof(TYPE(local_factors, S)) == 17 * n); \
    CHECK(offsetof(TYPE(local_factors, S), phase) == 0); \
    CHECK(offsetof(TYPE(local_factors, S), a) == n); \
    CHECK(offsetof(TYPE(local_factors, S), b) == 9 * n); \
    CHECK(sizeof(TYPE(kak_decomposition, S)) == 36 * n); \
    CHECK(offsetof(TYPE(kak_decomposition, S), phase) == 0); \
    CHECK(offsetof(TYPE(kak_decomposition, S), a0) == n); \
    CHECK(offsetof(TYPE(kak_decomposition, S), a1) == 9 * n); \
    CHECK(offsetof(TYPE(kak_decomposition, S), c) == 17 * n); \
    CHECK(offsetof(TYPE(kak_decomposition, S), b0) == 20 * n); \
    CHECK(offsetof(TYPE(kak_decomposition, S), b1) == 28 * n); \
    CHECK(FN(rx, S)((T)0, &u, NULL) == 0); \
    for (size_t k = 0; k < 4; ++k) { \
        const size_t i = k / 2; \
        const size_t j = k % 2; \
        CHECK(u.m[i][j].re == (T)(i == j) && u.m[i][j].im == (T)0); \
        flat2[2 * i + j] = u.m[i][j]; \
    } \
    CHECK(FN(kron, S)(&u, &u, &v, NULL) == 0); \
    for (size_t k = 0; k < 16; ++k) { \
        const size_t i = k / 4; \
        const size_t j = k % 4; \
        CHECK(v.m[i][j].re == (T)(i == j) && v.m[i][j].im == (T)0); \
        flat4[4 * i + j] = v.m[i][j]; \
    } \
    CHECK(FN(unitarity_defect, S)(2, flat2, 4, &out, NULL) == 0 && out == (T)0); \
    CHECK(FN(trace_overlap, S)(4, flat4, 16, flat4, 16, &z, NULL) == 0); \
    CHECK(z.re == (T)4 && z.im == (T)0); \
    CHECK(FN(process_fidelity, S)(4, flat4, 16, flat4, 16, &out, NULL) == 0); \
    CHECK(fabs((double)out - 1.0) <= (tolerance)); \
    u.m[0][0].re = (T)7; \
    CHECK(FN(rx, S)((T)NAN, &u, NULL) == 257 && u.m[0][0].re == (T)7); \
    CHECK(FN(rx, S)((T)0, NULL, NULL) == 515); \
    CHECK(FN(process_fidelity, S)(17, flat4, 16, flat4, 16, &out, NULL) == 257); \
    CHECK(FN(process_fidelity, S)(4, flat4, 16, NULL, 0, &out, NULL) == 1027); \
    CHECK(FN(canonical_gate, S)((T)0.1, (T)0.2, (T)0.3, &v, NULL) == 0); \
    CHECK(FN(kron_factor, S)(&v, &local, NULL) == 2); \
}

PRECISION(double, , 1e-12)
PRECISION(float, _f32, 1e-5)

int main(void)
{
    static const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    rm_unitary_check_precision();
    rm_unitary_check_precision_f32();
    CHECK(sizeof(rm_unitary_chamber_move) == 12);
    CHECK(offsetof(rm_unitary_chamber_move, b) == 8);
    CHECK(RM_UNITARY_MAX_MOVES == 10 && RM_UNITARY_MAX_DIM == 16);
    CHECK(RM_UNITARY_MOVE_NONE == 0 && RM_UNITARY_MOVE_SHIFT == 1 && RM_UNITARY_MOVE_SWAP == 2 && RM_UNITARY_MOVE_FLIP == 3);
    CHECK(rm_unitary_error_kind(257) == 1);
    CHECK(strcmp(rm_unitary_error_kind_name(257), "invalid_input") == 0);
    for (int32_t i = 0; i <= 5; ++i) { CHECK(strcmp(rm_unitary_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_unitary_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_unitary_version()) > 0);
    (void)printf("%u checks\n", checks);
    return failed;
}
