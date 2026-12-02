#include "ricemath_helmholtz.h"
#include <inttypes.h>
#include <stdio.h>

/* Made-up fluid 1 from tests/fixtures/cases.tsv; no real-fluid data. */
static const rm_helmholtz_ideal_power ideal_power[1] = {{0, 0}};
static const rm_helmholtz_planck_einstein planck[] = {
    {1.2000000476837158, 1.7999999523162842},
    {0.6000000238418579, 4.699999809265137}
};
static const rm_helmholtz_power_term power[] = {
    {0.3499999940395355, 1, 0.25, 0, 0.0},
    {-1.7300000190734863, 1, 1.5, 0, 0.0},
    {0.47999998927116394, 2, 1.0, 0, 0.0},
    {-0.09929999709129333, 3, 0.0, 0, 0.0},
    {0.0010000000474974513, 8, 0.0, 0, 0.0},
    {-0.03999999910593033, 2, 2.0, 1, 1.0},
    {0.014999999664723873, 3, 3.0, 2, 1.0},
    {-0.0020000000949949026, 1, 4.0, 3, 1.2999999523162842}
};
static const rm_helmholtz_fluid fluid = {
    400.0, 5000.0, 8.314462661743164, 0.05000000074505806, 404.45330810546875, 5036424.5, 5178.60400390625, 30000.0,
    {-3.0,4.5,2.5, ideal_power, 0, planck, 2},
    {power, sizeof(power) / sizeof(power[0]), NULL, 0, NULL, 0}
};

int main(void) {
    rm_helmholtz_state_values state = {0};
    rm_helmholtz_saturation_values sat = {0};
    rm_helmholtz_flash_values flash = {0};
    rm_helmholtz_error_detail detail = {0};
    double rho = 0;
    double b = 0;
    int32_t code;
    if (rm_helmholtz_state(&fluid, 202.22665405273438,
            0.5178604125976562, &state, NULL) != 0) {
        return 1;
    }
    printf("state p=%.15g h=%.15g s=%.15g cp=%.15g w=%.15g\n",
        state.p, state.h, state.s, state.cp, state.w);
    if (rm_helmholtz_density_pt(&fluid, 156325.375, 283.1173095703125,
            RM_HELMHOLTZ_PHASE_VAPOR, &rho, NULL) != 0) {
        return 1;
    }
    printf("density vapor=%.15g\n", rho);
    if (rm_helmholtz_density_pt(&fluid, 156325.375, 283.1173095703125,
            RM_HELMHOLTZ_PHASE_LIQUID, &rho, NULL) != 0) {
        return 1;
    }
    printf("density liquid=%.15g\n", rho);
    if (rm_helmholtz_saturation_t(&fluid, 202.22665405273438,
            10859.751953125, 12.384559631347656, &sat, NULL) != 0) {
        return 1;
    }
    printf("saturation p=%.15g rho_l=%.15g rho_v=%.15g iterations=%" PRIu32 "\n",
        sat.p, sat.rho_l, sat.rho_v, sat.iterations);
    if (rm_helmholtz_flash_pt(&fluid, 260542.28125, 283.1173095703125,
            &flash, NULL) != 0) {
        return 1;
    }
    printf("flash phase=%" PRId32 " rho=%.15g\n", flash.phase, flash.rho);
    if (rm_helmholtz_virial_b(&fluid, 200, &b, NULL) != 0) {
        return 1;
    }
    printf("virial_b=%.15g\n", b);
    code = rm_helmholtz_state(&fluid, 202.22665405273438, -1, &state, &detail);
    printf("error code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
        " field=%s reason=%s\n", code, rm_helmholtz_error_kind(code),
        rm_helmholtz_error_kind_name(code), code / 256 - 1, detail.field, detail.reason);
    return 0;
}
