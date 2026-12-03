#include "ricemath_helmholtz.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static unsigned checks = 0;
static int failed = 0;
static size_t layout_size(size_t width, size_t wide, size_t narrow) { return width == 8 ? wide : narrow; }
static void check(int good, const char *name) {
    ++checks;
    if (!good) { printf("FAIL: %s\n", name); failed = 1; }
}
#define JOIN(a,b) a##b
#define F(n,s) JOIN(rm_helmholtz_##n,s)
#define CHECK(x) check((x), #x)
#define LAYOUT(n,s,z,f,o) CHECK(sizeof(F(n,s)) == (z)); CHECK(offsetof(F(n,s), f) == (o))
#define DERIV(d) (isfinite((d).a) && isfinite((d).a_d) && isfinite((d).a_t) && isfinite((d).a_dd) && isfinite((d).a_dt) && isfinite((d).a_tt))
#define STATE(v) (isfinite((v).p) && isfinite((v).z) && isfinite((v).u) && isfinite((v).h) && isfinite((v).s) && isfinite((v).a) && isfinite((v).g) && isfinite((v).cv) && isfinite((v).cp) && isfinite((v).w) && isfinite((v).dp_drho) && isfinite((v).dp_dt) && isfinite((v).ln_phi))
/* Seven model layouts, with pointer or u32 fields, on hosts with 8-byte pointers. */
#define RUN(S,T,E) \
static void JOIN(layout,S)(void) { \
    if (sizeof(void *) == 8) { \
        LAYOUT(power_term,S,layout_size(sizeof(T),40,20),d,sizeof(T)); CHECK(sizeof(((F(power_term,S) *)0)->d) == sizeof(uint32_t)); \
        CHECK(offsetof(F(power_term,S), t) == (layout_size(sizeof(T),16,8))); \
        CHECK(offsetof(F(power_term,S), l) == (layout_size(sizeof(T),24,12))); \
        CHECK(offsetof(F(power_term,S), gamma) == (layout_size(sizeof(T),32,16))); \
        LAYOUT(gauss_term,S,layout_size(sizeof(T),56,28),d,sizeof(T)); \
        CHECK(offsetof(F(gauss_term,S), t) == 2*sizeof(T)); CHECK(offsetof(F(gauss_term,S), epsilon) == 6*sizeof(T)); \
        LAYOUT(ideal,S,layout_size(sizeof(T),56,48),power,layout_size(sizeof(T),24,16)); \
        CHECK(offsetof(F(ideal,S), planck) == (layout_size(sizeof(T),40,32))); \
        LAYOUT(residual,S,48,gauss,16); CHECK(offsetof(F(residual,S), nonanalytic) == 32); \
        LAYOUT(fluid,S,layout_size(sizeof(T),168,128),ideal,8*sizeof(T)); \
        CHECK(offsetof(F(fluid,S), residual) == (layout_size(sizeof(T),120,80))); \
        LAYOUT(saturation_values,S,layout_size(sizeof(T),32,16),iterations,3*sizeof(T)); \
        LAYOUT(saturation_p_values,S,layout_size(sizeof(T),32,16),iterations,3*sizeof(T)); \
    } \
} \
static int JOIN(deriv_finite,S)(F(derivs,S) d) { return DERIV(d); } \
static int JOIN(state_finite,S)(F(state_values,S) v) { return STATE(v); } \
static void JOIN(run,S)(void) { \
    static const F(power_term,S) power[] = {{(T)0.3499999940395355, 1, (T)0.25, 0, (T)0.0}, {(T)-1.7300000190734863, 1, (T)1.5, 0, (T)0.0}, {(T)0.47999998927116394, 2, (T)1.0, 0, (T)0.0}, {(T)-0.09929999709129333, 3, (T)0.0, 0, (T)0.0}, {(T)0.0010000000474974513, 8, (T)0.0, 0, (T)0.0}, {(T)-0.03999999910593033, 2, (T)2.0, 1, (T)1.0}, {(T)0.014999999664723873, 3, (T)3.0, 2, (T)1.0}, {(T)-0.0020000000949949026, 1, (T)4.0, 3, (T)1.2999999523162842}}; \
    const F(gauss_term,S) gauss[] = {{(T)0.05000000074505806, 1, (T)1.0, (T)20.0, (T)150.0, (T)1.2000000476837158, (T)1.0}, {(T)-0.019999999552965164, 2, (T)2.5, (T)1.0, (T)1.5, (T)1.100000023841858, (T)0.800000011920929}}; \
    const F(nonanalytic_term,S) non[] = {{(T)-0.009999999776482582, (T)3.5, (T)0.8999999761581421, (T)0.30000001192092896, (T)0.30000001192092896, (T)0.20000000298023224, (T)30.0, (T)600.0}}; \
    const F(planck_einstein,S) planck[] = {{(T)1.2000000476837158, (T)1.7999999523162842}, {(T)0.6000000238418579, (T)4.699999809265137}}; \
    const F(ancillary_term,S) ap[] = {{(T)-6.0, (T)1.0}, {(T)1.5, (T)1.5}, {(T)-1.2000000476837158, (T)2.5}, {(T)-3.0, (T)5.0}}; \
    const F(ancillary_term,S) al[] = {{(T)1.7999999523162842, (T)0.3499999940395355}, {(T)0.800000011920929, (T)0.800000011920929}, {(T)-0.30000001192092896, (T)2.0}}; \
    const F(ancillary_term,S) av[] = {{(T)-2.5, (T)0.3799999952316284}, {(T)-6.0, (T)1.2000000476837158}, {(T)-15.0, (T)3.0}}; \
    const F(ideal,S) ideal = {(T)-3.0, (T)4.5, (T)2.5, NULL, 0, planck, 2}; \
    const F(ideal,S) simple = {(T)-3.0, (T)4.5, (T)2.5, NULL, 0, NULL, 0}; \
    const F(residual,S) empty = {NULL, 0, NULL, 0, NULL, 0}; \
    F(fluid,S) fluid = {(T)400.0, (T)5000.0, (T)8.314462661743164, (T)0.05000000074505806, (T)404.45330810546875, (T)5036424.5, (T)5178.60400390625, (T)30000.0, ideal, {power, sizeof(power)/sizeof(power[0]), NULL, 0, NULL, 0}}; \
    F(derivs,S) d = {0}; F(state_values,S) state = {0}; F(state_values,S) liquid = {0}; F(state_values,S) vapor = {0}; \
    F(saturation_values,S) sat = {0}; F(saturation_p_values,S) sp = {0}; F(flash_values,S) flash = {0}; T out = (T)0; \
    JOIN(layout,S)(); \
    { F(state_derived_values,S) value; CHECK(F(state_derived,S)(&fluid,(T)-1,(T)1,&value,NULL)==513); } \
    { F(vaporization_values,S) value; CHECK(F(vaporization,S)(&fluid,(T)-1,(T)2,(T)1,&value,NULL)==513); } \
    { F(saturation_slopes_values,S) value; CHECK(F(saturation_slopes,S)(&fluid,(T)-1,(T)2,(T)1,&value,NULL)==513); } \
    { F(px_flash,S) value; CHECK(F(flash_ph,S)(&fluid,(T)-1,(T)1,(T)1,(T)2,&value,NULL)==513); } \
    { F(px_flash,S) value; CHECK(F(flash_ps,S)(&fluid,(T)-1,(T)1,(T)1,(T)2,&value,NULL)==513); } \
    { F(quality_flash,S) value; CHECK(F(flash_tq,S)(&fluid,(T)-1,(T)0.5,(T)2,(T)1,&value,NULL)==513); } \
    { F(quality_flash,S) value; CHECK(F(flash_pq,S)(&fluid,(T)-1,(T)0.5,(T)1,(T)2,(T)1,&value,NULL)==513); } \
    { F(density_flash,S) value; CHECK(F(flash_trho,S)(&fluid,(T)-1,(T)1,(T)2,(T)1,&value,NULL)==513); } \
    { T value; CHECK(F(virial_b_dt,S)(&fluid,(T)-1,&value,NULL)==513); } \
    { T value; CHECK(F(joule_thomson_zero_density,S)(&fluid,(T)-1,&value,NULL)==513); } \
    { T value; CHECK(F(joule_thomson_inversion_zero_density,S)(&fluid,(T)-1,(T)2,&value,NULL)==513); } \
    CHECK(F(surface_tension,S)(ap,4,(T)400,(T)300,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(surface_tension_dt,S)(ap,4,(T)400,(T)300,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(ancillary_pressure_dt,S)(ap,4,(T)400,(T)4000000,(T)300,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(ancillary_liquid_density_dt,S)(al,3,(T)400,(T)5000,(T)300,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(ancillary_vapor_density_dt,S)(av,3,(T)400,(T)5000,(T)300,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(ancillary_temperature,S)(ap,4,(T)400,(T)4000000,(T)40,(T)100000,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(sinh_cosh_terms,S)(planck,2,planck,2,(T)1,&d,NULL)==0); \
    { const F(double_exp_term,S) term = {(T)0.5,1,(T)0.5,1,(T)1,1,(T)1}; CHECK(F(double_exp_terms,S)(&term,1,(T)0.5,(T)1,&d,NULL)==0); } \
    { F(spinodal,S) roots; CHECK(F(spinodal_densities,S)(&fluid,(T)300,&roots,NULL)==0); } \
    CHECK(F(saturation_p_from_ancillary,S)(&fluid,ap,4,al,3,av,3,fluid.t_crit*(T)0.3,fluid.p_crit/(T)10,&sp,NULL)==0); \
    CHECK(F(alpha0,S)(&simple,(T)1,(T)1,&d,NULL)==0); \
    CHECK(fabs((double)d.a-1.5)<=(E) && fabs((double)d.a_d-1)<=(E) && fabs((double)d.a_t-7)<=(E) && fabs((double)d.a_dd+1)<=(E) && fabs((double)d.a_dt)<=(E) && fabs((double)d.a_tt+2.5)<=(E)); \
    CHECK(F(alphar,S)(&empty,(T)1,(T)1,&d,NULL)==0); \
    CHECK(d.a==0 && d.a_d==0 && d.a_t==0 && d.a_dd==0 && d.a_dt==0 && d.a_tt==0); \
    CHECK(F(alpha0,S)(&ideal,(T)9.999999974752427e-07,(T)0.05000000074505806,&d,NULL)==0); CHECK(JOIN(deriv_finite,S)(d)); \
    CHECK(F(alphar,S)(&fluid.residual,(T)0.0,(T)0.5,&d,NULL)==0); CHECK(JOIN(deriv_finite,S)(d)); \
    CHECK(F(power_terms,S)(power,sizeof(power)/sizeof(power[0]),(T)0.0,(T)0.30000001192092896,&d,NULL)==0); CHECK(JOIN(deriv_finite,S)(d)); \
    CHECK(F(gauss_terms,S)(gauss,sizeof(gauss)/sizeof(gauss[0]),(T)0.0,(T)0.5,&d,NULL)==0); CHECK(JOIN(deriv_finite,S)(d)); \
    CHECK(F(nonanalytic_terms,S)(non,sizeof(non)/sizeof(non[0]),(T)0.0,(T)0.800000011920929,&d,NULL)==0); CHECK(JOIN(deriv_finite,S)(d)); \
    CHECK(F(state,S)(&fluid,(T)202.22665405273438,(T)0.5178604125976562,&state,NULL)==0); CHECK(JOIN(state_finite,S)(state)); \
    CHECK(fabs((double)state.h-(double)state.u-(double)state.p/0.5178604125976562) <= (sizeof(T)==8?1e-9:1e-3)*fabs((double)state.h)); \
    CHECK(F(ancillary_pressure,S)(ap,sizeof(ap)/sizeof(ap[0]),(T)400.0,(T)4000000.0,(T)40.0,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(ancillary_liquid_density,S)(al,sizeof(al)/sizeof(al[0]),(T)400.0,(T)5000.0,(T)40.0,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(ancillary_vapor_density,S)(av,sizeof(av)/sizeof(av[0]),(T)400.0,(T)5000.0,(T)40.0,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(density_pt,S)(&fluid,(T)156325.375,(T)283.1173095703125,0,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(flash_pt,S)(&fluid,(T)260542.28125,(T)283.1173095703125,&flash,NULL)==0); CHECK(isfinite(flash.rho) && JOIN(state_finite,S)(flash.state)); \
    CHECK(F(saturation_t,S)(&fluid,(T)202.22665405273438,(T)10859.751953125,(T)12.384559631347656,&sat,NULL)==0); CHECK(isfinite(sat.p) && isfinite(sat.rho_l) && isfinite(sat.rho_v)); \
    CHECK(F(saturation_p,S)(&fluid,(T)22852.16796875,(T)202.631103515625,(T)10859.751953125,(T)12.384559631347656,&sp,NULL)==0); CHECK(isfinite(sp.t) && isfinite(sp.rho_l) && isfinite(sp.rho_v)); \
    CHECK(F(virial_b,S)(&fluid,(T)100.0,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(virial_c,S)(&fluid,(T)100.0,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(boyle_temperature,S)(&fluid,(T)300.0,(T)3000.0,&out,NULL)==0); CHECK(isfinite(out)); \
    CHECK(F(state,S)(&fluid,(T)202.22665405273438,sat.rho_l,&liquid,NULL)==0); \
    CHECK(F(state,S)(&fluid,(T)202.22665405273438,sat.rho_v,&vapor,NULL)==0); \
    if (sizeof(T)==8) { CHECK(fabs((double)(liquid.p-sat.p))<=1e-6*fabs((double)sat.p)); CHECK(fabs((double)(vapor.p-sat.p))<=1e-6*fabs((double)sat.p)); } \
    d.a=(T)99; CHECK(F(alpha0,S)(&simple,(T)0,(T)1,&d,NULL)==513); CHECK(d.a==(T)99); \
    CHECK(F(state,S)(&fluid,(T)300,(T)-1,&state,NULL)==769); \
    CHECK(F(density_pt,S)(&fluid,(T)1,(T)300,3,&out,NULL)==1025); \
    CHECK(F(state,S)(NULL,(T)300,(T)1,&state,NULL)==260); \
    fluid.t_red=(T)0; CHECK(F(state,S)(&fluid,(T)300,(T)1,&state,NULL)==257); \
}
RUN(,double,1e-14)
RUN(_f32,float,1e-6)
static void check_detail(void) {
    const rm_helmholtz_planck_einstein planck[] = {{1.2000000476837158, 1.7999999523162842}, {0.6000000238418579, 4.699999809265137}};
    const rm_helmholtz_planck_einstein_f32 planck_f32[] = {{(float)1.2000000476837158, (float)1.7999999523162842}, {(float)0.6000000238418579, (float)4.699999809265137}};
    const rm_helmholtz_ideal ideal = {-3.0, 4.5, 2.5, NULL, 0, planck, 2};
    const rm_helmholtz_ideal_f32 ideal_f32 = {-3.0f, 4.5f, 2.5f, NULL, 0, planck_f32, 2};
    static rm_helmholtz_power_term power[65];
    const rm_helmholtz_residual residual = {power, 65, NULL, 0, NULL, 0};
    rm_helmholtz_derivs out = {0};
    rm_helmholtz_derivs_f32 out_f32 = {0};
    rm_helmholtz_error_detail d;
    rm_helmholtz_error_detail zero;
    for (size_t i = 0; i < sizeof(power)/sizeof(power[0]); ++i) {
        power[i] = (rm_helmholtz_power_term){0.0, 1, 0.0, 0, 0.0};
    }
    CHECK(sizeof(rm_helmholtz_error_detail) == 208);
    CHECK(offsetof(rm_helmholtz_error_detail, code) == 0);
    CHECK(offsetof(rm_helmholtz_error_detail, set) == 4);
    CHECK(offsetof(rm_helmholtz_error_detail, expected) == 8);
    CHECK(offsetof(rm_helmholtz_error_detail, found) == 16);
    CHECK(offsetof(rm_helmholtz_error_detail, index) == 24);
    CHECK(offsetof(rm_helmholtz_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_helmholtz_error_detail, found_value) == 40);
    CHECK(offsetof(rm_helmholtz_error_detail, field) == 48);
    CHECK(offsetof(rm_helmholtz_error_detail, reason) == 80);
    memset(&d, 0x5a, sizeof(d));
    CHECK(rm_helmholtz_alpha0(&ideal, 0.0, 1.0, &out, &d) == 513);
    CHECK(d.code == 513);
    CHECK(strcmp(d.field, "delta") == 0);
    CHECK(strcmp(d.reason, "must be finite and greater than 0") == 0);
    CHECK(d.set == 0u);
    memset(&d, 0x5a, sizeof(d));
    CHECK(rm_helmholtz_alpha0_f32(&ideal_f32, 0.0f, 1.0f, &out_f32, &d) == 513);
    CHECK(d.code == 513);
    CHECK(strcmp(d.field, "delta") == 0);
    CHECK(strcmp(d.reason, "must be finite and greater than 0") == 0);
    CHECK(d.set == 0u);
    CHECK(rm_helmholtz_alphar(&residual, 1.0, 1.0, &out, &d) == 257);
    CHECK(d.code == 257);
    CHECK(strcmp(d.field, "power") == 0);
    CHECK(d.set == (RM_HELMHOLTZ_DETAIL_EXPECTED | RM_HELMHOLTZ_DETAIL_FOUND));
    CHECK(d.expected == 64u);
    CHECK(d.found == 65u);
    CHECK(rm_helmholtz_alpha0(&ideal, 1.0, 1.0, NULL, &d) == 1028);
    CHECK(d.code == 1028);
    CHECK(strcmp(d.field, "out") == 0);
    CHECK(strcmp(d.reason, "the pointer is null") == 0);
    CHECK(rm_helmholtz_alpha0(&ideal, 0.0, 1.0, &out, NULL) == 513);
    CHECK(rm_helmholtz_alpha0(&ideal, 1.0, 1.0, &out, &d) == 0);
    memset(&zero, 0, sizeof(zero));
    CHECK(memcmp((const unsigned char *)&d, (const unsigned char *)&zero, sizeof(d)) == 0);
}
int main(void) {
    const char *const names[] = {"ok","invalid_input","no_value","no_convergence","null_pointer","panic","unknown_error"};
    run(); run_f32();
    check_detail();
    CHECK(rm_helmholtz_error_kind(260)==4);
    for (size_t i=0; i<sizeof(names)/sizeof(names[0]); ++i) { CHECK(strcmp(rm_helmholtz_error_kind_name((int32_t)i),names[i])==0); }
    CHECK(strcmp(rm_helmholtz_error_kind_name(99),"unknown")==0);
    CHECK(strlen(rm_helmholtz_version())>0);
    printf("%u checks\n",checks);
    return failed;
}
