/* Native results for Java mixture calls; caller inputs are made up. */
#include "ricemath_helmholtz.h"
#include <stdio.h>
#ifdef F32
#define TYPE(name) rm_helmholtz_##name##_f32
#define FUNC(name) rm_helmholtz_##name##_f32
#define REAL float
#else
#define TYPE(name) rm_helmholtz_##name
#define FUNC(name) rm_helmholtz_##name
#define REAL double
#endif
static void scalar(REAL x) { printf(" %a", (double)x); }
static void derivs(TYPE(derivs) d) {
    scalar(d.a); scalar(d.a_d); scalar(d.a_t); scalar(d.a_dd); scalar(d.a_dt); scalar(d.a_tt);
}
int main(void) {
    const REAL x[] = {0.25, 0.75};
    const TYPE(pure_critical) pure[] = {{200, 8000}, {300, 5000}};
    const TYPE(gerg_pair) g[] = {{1.25, 0.875, 0.75, 1.125}};
    const TYPE(lj_pair) l[] = {{-12.5, 0.000015}};
    const TYPE(power_term) power[] = {{-0.5, 1, 1.25, 0, 0}};
    const TYPE(gerg_term) gerg[] = {{0.25, 2, 0.5, 1, 0.5, 0.5, 0.5}};
    const TYPE(departure_pair) pairs[] = {{0.75, power, 1, gerg, 1}};
    const TYPE(ideal) ideal = {1, -2, 2.5, NULL, 0, NULL, 0};
    const TYPE(residual) residual = {power, 1, NULL, 0, NULL, 0};
    const TYPE(component) components[] = {{pure[0], ideal, residual}, {pure[1], ideal, residual}};
    const TYPE(reducing) reducing = {275, 5500};
    TYPE(reducing) out;
    TYPE(derivs) d;
    TYPE(mixture_values) mix;
    REAL a[2], b[2];
    rm_helmholtz_error_detail detail;
    if (FUNC(reducing_gerg)(x, pure, 2, g, 1, a, b, &out, &detail)) return 1;
    printf("reducingGerg"); scalar(out.t_r); scalar(out.rho_r); scalar(a[0]); scalar(a[1]); scalar(b[0]); scalar(b[1]); puts("");
    if (FUNC(reducing_lj)(x, pure, 2, l, 1, a, b, &out, &detail)) return 1;
    printf("reducingLj"); scalar(out.t_r); scalar(out.rho_r); scalar(a[0]); scalar(a[1]); scalar(b[0]); scalar(b[1]); puts("");
    if (FUNC(departure)(x, 2, pairs, 1, 0.5, 1.25, a, &d, &detail)) return 1;
    printf("departure"); derivs(d); scalar(a[0]); scalar(a[1]); puts("");
    if (FUNC(mixture_alpha)(x, components, 2, &reducing, 0.5, 1.25, a, b, &mix, &detail)) return 1;
    printf("mixtureAlpha"); derivs(mix.ideal); derivs(mix.residual); scalar(a[0]); scalar(a[1]); scalar(b[0]); scalar(b[1]); puts("");
    if (FUNC(mixture_alpha_departure)(x, components, 2, &reducing, 0.5, 1.25, a, b, &mix, pairs, 1, &detail)) return 1;
    printf("mixtureAlphaDeparture"); derivs(mix.ideal); derivs(mix.residual); scalar(a[0]); scalar(a[1]); scalar(b[0]); scalar(b[1]); puts("");
    return 0;
}
