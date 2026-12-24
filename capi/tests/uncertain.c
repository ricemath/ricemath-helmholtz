/* Given the optional header and a second header with the same guarded types, when this C99 program
 * includes them in either order (see uncertain_order.c), then the layouts are the frozen ones and
 * a propagate call works. Exit code 0 is success. */
#include "ricemath_helmholtz_uncertain.h"
#include "other_measured.h"
#include <stddef.h>
#include <stdint.h>

typedef char size_measured[sizeof(rm_measured) == 16 ? 1 : -1];
typedef char size_out[sizeof(rm_measured_out) == 24 ? 1 : -1];
typedef char size_f32[sizeof(rm_measured_f32) == 8 ? 1 : -1];
typedef char size_out_f32[sizeof(rm_measured_out_f32) == 12 ? 1 : -1];
typedef char off_std[offsetof(rm_measured, std_dev) == 8 ? 1 : -1];
typedef char off_note[offsetof(rm_measured_out, note) == 16 ? 1 : -1];
typedef char off_std_f32[offsetof(rm_measured_f32, std_dev) == 4 ? 1 : -1];
typedef char off_note_f32[offsetof(rm_measured_out_f32, note) == 8 ? 1 : -1];

int main(void)
{
    const rm_helmholtz_ancillary_term terms[1] = {{-4.0, 1.5}};
    const double t = 200.0;
    const double u = 0.5;
    const double bad = -1.0;
    double grad = -7.0;
    rm_measured_out out = {-1.0, -2.0, -3};
    int32_t code = rm_helmholtz_ancillary_pressure_propagate(terms, 1, 250.0, 2.0e6, &t, &u, NULL, &out, &grad, NULL);
    if (code != 0 || out.note != 0 || !(out.std_dev > 0.0) || !(grad != -7.0)) {
        return 1;
    }
    out.value = -1.0;
    out.std_dev = -2.0;
    out.note = -3;
    code = rm_helmholtz_ancillary_pressure_propagate(terms, 1, 250.0, 2.0e6, &t, &bad, NULL, &out, NULL, NULL);
    if (code != RM_HELMHOLTZ_BAD_STD_DEV + 256 || out.note != -3 || out.value != -1.0) {
        return 2;
    }
    if (rm_helmholtz_note_text(0) == NULL || rm_helmholtz_note_text(1 + 256) == NULL) {
        return 3;
    }
    return 0;
}
