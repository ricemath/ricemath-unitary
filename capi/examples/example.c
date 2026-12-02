/* C99 example; the gate compares its output with docs/c-api.md. */
#include "ricemath_unitary.h"
#include <stdio.h>

int main(void) {
    rm_unitary_mat2 x;
    rm_unitary_mat2 y;
    rm_unitary_mat4 gate;
    rm_unitary_mat4_f32 gate32;
    rm_unitary_kak_decomposition kak;
    rm_unitary_complex u[4];
    rm_unitary_complex v[4];
    rm_unitary_error_detail detail;
    double c[3] = {0};
    double fidelity;
    float c32[3] = {0};
    int32_t code;
    if (rm_unitary_rx(0.5, &x, NULL) || rm_unitary_ry(0.5, &y, NULL) ||
        rm_unitary_canonical_gate(0.1, 0.2, 0.3, &gate, NULL) ||
        rm_unitary_weyl_coordinates(&gate, c, NULL) ||
        rm_unitary_kak_decompose(&gate, &kak, NULL) ||
        rm_unitary_canonical_gate_f32(0.1f, 0.2f, 0.3f, &gate32, NULL) ||
        rm_unitary_weyl_coordinates_f32(&gate32, c32, NULL)) { return 1; }
    for (size_t i = 0; i < 4; ++i) {
        u[i] = x.m[i / 2][i % 2];
        v[i] = y.m[i / 2][i % 2];
    }
    if (rm_unitary_process_fidelity(2, u, 4, v, 4, &fidelity, NULL)) { return 1; }
    (void)printf("rx: %.17g %.17g %.17g %.17g\n",
                 x.m[0][0].re, x.m[0][0].im, x.m[0][1].re, x.m[0][1].im);
    (void)printf("weyl: %.17g %.17g %.17g\n", c[0], c[1], c[2]);
    (void)printf("kak: %.17g %.17g %.17g %.17g\n",
                 kak.phase, kak.c[0], kak.c[1], kak.c[2]);
    (void)printf("process fidelity: %.17g\n", fidelity);
    (void)printf("weyl f32: %.9g %.9g %.9g\n",
                 (double)c32[0], (double)c32[1], (double)c32[2]);
    code = rm_unitary_process_fidelity(17, u, 4, v, 4, &fidelity, &detail);
    (void)printf("error: %d %d %d %s %s %s\n", (int)code,
                 (int)rm_unitary_error_kind(code), (int)(code >> 8),
                 rm_unitary_error_kind_name(code), detail.field, detail.reason);
    return 0;
}
