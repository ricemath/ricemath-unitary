/* C99 ABI smoke checks for both floating-point precisions. */
#include "ricemath_unitary.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
static unsigned checks;
static int failed;
static void check(int ok, const char *name) {
    ++checks;
    if (!ok) { (void)printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define TYPE(name, suffix) rm_unitary_##name##suffix
#define IDENTITY(matrix, flat, N, T) for (size_t k = 0; k < (size_t)(N) * (N); ++k) { \
    CHECK((matrix).m[k / (N)][k % (N)].re == (T)(k / (N) == k % (N)) && (matrix).m[k / (N)][k % (N)].im == (T)0); \
    (flat)[k] = (matrix).m[k / (N)][k % (N)]; \
}
/* Compare bytes deliberately: these checks cover output preservation and clearing. */
static void same_bytes(const void *actual, const void *expected, size_t size) {
    CHECK(memcmp(actual, expected, size) == 0);
}
#define SUCCESS(call) ((void)memset(&d, 0x5a, sizeof(d)), CHECK((call) == 0), same_bytes(&d, &zero, sizeof(d)))
#define FINITE_MATRIX(matrix, N, S) TYPE(finite##N, S)(&(matrix))
#define FINITE_ARRAY(values, N, S) TYPE(finite_array, S)((values), (N))
#define FINITE_ANGLES(angles, S) TYPE(finite_angles, S)(&(angles))
#define PRECISION(T, S, tolerance) static void TYPE(check_precision, S)(void) { \
    const size_t n = sizeof(T); \
    TYPE(mat2, S) u = {0}; \
    TYPE(mat4, S) v = {0}; \
    TYPE(complex, S) z = {0}; \
    TYPE(local_factors, S) local = {0}; \
    TYPE(complex, S) flat2[4] = {{0}}; \
    TYPE(complex, S) flat4[16] = {{0}}; \
    T out = (T)7; \
    CHECK(sizeof(TYPE(complex, S)) == 2 * n && offsetof(TYPE(complex, S), re) == 0 && offsetof(TYPE(complex, S), im) == n && sizeof(TYPE(mat2, S)) == 8 * n && sizeof(TYPE(mat4, S)) == 32 * n); \
    CHECK(offsetof(TYPE(mat2, S), m[1][0]) == 4 * n && offsetof(TYPE(mat4, S), m[1][0]) == 8 * n && sizeof(TYPE(euler_angles, S)) == 4 * n && offsetof(TYPE(euler_angles, S), phase) == 3 * n); \
    CHECK(sizeof(TYPE(symmetric_eigen, S)) == 20 * n && offsetof(TYPE(symmetric_eigen, S), o) == 4 * n && sizeof(TYPE(chamber_reduction, S)) == (n == 8 ? 208 : 164)); \
    CHECK(offsetof(TYPE(chamber_reduction, S), theta) == 0 && offsetof(TYPE(chamber_reduction, S), raw) == 4 * n && offsetof(TYPE(chamber_reduction, S), c) == 7 * n); \
    CHECK(offsetof(TYPE(chamber_reduction, S), moves) == 10 * n && offsetof(TYPE(chamber_reduction, S), count) == 10 * n + 120 && sizeof(((TYPE(chamber_reduction, S) *)0)->count) == sizeof(uint32_t)); \
    CHECK(sizeof(TYPE(local_factors, S)) == 17 * n && offsetof(TYPE(local_factors, S), phase) == 0 && offsetof(TYPE(local_factors, S), a) == n && offsetof(TYPE(local_factors, S), b) == 9 * n); \
    CHECK(sizeof(TYPE(kak_decomposition, S)) == 36 * n && offsetof(TYPE(kak_decomposition, S), phase) == 0 && offsetof(TYPE(kak_decomposition, S), a0) == n); \
    CHECK(offsetof(TYPE(kak_decomposition, S), a1) == 9 * n && offsetof(TYPE(kak_decomposition, S), c) == 17 * n && offsetof(TYPE(kak_decomposition, S), b0) == 20 * n && offsetof(TYPE(kak_decomposition, S), b1) == 28 * n); \
    CHECK(TYPE(rx, S)((T)0, &u, NULL) == 0); \
    IDENTITY(u, flat2, 2, T) \
    CHECK(TYPE(kron, S)(&u, &u, &v, NULL) == 0); \
    IDENTITY(v, flat4, 4, T) \
    CHECK(TYPE(unitarity_defect, S)(2, flat2, 4, &out, NULL) == 0 && out == (T)0); \
    CHECK(TYPE(trace_overlap, S)(4, flat4, 16, flat4, 16, &z, NULL) == 0); \
    CHECK(z.re == (T)4 && z.im == (T)0); \
    CHECK(TYPE(process_fidelity, S)(4, flat4, 16, flat4, 16, &out, NULL) == 0); \
    CHECK(fabs((double)out - 1.0) <= (tolerance)); \
    u.m[0][0].re = (T)7; \
    CHECK(TYPE(rx, S)((T)NAN, &u, NULL) == 257 && u.m[0][0].re == (T)7); \
    CHECK(TYPE(rx, S)((T)0, NULL, NULL) == 515); \
    CHECK(TYPE(process_fidelity, S)(17, flat4, 16, flat4, 16, &out, NULL) == 257); \
    CHECK(TYPE(process_fidelity, S)(4, flat4, 16, NULL, 0, &out, NULL) == 1027); \
    CHECK(TYPE(canonical_gate, S)((T)0.1, (T)0.2, (T)0.3, &v, NULL) == 0); \
    CHECK(TYPE(kron_factor, S)(&v, &local, NULL) == 2); \
}
PRECISION(double, , 1e-12)
PRECISION(float, _f32, 1e-5)
#define DETAIL_PRECISION(T, S) \
static void TYPE(finite2, S)(const TYPE(mat2, S) *matrix) { \
    for (size_t row = 0; row < 2; ++row) { \
        for (size_t col = 0; col < 2; ++col) { \
            CHECK(isfinite((double)matrix->m[row][col].re) && isfinite((double)matrix->m[row][col].im)); \
        } \
    } \
} \
static void TYPE(finite4, S)(const TYPE(mat4, S) *matrix) { \
    for (size_t row = 0; row < 4; ++row) { \
        for (size_t col = 0; col < 4; ++col) { \
            CHECK(isfinite((double)matrix->m[row][col].re) && isfinite((double)matrix->m[row][col].im)); \
        } \
    } \
} \
static void TYPE(finite_array, S)(const T *values, size_t count) { \
    for (size_t i = 0; i < count; ++i) { CHECK(isfinite((double)values[i])); } \
} \
static void TYPE(finite_angles, S)(const TYPE(euler_angles, S) *angles) { \
    CHECK(isfinite((double)angles->theta) && isfinite((double)angles->phi) && isfinite((double)angles->lambda) && isfinite((double)angles->phase)); \
} \
static void TYPE(check_details, S)(void) { \
    TYPE(mat2, S) u = {0}; \
    TYPE(mat4, S) v = {0}; \
    TYPE(local_factors, S) local = {0}; \
    TYPE(complex, S) flat2[4] = {{(T)1, (T)0}, {(T)0, (T)0}, {(T)0, (T)0}, {(T)1, (T)0}}; \
    TYPE(complex, S) z = {0}; \
    T out = (T)7; \
    u.m[0][0].re = (T)7; \
    rm_unitary_error_detail d; \
    rm_unitary_error_detail zero; \
    TYPE(mat2, S) marker = u; \
    TYPE(mat4, S) magic = {0}; \
    TYPE(mat4, S) restored = {0}; \
    TYPE(euler_angles, S) angles = {0}; \
    TYPE(symmetric_eigen, S) eigen = {0}; \
    TYPE(chamber_reduction, S) chamber = {0}; \
    TYPE(kak_decomposition, S) kak = {0}; \
    T coordinates[3] = {0}; \
    T invariants[3] = {0}; \
    (void)memset(&zero, 0, sizeof(zero)); \
    (void)memset(&d, 0x5a, sizeof(d)); \
    CHECK(TYPE(rx, S)((T)NAN, &u, &d) == 257); \
    CHECK(d.code == 257 && d.set == 0 && strcmp(d.field, "theta") == 0 && strcmp(d.reason, "must be finite") == 0); \
    same_bytes(&u, &marker, sizeof(u)); \
    CHECK(TYPE(rx, S)((T)0.5, &u, &d) == 0); \
    same_bytes(&d, &zero, sizeof(d)); \
    FINITE_MATRIX(u, 2, S); \
    (void)memset(&d, 0x5a, sizeof(d)); \
    CHECK(TYPE(process_fidelity, S)(2, flat2, 4, NULL, 0, &out, &d) == 1027); \
    CHECK(d.code == 1027 && d.set == 0 && strcmp(d.field, "v") == 0 && strcmp(d.reason, "the pointer is null") == 0); \
    SUCCESS(TYPE(canonical_gate, S)((T)0.1, (T)0.2, (T)0.3, &v, &d)); FINITE_MATRIX(v, 4, S); \
    (void)memset(&d, 0x5a, sizeof(d)); \
    CHECK(TYPE(kron_factor, S)(&v, &local, &d) == 2); \
    CHECK(d.code == 2 && d.set == 0 && strcmp(d.field, "") == 0 && strcmp(d.reason, "not a product of one-qubit operators") == 0); \
    SUCCESS(TYPE(rx, S)((T)0.5, &u, &d)); FINITE_MATRIX(u, 2, S); \
    SUCCESS(TYPE(ry, S)((T)0.5, &u, &d)); FINITE_MATRIX(u, 2, S); \
    SUCCESS(TYPE(rz, S)((T)0.5, &u, &d)); FINITE_MATRIX(u, 2, S); \
    SUCCESS(TYPE(u3, S)((T)0.1, (T)0.2, (T)0.3, &u, &d)); FINITE_MATRIX(u, 2, S); \
    SUCCESS(TYPE(zyz_angles, S)(&u, &angles, &d)); FINITE_ANGLES(angles, S); \
    SUCCESS(TYPE(u3_angles, S)(&u, &angles, &d)); FINITE_ANGLES(angles, S); \
    SUCCESS(TYPE(zxz_angles, S)(&u, &angles, &d)); FINITE_ANGLES(angles, S); \
    SUCCESS(TYPE(kron, S)(&u, &u, &v, &d)); FINITE_MATRIX(v, 4, S); \
    SUCCESS(TYPE(kron_factor, S)(&v, &local, &d)); \
    CHECK(isfinite((double)local.phase)); FINITE_MATRIX(local.a, 2, S); FINITE_MATRIX(local.b, 2, S); \
    SUCCESS(TYPE(canonical_gate, S)((T)0.1, (T)0.2, (T)0.3, &v, &d)); FINITE_MATRIX(v, 4, S); \
    SUCCESS(TYPE(special_unitary, S)(&v, &restored, &out, &d)); \
    FINITE_MATRIX(restored, 4, S); CHECK(isfinite((double)out)); \
    SUCCESS(TYPE(magic_basis, S)(&v, &magic, &d)); FINITE_MATRIX(magic, 4, S); \
    SUCCESS(TYPE(from_magic_basis, S)(&magic, &restored, &d)); FINITE_MATRIX(restored, 4, S); \
    SUCCESS(TYPE(symmetric_unitary_eigen, S)(&v, &eigen, &d)); FINITE_ARRAY(eigen.phases, 4, S); \
    for (size_t row = 0; row < 4; ++row) { FINITE_ARRAY(eigen.o[row], 4, S); } \
    SUCCESS(TYPE(weyl_chamber, S)(eigen.phases, &chamber, &d)); \
    FINITE_ARRAY(chamber.theta, 4, S); FINITE_ARRAY(chamber.raw, 3, S); FINITE_ARRAY(chamber.c, 3, S); \
    CHECK(chamber.count <= RM_UNITARY_MAX_MOVES); \
    SUCCESS(TYPE(weyl_coordinates, S)(&v, coordinates, &d)); FINITE_ARRAY(coordinates, 3, S); \
    SUCCESS(TYPE(makhlin_invariants, S)(&v, invariants, &d)); FINITE_ARRAY(invariants, 3, S); \
    SUCCESS(TYPE(makhlin_from_weyl, S)(coordinates, invariants, &d)); FINITE_ARRAY(invariants, 3, S); \
    SUCCESS(TYPE(kak_decompose, S)(&v, &kak, &d)); CHECK(isfinite((double)kak.phase)); \
    FINITE_ARRAY(kak.c, 3, S); FINITE_MATRIX(kak.a0, 2, S); FINITE_MATRIX(kak.a1, 2, S); \
    FINITE_MATRIX(kak.b0, 2, S); FINITE_MATRIX(kak.b1, 2, S); \
    SUCCESS(TYPE(unitarity_defect, S)(2, flat2, 4, &out, &d)); CHECK(isfinite((double)out)); \
    SUCCESS(TYPE(trace_overlap, S)(2, flat2, 4, flat2, 4, &z, &d)); \
    CHECK(isfinite((double)z.re) && isfinite((double)z.im)); \
    SUCCESS(TYPE(process_fidelity, S)(2, flat2, 4, flat2, 4, &out, &d)); CHECK(isfinite((double)out)); \
    SUCCESS(TYPE(average_gate_fidelity, S)(2, flat2, 4, flat2, 4, &out, &d)); CHECK(isfinite((double)out)); \
    SUCCESS(TYPE(average_gate_infidelity, S)(2, flat2, 4, flat2, 4, &out, &d)); CHECK(isfinite((double)out)); \
    SUCCESS(TYPE(frobenius_distance, S)(2, flat2, 4, flat2, 4, &out, &d)); CHECK(isfinite((double)out)); \
    SUCCESS(TYPE(phase_invariant_distance, S)(2, flat2, 4, flat2, 4, &out, &d)); CHECK(isfinite((double)out)); \
}
DETAIL_PRECISION(double, )
DETAIL_PRECISION(float, _f32)
#define ADDITIONAL_PRECISION(T, S) \
static void TYPE(check_additional, S)(void) { \
    TYPE(mat2, S) u = {0}; \
    TYPE(mat4, S) v = {0}; \
    TYPE(mat4, S) restored = {0}; \
    TYPE(euler_angles, S) angles = {0}; \
    T coordinates[3] = {(T)0.1, (T)0.2, (T)0.3}; \
    T out = (T)0; \
    rm_unitary_error_detail d; \
    rm_unitary_error_detail zero; \
    (void)memset(&zero, 0, sizeof(zero)); \
    SUCCESS(TYPE(rx, S)((T)0.5, &u, &d)); \
    SUCCESS(TYPE(canonical_gate, S)((T)0.1, (T)0.2, (T)0.3, &v, &d)); \
    T four[4] = {0}; \
    int32_t equivalent = 0; \
    SUCCESS(TYPE(xyx_angles, S)(&u, &angles, &d)); \
    SUCCESS(TYPE(xzx_angles, S)(&u, &angles, &d)); \
    SUCCESS(TYPE(yzy_angles, S)(&u, &angles, &d)); \
    SUCCESS(TYPE(zsx_angles, S)(&u, four, &d)); \
    SUCCESS(TYPE(psx_angles, S)(&u, four, &d)); \
    SUCCESS(TYPE(rxx, S)((T)0.2, &restored, &d)); \
    SUCCESS(TYPE(ryy, S)((T)0.2, &restored, &d)); \
    SUCCESS(TYPE(rzz, S)((T)0.2, &restored, &d)); \
    SUCCESS(TYPE(cphase, S)((T)0.2, &restored, &d)); \
    SUCCESS(TYPE(fsim, S)((T)0.2, (T)0.3, &restored, &d)); \
    SUCCESS(TYPE(controlled, S)(&u, &restored, &d)); \
    SUCCESS(TYPE(entangling_power_from_weyl, S)(coordinates, &out, &d)); \
    SUCCESS(TYPE(entangling_power, S)(&v, &out, &d)); \
    SUCCESS(TYPE(locally_equivalent, S)(&v, &v, (T)0.001, &equivalent, &d)); \
    SUCCESS(TYPE(operator_schmidt_from_weyl, S)(coordinates, four, &d)); \
    SUCCESS(TYPE(operator_entanglement_from_weyl, S)(coordinates, &out, &d)); \
    SUCCESS(TYPE(operator_entanglement, S)(&v, &out, &d)); \
    TYPE(complex, S) overlap = {0}; \
    uint32_t count = 0; \
    SUCCESS(TYPE(diamond_distance_from_phases, S)(coordinates, 3, &out, &d)); \
    SUCCESS(TYPE(diamond_distance_one_qubit, S)(&u, &u, &out, &d)); \
    SUCCESS(TYPE(canonical_overlap, S)(coordinates, coordinates, &overlap, &d)); \
    SUCCESS(TYPE(canonical_process_fidelity, S)(coordinates, coordinates, &out, &d)); \
    SUCCESS(TYPE(canonical_average_gate_infidelity, S)(coordinates, coordinates, &out, &d)); \
    SUCCESS(TYPE(three_cnot_angles, S)(coordinates, four, &d)); \
    SUCCESS(TYPE(three_cnot_circuit, S)(four, &restored, &d)); \
    SUCCESS(TYPE(synthesize, S)(&v, &restored, &d)); \
    SUCCESS(TYPE(mirror_weyl_coordinates, S)(&v, coordinates, &d)); \
    SUCCESS(TYPE(mirror_from_weyl, S)(coordinates, coordinates, &d)); \
    SUCCESS(TYPE(cnot_count_from_weyl, S)(coordinates, (T)0.001, &count, &d)); \
    SUCCESS(TYPE(cnot_count, S)(&v, (T)0.001, &count, &d)); \
    SUCCESS(TYPE(is_perfect_entangler, S)(coordinates, &equivalent, &d)); \
}
ADDITIONAL_PRECISION(double, )
ADDITIONAL_PRECISION(float, _f32)
int main(void) {
    rm_unitary_check_additional();
    rm_unitary_check_additional_f32();
    static const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    CHECK(sizeof(rm_unitary_error_detail) == 208);
    CHECK(offsetof(rm_unitary_error_detail, code) == 0);
    CHECK(offsetof(rm_unitary_error_detail, set) == 4);
    CHECK(offsetof(rm_unitary_error_detail, expected) == 8);
    CHECK(offsetof(rm_unitary_error_detail, found) == 16);
    CHECK(offsetof(rm_unitary_error_detail, index) == 24);
    CHECK(offsetof(rm_unitary_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_unitary_error_detail, found_value) == 40);
    CHECK(offsetof(rm_unitary_error_detail, field) == 48);
    CHECK(offsetof(rm_unitary_error_detail, reason) == 80);
    CHECK(RM_UNITARY_DETAIL_EXPECTED == 1 && RM_UNITARY_DETAIL_FOUND == 2 && RM_UNITARY_DETAIL_INDEX == 4 && RM_UNITARY_DETAIL_EXPECTED_VALUE == 8 && RM_UNITARY_DETAIL_FOUND_VALUE == 16);
    rm_unitary_check_precision();
    rm_unitary_check_precision_f32();
    rm_unitary_check_details();
    rm_unitary_check_details_f32();
    CHECK(sizeof(rm_unitary_chamber_move) == 12 && offsetof(rm_unitary_chamber_move, b) == 8);
    CHECK(RM_UNITARY_MAX_MOVES == 10 && RM_UNITARY_MAX_DIM == 16 && RM_UNITARY_MOVE_NONE == 0 && RM_UNITARY_MOVE_SHIFT == 1 && RM_UNITARY_MOVE_SWAP == 2 && RM_UNITARY_MOVE_FLIP == 3);
    CHECK(rm_unitary_error_kind(257) == 1 && strcmp(rm_unitary_error_kind_name(257), "invalid_input") == 0);
    for (int32_t i = 0; i <= 5; ++i) { CHECK(strcmp(rm_unitary_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_unitary_error_kind_name(99), "unknown") == 0 && strlen(rm_unitary_version()) > 0);
    (void)printf("%u checks\n", checks);
    return failed;
}
