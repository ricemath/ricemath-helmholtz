/* Measured calls: a plain call and the same call with uncertainty, and the handling of note. */
#include <stdio.h>
#include "ricemath_helmholtz_uncertain.h"

/* Returns 0 when the output is valid (a warning is still valid), 1 when unavailable, -1 on error. */
static int show(const char *label, int32_t code, const rm_measured_out *out) {
    if (code != 0) {
        printf("%s error status=%d\n", label, (int)code);
        return -1;
    }
    if ((out->note & 255) == RM_HELMHOLTZ_NOTE_UNAVAILABLE) {
        printf("%s unavailable: %s\n", label, rm_helmholtz_note_text(out->note));
        return 1;
    }
    if (out->note != 0) {
        printf("%s value=%.9g std_dev=%.3g warning: %s\n", label, out->value, out->std_dev,
               rm_helmholtz_note_text(out->note));
    } else {
        printf("%s value=%.9g std_dev=%.3g\n", label, out->value, out->std_dev);
    }
    return 0;
}

int main(void) {
    double plain = 0.0;
    rm_measured_out out = {0.0, 0.0, 0};
    rm_helmholtz_error_detail detail;
    int32_t code = rm_helmholtz_water_viscosity(450.0, 800.0, &plain, &detail);
    printf("plain viscosity=%.9g\n", plain);
    if (code != 0) {
        return 1;
    }
    rm_measured t = {450.0, 0.5};
    rm_measured rho = {800.0, 4.0};
    code = rm_helmholtz_water_viscosity_u(t, rho, &out, &detail);
    if (show("measured viscosity", code, &out) < 0) {
        return 1;
    }
    /* Exact inputs: std_dev is zero. */
    rm_measured te = {450.0, 0.0};
    rm_measured rhoe = {800.0, 0.0};
    code = rm_helmholtz_water_viscosity_u(te, rhoe, &out, &detail);
    if (show("exact viscosity", code, &out) < 0) {
        return 1;
    }
    /* A temperature near the end of the range: the status is 0 and the note is a warning. */
    rm_measured edge = {251.165, 0.5};
    code = rm_helmholtz_melting_pressure_u(1, edge, &out, &detail);
    if (show("melting near limit", code, &out) < 0) {
        return 1;
    }
    /* A bad std_dev is an error: status 7 plus 256 times the input position, output unchanged. */
    rm_measured bad = {450.0, -1.0};
    code = rm_helmholtz_water_viscosity_u(bad, rho, &out, &detail);
    show("bad std_dev", code, &out);
    return (code & 255) == RM_HELMHOLTZ_BAD_STD_DEV ? 0 : 1;
}
