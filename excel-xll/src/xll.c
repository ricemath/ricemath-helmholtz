#include "xll_abi.h"
#include "ricemath_helmholtz.h"
#include "ricemath_helmholtz_uncertain.h"
#include <float.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>

static ExcelCallback excel;
/* Excel12v argument order differs from the exported host callback order. */
static int excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return excel(fn, count, args, out);
}
static _Thread_local XLOPER12 result;
static XLOPER12 *error_result(int code) {
    result.xltype = xltypeErr; result.val.err = code; return &result;
}
static XLOPER12 *finish(int32_t code, double value) {
    if (code != 0) {
        int32_t kind = rm_helmholtz_error_kind(code);
        return error_result(kind == RM_HELMHOLTZ_INVALID_INPUT || kind == RM_HELMHOLTZ_NO_VALUE ? xlerrNum : xlerrValue);
    }
    result.xltype = xltypeNum; result.val.num = value; return &result;
}
/* Structured slices use the native stream order: constants, counts, then terms.
 * Term tables have one term per row; model slices are single-column vectors. */
static int read_flat(XLOPER12 *input, double *out, size_t width, size_t limit, size_t *len) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &type};
    if (excel == NULL || input == NULL || excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return 0; }
    int valid = (multi.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && multi.val.array.columns == (int32_t)width && multi.val.array.rows >= 0 && (size_t)multi.val.array.rows <= limit;
    size_t n = valid ? (size_t)multi.val.array.rows * width : 0;
    if (n != 0 && multi.val.array.lparray == NULL) { valid = 0; }
    for (size_t i = 0; valid && i < n; ++i) { if (multi.val.array.lparray[i].xltype != xltypeNum) { valid = 0; } else { out[i] = multi.val.array.lparray[i].val.num; } }
    XLOPER12 *owned[] = {&multi}; (void)excel12v(xlFree, NULL, 1, owned); *len = n; return valid;
}
static int integer(double x, uint32_t *out) {
    if (!(x >= 0 && x <= UINT32_MAX)) { return 0; } *out = (uint32_t)x; return (double)*out == x;
}
static XLOPER12 *numbers(int32_t code, const double *values, size_t n) {
    static _Thread_local XLOPER12 cells[32];
    if (code != 0 || n == 1) { return finish(code, values[0]); }
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)n; return &result;
}
/* Measured calls. A standard deviation cell that is empty counts as 0. Excel cannot show text in an
 * error cell, so a refused call gives #NUM! (bad std_dev) or #VALUE! (a deviation the core cannot
 * carry for an exact input); #N/A is an output that is unavailable. */
static int valid_sd(double v) { return v >= 0 && v <= DBL_MAX; }
static int exact_sd(double v) { if (!valid_sd(v)) { return xlerrNum; } return v == 0 ? 0 : xlerrValue; }
static int read_sd_cells(XLOPER12 *input, double *out, size_t capacity, size_t *count) {
    *count = 0;
    if (input == NULL) { return 0; }
    uint32_t kind = input->xltype & ~(uint32_t)(xlbitXLFree | xlbitDLLFree);
    if (kind == xltypeMissing || kind == xltypeNil) { return 0; }
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &type};
    if (excel == NULL || excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return xlerrValue; }
    uint32_t got = multi.xltype & ~(uint32_t)xlbitXLFree; int err = 0; size_t n = 0;
    if (got == xltypeNum) { out[0] = multi.val.num; n = 1; }
    else if (got == xltypeMulti && multi.val.array.rows >= 0 && multi.val.array.columns >= 0 && multi.val.array.lparray != NULL) {
        size_t cells = (size_t)multi.val.array.rows * (size_t)multi.val.array.columns;
        if (cells > capacity) { err = xlerrValue; }
        for (size_t i = 0; err == 0 && i < cells; ++i) {
            const XLOPER12 *cell = &multi.val.array.lparray[i];
            if (cell->xltype == xltypeNum) { out[n++] = cell->val.num; }
            else if (cell->xltype == xltypeNil || cell->xltype == xltypeMissing) { out[n++] = 0; }
            else { err = xlerrValue; }
        }
    } else { err = xlerrValue; }
    XLOPER12 *owned[] = {&multi}; (void)excel12v(xlFree, NULL, 1, owned);
    *count = n; return err;
}
/* Every cell must be a valid deviation and 0 (the terms of a fit are exact). */
static int exact_range(XLOPER12 *input) {
    double cells[256]; size_t n = 0; int err = read_sd_cells(input, cells, 256, &n);
    for (size_t i = 0; err == 0 && i < n; ++i) { err = exact_sd(cells[i]); }
    return err;
}
static XLOPER12 *pack_measured(int32_t code, const rm_measured_out *out) {
    static _Thread_local XLOPER12 cells[3]; static _Thread_local XCHAR note[256];
    if (code != 0) {
        int32_t kind = rm_helmholtz_error_kind(code);
        if (kind == RM_HELMHOLTZ_UNAVAILABLE) { return error_result(xlerrNA); }
        return error_result(kind == RM_HELMHOLTZ_INVALID_INPUT || kind == RM_HELMHOLTZ_NO_VALUE || kind == RM_HELMHOLTZ_BAD_STD_DEV ? xlerrNum : xlerrValue);
    }
    if ((out->note & 255) == RM_HELMHOLTZ_NOTE_UNAVAILABLE) { return error_result(xlerrNA); }
    const char *ascii = out->note != 0 ? rm_helmholtz_note_text(out->note) : "";
    size_t len = strlen(ascii); if (len > 255) { len = 255; }
    note[0] = (XCHAR)len; for (size_t i = 0; i < len; ++i) { note[i + 1] = (unsigned char)ascii[i]; }
    cells[0].xltype = xltypeNum; cells[0].val.num = out->value;
    cells[1].xltype = xltypeNum; cells[1].val.num = out->std_dev;
    cells[2].xltype = xltypeStr; cells[2].val.str = note;
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = 3; return &result;
}
static int parse_ancillary_term(const double *a, rm_helmholtz_ancillary_term *out) { out->n = a[0]; out->t = a[1]; return 1; }
static int parse_ideal_power(const double *a, rm_helmholtz_ideal_power *out) { out->n = a[0]; out->t = a[1]; return 1; }
static int parse_planck_einstein(const double *a, rm_helmholtz_planck_einstein *out) { out->v = a[0]; out->theta = a[1]; return 1; }
static int parse_power_term(const double *a, rm_helmholtz_power_term *out) { if (!(integer(a[1], &out->d) && integer(a[3], &out->l))) { return 0; } out->n = a[0]; out->t = a[2]; out->gamma = a[4]; return 1; }
static int parse_gauss_term(const double *a, rm_helmholtz_gauss_term *out) { if (!(integer(a[1], &out->d))) { return 0; } out->n = a[0]; out->t = a[2]; out->eta = a[3]; out->beta = a[4]; out->gamma = a[5]; out->epsilon = a[6]; return 1; }
static int parse_nonanalytic_term(const double *a, rm_helmholtz_nonanalytic_term *out) { out->n = a[0]; out->a = a[1]; out->b = a[2]; out->beta = a[3]; out->big_a = a[4]; out->big_b = a[5]; out->big_c = a[6]; out->big_d = a[7]; return 1; }
static int parse_double_exp_term(const double *a, rm_helmholtz_double_exp_term *out) { if (!(integer(a[1], &out->d) && integer(a[3], &out->ld) && integer(a[5], &out->lt))) { return 0; } out->n = a[0]; out->t = a[2]; out->gd = a[4]; out->gt = a[6]; return 1; }
static int parse_pure_critical(const double *a, rm_helmholtz_pure_critical *out) { out->t_c = a[0]; out->rho_c = a[1]; return 1; }
static int parse_gerg_pair(const double *a, rm_helmholtz_gerg_pair *out) { out->beta_t = a[0]; out->gamma_t = a[1]; out->beta_v = a[2]; out->gamma_v = a[3]; return 1; }
static int parse_lj_pair(const double *a, rm_helmholtz_lj_pair *out) { out->zeta_t = a[0]; out->zeta_v = a[1]; return 1; }
static int parse_gerg_term(const double *a, rm_helmholtz_gerg_term *out) { if (!integer(a[1], &out->d)) { return 0; } out->n = a[0]; out->t = a[2]; out->eta = a[3]; out->epsilon = a[4]; out->beta = a[5]; out->gamma = a[6]; return 1; }
typedef struct { rm_helmholtz_power_term pw[64]; rm_helmholtz_gerg_term gg[64]; } PairTerms;
typedef struct {
    rm_helmholtz_ideal_power ip[64]; rm_helmholtz_planck_einstein pe[64];
    rm_helmholtz_power_term pw[64]; rm_helmholtz_gauss_term ga[64]; rm_helmholtz_nonanalytic_term na[64];
} ModelTerms;
static int take_count(const double *a, size_t n, size_t pos, size_t *out) {
    uint32_t value = 0; if (pos >= n || !integer(a[pos], &value) || value > 64) { return 0; } *out = value; return 1;
}
#define MODEL_PARSER(field, ty, width) \
static int list_##field(const double *a, size_t n, size_t *pos, ModelTerms *storage, size_t count) { \
    if (*pos > n || count > (n - *pos) / (width)) { return 0; } \
    for (size_t j = 0; j < count; ++j) { if (!parse_##ty(a + *pos, &storage->field[j])) { return 0; } *pos += (width); } return 1; }
MODEL_PARSER(ip, ideal_power, 2)
MODEL_PARSER(pe, planck_einstein, 2)
MODEL_PARSER(pw, power_term, 5)
MODEL_PARSER(ga, gauss_term, 7)
MODEL_PARSER(na, nonanalytic_term, 8)
static int parse_ideal(const double *a, size_t n, size_t *pos, ModelTerms *storage, rm_helmholtz_ideal *out) {
    size_t np = 0; size_t ne = 0; if (*pos > n || n - *pos < 5 || !take_count(a, n, *pos + 3, &np) || !take_count(a, n, *pos + 4, &ne)) { return 0; }
    out->a1 = a[*pos]; out->a2 = a[*pos + 1]; out->c = a[*pos + 2]; *pos += 5;
    if (!list_ip(a, n, pos, storage, np) || !list_pe(a, n, pos, storage, ne)) { return 0; }
    out->power = storage->ip; out->power_len = np; out->planck = storage->pe; out->planck_len = ne; return 1;
}
static int parse_residual(const double *a, size_t n, size_t *pos, ModelTerms *storage, rm_helmholtz_residual *out) {
    size_t np = 0; size_t ng = 0; size_t nn = 0;
    if (!take_count(a, n, *pos, &np) || !take_count(a, n, *pos + 1, &ng) || !take_count(a, n, *pos + 2, &nn)) { return 0; } *pos += 3;
    if (!list_pw(a, n, pos, storage, np) || !list_ga(a, n, pos, storage, ng) || !list_na(a, n, pos, storage, nn)) { return 0; }
    out->power = storage->pw; out->power_len = np; out->gauss = storage->ga; out->gauss_len = ng; out->nonanalytic = storage->na; out->nonanalytic_len = nn; return 1;
}
static int parse_fluid(const double *a, size_t n, size_t *pos, ModelTerms *storage, rm_helmholtz_fluid *out) {
    if (n < 8) { return 0; }
    out->t_red = a[0]; out->rho_red = a[1]; out->r = a[2]; out->molar_mass = a[3]; out->t_crit = a[4]; out->p_crit = a[5]; out->rho_crit = a[6]; out->rho_max = a[7];
    *pos = 8; return parse_ideal(a, n, pos, storage, &out->ideal) && parse_residual(a, n, pos, storage, &out->residual);
}
static XLOPER12 *pack_derivs(int32_t code, rm_helmholtz_derivs out) { const double values[] = {out.a, out.a_d, out.a_t, out.a_dd, out.a_dt, out.a_tt}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_state_values(int32_t code, rm_helmholtz_state_values out) { const double values[] = {out.p, out.z, out.u, out.h, out.s, out.a, out.g, out.cv, out.cp, out.w, out.dp_drho, out.dp_dt, out.ln_phi}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_saturation_values(int32_t code, rm_helmholtz_saturation_values out) { const double values[] = {out.p, out.rho_l, out.rho_v, out.iterations}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_saturation_p_values(int32_t code, rm_helmholtz_saturation_p_values out) { const double values[] = {out.t, out.rho_l, out.rho_v, out.iterations}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_flash_values(int32_t code, rm_helmholtz_flash_values out) { const double values[] = {out.phase, out.rho, out.state.p, out.state.z, out.state.u, out.state.h, out.state.s, out.state.a, out.state.g, out.state.cv, out.state.cp, out.state.w, out.state.dp_drho, out.state.dp_dt, out.state.ln_phi}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_critical_point_values(int32_t code, rm_helmholtz_critical_point_values out) { const double values[] = {out.t, out.rho, out.p, out.iterations}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_spinodal(int32_t code, rm_helmholtz_spinodal out) { const double values[] = {out.rho_v, out.rho_l}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_state_derived_values(int32_t code, rm_helmholtz_state_derived_values out) { const double values[] = {out.kappa_t, out.alpha_p, out.mu_jt, out.kappa_s, out.gamma, out.kappa_isentropic}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_vaporization_values(int32_t code, rm_helmholtz_vaporization_values out) { const double values[] = {out.sat.p, out.sat.rho_l, out.sat.rho_v, out.sat.iterations, out.dh, out.ds, out.dp_dt}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_saturation_slopes_values(int32_t code, rm_helmholtz_saturation_slopes_values out) { const double values[] = {out.vap.sat.p, out.vap.sat.rho_l, out.vap.sat.rho_v, out.vap.sat.iterations, out.vap.dh, out.vap.ds, out.vap.dp_dt, out.drho_l_dt, out.drho_v_dt, out.dh_l_dt, out.dh_v_dt, out.c_sat_l, out.c_sat_v}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_px_flash(int32_t code, rm_helmholtz_px_flash out) { const double values[] = {out.t, out.rho, out.quality}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_quality_flash(int32_t code, rm_helmholtz_quality_flash out) { const double values[] = {out.t, out.p, out.rho_l, out.rho_v, out.rho, out.u, out.h, out.s}; return numbers(code, values, sizeof values / sizeof values[0]); }
static XLOPER12 *pack_scalar(int32_t code, double out) { return finish(code, out); }
static XLOPER12 *pack_density_flash(int32_t code, rm_helmholtz_density_flash out) { if (code != 0) { return finish(code, 0); } if (out.phase == 0) { const double single[] = {0, out.state.p, out.state.z, out.state.u, out.state.h, out.state.s, out.state.a, out.state.g, out.state.cv, out.state.cp, out.state.w, out.state.dp_drho, out.state.dp_dt, out.state.ln_phi}; return numbers(0, single, sizeof single / sizeof single[0]); } const double v[] = {1, out.quality, out.flash.t, out.flash.p, out.flash.rho_l, out.flash.rho_v, out.flash.rho, out.flash.u, out.flash.h, out.flash.s}; return numbers(0, v, sizeof v / sizeof v[0]); }
static XLOPER12 *pack_reducing(int32_t code, rm_helmholtz_reducing out, const double *dt_dx, const double *drho_dx, size_t n) {
    if (code != 0) { return finish(code, 0); }
    double values[18]; values[0] = out.t_r; values[1] = out.rho_r;
    for (size_t i = 0; i < n; ++i) { values[2 + i] = dt_dx[i]; values[2 + n + i] = drho_dx[i]; }
    return numbers(0, values, 2 + 2 * n);
}
static XLOPER12 *pack_mixture_values(int32_t code, rm_helmholtz_mixture_values out, const double *ideal_dx, const double *residual_dx, size_t n) {
    if (code != 0) { return finish(code, 0); }
    double values[28] = {out.ideal.a, out.ideal.a_d, out.ideal.a_t, out.ideal.a_dd, out.ideal.a_dt, out.ideal.a_tt, out.residual.a, out.residual.a_d, out.residual.a_t, out.residual.a_dd, out.residual.a_dt, out.residual.a_tt};
    for (size_t i = 0; i < n; ++i) { values[12 + i] = ideal_dx[i]; values[12 + n + i] = residual_dx[i]; }
    return numbers(0, values, 12 + 2 * n);
}
static XLOPER12 *pack_departure(int32_t code, rm_helmholtz_derivs out, const double *dx, size_t n) {
    if (code != 0) { return finish(code, 0); }
    double values[14] = {out.a, out.a_d, out.a_t, out.a_dd, out.a_dt, out.a_tt};
    for (size_t i = 0; i < n; ++i) { values[6 + i] = dx[i]; }
    return numbers(0, values, 6 + n);
}
static int read_components(XLOPER12 *input, ModelTerms storage[8], rm_helmholtz_component out[8], size_t *count) {
    static _Thread_local double flat[4096]; size_t n = 0; size_t pos = 1; uint32_t cnt = 0;
    if (!read_flat(input, flat, 1, 4096, &n)) { return xlerrValue; }
    if (n == 0 || !integer(flat[0], &cnt) || cnt > 8) { return xlerrNum; }
    for (size_t i = 0; i < cnt; ++i) {
        if (pos > n || n - pos < 2) { return xlerrNum; }
        (void)parse_pure_critical(flat + pos, &out[i].critical); pos += 2;
        if (!parse_ideal(flat, n, &pos, &storage[i], &out[i].ideal) || !parse_residual(flat, n, &pos, &storage[i], &out[i].residual)) { return xlerrNum; }
    }
    if (pos != n) { return xlerrNum; }
    *count = cnt; return 0;
}
static int parse_pair_terms(const double *a, size_t n, size_t *pos, PairTerms *storage, rm_helmholtz_departure_pair *out) {
    size_t np = 0; size_t ng = 0;
    if (*pos > n || n - *pos < 3 || !take_count(a, n, *pos + 1, &np) || !take_count(a, n, *pos + 2, &ng)) { return 0; }
    out->f = a[*pos]; *pos += 3;
    if (np > (n - *pos) / 5) { return 0; }
    for (size_t j = 0; j < np; ++j) { if (!parse_power_term(a + *pos, &storage->pw[j])) { return 0; } *pos += 5; }
    if (ng > (n - *pos) / 7) { return 0; }
    for (size_t j = 0; j < ng; ++j) { if (!parse_gerg_term(a + *pos, &storage->gg[j])) { return 0; } *pos += 7; }
    out->power = storage->pw; out->power_len = np; out->gerg = storage->gg; out->gerg_len = ng; return 1;
}
static int read_departure_pairs(XLOPER12 *input, PairTerms storage[28], rm_helmholtz_departure_pair out[28], size_t *count) {
    static _Thread_local double flat[4096]; size_t n = 0; size_t pos = 1; uint32_t cnt = 0;
    if (!read_flat(input, flat, 1, 4096, &n)) { return xlerrValue; }
    if (n == 0 || !integer(flat[0], &cnt) || cnt > 28) { return xlerrNum; }
    for (size_t i = 0; i < cnt; ++i) {
        if (!parse_pair_terms(flat, n, &pos, &storage[i], &out[i])) { return xlerrNum; }
    }
    if (pos != n) { return xlerrNum; }
    *count = cnt; return 0;
}
#define EXPORT __declspec(dllexport)
#define READ_TABLE(input, ty, width, array, count) \
    rm_helmholtz_##ty array[64]; double array##_flat[64 * (width)]; size_t array##_n = 0; \
    if (!read_flat(input, array##_flat, width, 64, &array##_n)) { return error_result(xlerrValue); } \
    size_t count = array##_n / (width); \
    for (size_t j = 0; j < (count); ++j) { if (!parse_##ty(array##_flat + j * (width), &(array)[j])) { return error_result(xlerrNum); } }
#define READ_MODEL(kind) \
    double flat[2048]; size_t n = 0; size_t pos = 0; ModelTerms storage; rm_helmholtz_##kind model; \
    if (!read_flat(input, flat, 1, 2048, &n)) { return error_result(xlerrValue); } \
    if (!parse_##kind(flat, n, &pos, &storage, &model) || pos != n) { return error_result(xlerrNum); }
#define MAKE_ANC(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c) { READ_TABLE(input, ancillary_term, 2, terms, len) double out = {0}; int32_t code = rm_helmholtz_##name(terms, len, a, b, c, &out, NULL); return pack_scalar(code, out); }
#define MAKE_SURF(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_TABLE(input, ancillary_term, 2, terms, len) double out = {0}; int32_t code = rm_helmholtz_##name(terms, len, a, b, &out, NULL); return pack_scalar(code, out); }
#define AT_TYPE "QQBBBB$"
#define MAKE_AT(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d) { READ_TABLE(input, ancillary_term, 2, terms, len) double out = {0}; int32_t code = rm_helmholtz_##name(terms, len, a, b, c, d, &out, NULL); return pack_scalar(code, out); }
#define PW_TYPE "QQBB$"
#define MAKE_PW(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_TABLE(input, power_term, 5, terms, len) rm_helmholtz_derivs out = {0}; int32_t code = rm_helmholtz_##name(terms, len, a, b, &out, NULL); return pack_derivs(code, out); }
#define GA_TYPE "QQBB$"
#define MAKE_GA(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_TABLE(input, gauss_term, 7, terms, len) rm_helmholtz_derivs out = {0}; int32_t code = rm_helmholtz_##name(terms, len, a, b, &out, NULL); return pack_derivs(code, out); }
#define NA_TYPE "QQBB$"
#define MAKE_NA(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_TABLE(input, nonanalytic_term, 8, terms, len) rm_helmholtz_derivs out = {0}; int32_t code = rm_helmholtz_##name(terms, len, a, b, &out, NULL); return pack_derivs(code, out); }
#define DE_TYPE "QQBB$"
#define MAKE_DE(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_TABLE(input, double_exp_term, 7, terms, len) rm_helmholtz_derivs out = {0}; int32_t code = rm_helmholtz_##name(terms, len, a, b, &out, NULL); return pack_derivs(code, out); }
#define ID_TYPE "QQBB$"
#define MAKE_ID(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_MODEL(ideal) rm_helmholtz_derivs out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, &out, NULL); return pack_derivs(code, out); }
#define RE_TYPE "QQBB$"
#define MAKE_RE(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_MODEL(residual) rm_helmholtz_derivs out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, &out, NULL); return pack_derivs(code, out); }
#define SC_TYPE "QQQB$"
#define MAKE_SC(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * sinh, XLOPER12 * cosh, double a); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * sinh, XLOPER12 * cosh, double a) { READ_TABLE(sinh, planck_einstein, 2, s, ns) READ_TABLE(cosh, planck_einstein, 2, c, nc) rm_helmholtz_derivs out = {0}; int32_t code = rm_helmholtz_##name(s, ns, c, nc, a, &out, NULL); return pack_derivs(code, out); }
#define F2_STATE_VALUES_TYPE "QQBB$"
#define MAKE_F2_STATE_VALUES(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_MODEL(fluid) rm_helmholtz_state_values out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, &out, NULL); return pack_state_values(code, out); }
#define F2_STATE_DERIVED_VALUES_TYPE "QQBB$"
#define MAKE_F2_STATE_DERIVED_VALUES(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_MODEL(fluid) rm_helmholtz_state_derived_values out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, &out, NULL); return pack_state_derived_values(code, out); }
#define DENS_TYPE "QQBBB$"
#define MAKE_DENS(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c) { READ_MODEL(fluid) uint32_t phase = 0; if (!integer(c, &phase) || phase > 2) { return error_result(xlerrNum); } double out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, (int32_t)phase, &out, NULL); return pack_scalar(code, out); }
#define F1_SPINODAL_TYPE "QQB$"
#define MAKE_F1_SPINODAL(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a) { READ_MODEL(fluid) rm_helmholtz_spinodal out = {0}; int32_t code = rm_helmholtz_##name(&model, a, &out, NULL); return pack_spinodal(code, out); }
#define F3_SATURATION_VALUES_TYPE "QQBBB$"
#define MAKE_F3_SATURATION_VALUES(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c) { READ_MODEL(fluid) rm_helmholtz_saturation_values out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, c, &out, NULL); return pack_saturation_values(code, out); }
#define F4_SATURATION_P_VALUES_TYPE "QQBBBB$"
#define MAKE_F4_SATURATION_P_VALUES(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d) { READ_MODEL(fluid) rm_helmholtz_saturation_p_values out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, c, d, &out, NULL); return pack_saturation_p_values(code, out); }
#define F3_VAPORIZATION_VALUES_TYPE "QQBBB$"
#define MAKE_F3_VAPORIZATION_VALUES(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c) { READ_MODEL(fluid) rm_helmholtz_vaporization_values out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, c, &out, NULL); return pack_vaporization_values(code, out); }
#define F3_SATURATION_SLOPES_VALUES_TYPE "QQBBB$"
#define MAKE_F3_SATURATION_SLOPES_VALUES(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c) { READ_MODEL(fluid) rm_helmholtz_saturation_slopes_values out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, c, &out, NULL); return pack_saturation_slopes_values(code, out); }
#define F2_FLASH_VALUES_TYPE "QQBB$"
#define MAKE_F2_FLASH_VALUES(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_MODEL(fluid) rm_helmholtz_flash_values out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, &out, NULL); return pack_flash_values(code, out); }
#define F4_PX_FLASH_TYPE "QQBBBB$"
#define MAKE_F4_PX_FLASH(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d) { READ_MODEL(fluid) rm_helmholtz_px_flash out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, c, d, &out, NULL); return pack_px_flash(code, out); }
#define F4_QUALITY_FLASH_TYPE "QQBBBB$"
#define MAKE_F4_QUALITY_FLASH(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d) { READ_MODEL(fluid) rm_helmholtz_quality_flash out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, c, d, &out, NULL); return pack_quality_flash(code, out); }
#define F5_QUALITY_FLASH_TYPE "QQBBBBB$"
#define MAKE_F5_QUALITY_FLASH(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d, double e); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d, double e) { READ_MODEL(fluid) rm_helmholtz_quality_flash out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, c, d, e, &out, NULL); return pack_quality_flash(code, out); }
#define F4_DENSITY_FLASH_TYPE "QQBBBB$"
#define MAKE_F4_DENSITY_FLASH(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, double d) { READ_MODEL(fluid) rm_helmholtz_density_flash out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, c, d, &out, NULL); return pack_density_flash(code, out); }
#define F1_SCALAR_TYPE "QQB$"
#define MAKE_F1_SCALAR(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a) { READ_MODEL(fluid) double out = {0}; int32_t code = rm_helmholtz_##name(&model, a, &out, NULL); return pack_scalar(code, out); }
#define F2_SCALAR_TYPE "QQBB$"
#define MAKE_F2_SCALAR(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_MODEL(fluid) double out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, &out, NULL); return pack_scalar(code, out); }
#define AUTO_TYPE "QQQQQBB$"
#define MAKE_AUTO(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, XLOPER12 * pressure, XLOPER12 * liquid, XLOPER12 * vapor, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, XLOPER12 * pressure, XLOPER12 * liquid, XLOPER12 * vapor, double a, double b) { READ_MODEL(fluid) READ_TABLE(pressure, ancillary_term, 2, p, np) READ_TABLE(liquid, ancillary_term, 2, l, nl) READ_TABLE(vapor, ancillary_term, 2, v, nv) rm_helmholtz_saturation_p_values out = {0}; int32_t code = rm_helmholtz_##name(&model, p, np, l, nl, v, nv, a, b, &out, NULL); return pack_saturation_p_values(code, out); }
#define F2_CRITICAL_POINT_VALUES_TYPE "QQBB$"
#define MAKE_F2_CRITICAL_POINT_VALUES(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b) { READ_MODEL(fluid) rm_helmholtz_critical_point_values out = {0}; int32_t code = rm_helmholtz_##name(&model, a, b, &out, NULL); return pack_critical_point_values(code, out); }
#define F1_SATURATION_VALUES_TYPE "QQB$"
#define MAKE_F1_SATURATION_VALUES(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a) { READ_MODEL(fluid) rm_helmholtz_saturation_values out = {0}; int32_t code = rm_helmholtz_##name(&model, a, &out, NULL); return pack_saturation_values(code, out); }
#define AUTO_T_TYPE "QQQQB$"
#define MAKE_AUTO_T(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, XLOPER12 * liquid, XLOPER12 * vapor, double a); EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, XLOPER12 * liquid, XLOPER12 * vapor, double a) { READ_MODEL(fluid) READ_TABLE(liquid, ancillary_term, 2, l, nl) READ_TABLE(vapor, ancillary_term, 2, v, nv) rm_helmholtz_saturation_values out = {0}; int32_t code = rm_helmholtz_##name(&model, l, nl, v, nv, a, &out, NULL); return pack_saturation_values(code, out); }
#define MIX_GERG_TYPE "QQQQ$"
#define MAKE_MIX_GERG(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * pure_in, XLOPER12 * pairs_in); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * pure_in, XLOPER12 * pairs_in) { \
        double x[8]; size_t nx = 0; if (!read_flat(x_in, x, 1, 8, &nx)) { return error_result(xlerrValue); } \
        READ_TABLE(pure_in, pure_critical, 2, pure, npure) READ_TABLE(pairs_in, gerg_pair, 4, pairs, npairs) \
        if (npure != nx) { return error_result(xlerrNum); } \
        double dt_dx[8] = {0}; double drho_dx[8] = {0}; rm_helmholtz_reducing out = {0}; \
        int32_t code = rm_helmholtz_##name(x, pure, nx, pairs, npairs, dt_dx, drho_dx, &out, NULL); \
        return pack_reducing(code, out, dt_dx, drho_dx, nx); }
#define MIX_LJ_TYPE "QQQQ$"
#define MAKE_MIX_LJ(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * pure_in, XLOPER12 * pairs_in); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * pure_in, XLOPER12 * pairs_in) { \
        double x[8]; size_t nx = 0; if (!read_flat(x_in, x, 1, 8, &nx)) { return error_result(xlerrValue); } \
        READ_TABLE(pure_in, pure_critical, 2, pure, npure) READ_TABLE(pairs_in, lj_pair, 2, pairs, npairs) \
        if (npure != nx) { return error_result(xlerrNum); } \
        double dt_dx[8] = {0}; double drho_dx[8] = {0}; rm_helmholtz_reducing out = {0}; \
        int32_t code = rm_helmholtz_##name(x, pure, nx, pairs, npairs, dt_dx, drho_dx, &out, NULL); \
        return pack_reducing(code, out, dt_dx, drho_dx, nx); }
#define MIX_ALPHA_TYPE "QQQBBBB$"
#define MAKE_MIX_ALPHA(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * comps_in, double t_r, double rho_r, double delta, double tau); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * comps_in, double t_r, double rho_r, double delta, double tau) { \
        static _Thread_local ModelTerms c_store[8]; rm_helmholtz_component comps[8]; size_t nc = 0; \
        double x[8]; size_t nx = 0; if (!read_flat(x_in, x, 1, 8, &nx)) { return error_result(xlerrValue); } \
        int cerr = read_components(comps_in, c_store, comps, &nc); if (cerr != 0) { return error_result(cerr); } \
        if (nc != nx) { return error_result(xlerrNum); } \
        rm_helmholtz_reducing red = {t_r, rho_r}; double idx[8] = {0}; double rdx[8] = {0}; rm_helmholtz_mixture_values out = {0}; \
        int32_t code = rm_helmholtz_##name(x, comps, nx, &red, delta, tau, idx, rdx, &out, NULL); \
        return pack_mixture_values(code, out, idx, rdx, nx); }
#define MIX_DEP_TYPE "QQQBB$"
#define MAKE_MIX_DEP(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * pairs_in, double delta, double tau); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * pairs_in, double delta, double tau) { \
        static _Thread_local PairTerms p_store[28]; rm_helmholtz_departure_pair pairs[28]; size_t np = 0; \
        double x[8]; size_t nx = 0; if (!read_flat(x_in, x, 1, 8, &nx)) { return error_result(xlerrValue); } \
        int perr = read_departure_pairs(pairs_in, p_store, pairs, &np); if (perr != 0) { return error_result(perr); } \
        double dx[8] = {0}; rm_helmholtz_derivs out = {0}; \
        int32_t code = rm_helmholtz_##name(x, nx, pairs, np, delta, tau, dx, &out, NULL); \
        return pack_departure(code, out, dx, nx); }
#define MIX_ALPHA_DEP_TYPE "QQQBBQBB$"
#define MAKE_MIX_ALPHA_DEP(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * comps_in, double t_r, double rho_r, XLOPER12 * pairs_in, double delta, double tau); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * x_in, XLOPER12 * comps_in, double t_r, double rho_r, XLOPER12 * pairs_in, double delta, double tau) { \
        static _Thread_local ModelTerms c_store[8]; rm_helmholtz_component comps[8]; size_t nc = 0; \
        static _Thread_local PairTerms p_store[28]; rm_helmholtz_departure_pair pairs[28]; size_t np = 0; \
        double x[8]; size_t nx = 0; if (!read_flat(x_in, x, 1, 8, &nx)) { return error_result(xlerrValue); } \
        int cerr = read_components(comps_in, c_store, comps, &nc); if (cerr != 0) { return error_result(cerr); } \
        int perr = read_departure_pairs(pairs_in, p_store, pairs, &np); if (perr != 0) { return error_result(perr); } \
        if (nc != nx) { return error_result(xlerrNum); } \
        rm_helmholtz_reducing red = {t_r, rho_r}; double idx[8] = {0}; double rdx[8] = {0}; rm_helmholtz_mixture_values out = {0}; \
        int32_t code = rm_helmholtz_##name(x, comps, nx, &red, delta, tau, idx, rdx, &out, pairs, np, NULL); \
        return pack_mixture_values(code, out, idx, rdx, nx); }
#define WATER1_TYPE "QB$"
#define MAKE_WATER1(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double a); \
    EXPORT XLOPER12 *WINAPI xll_##name(double a) { double out = 0; int32_t code = rm_helmholtz_##name(a, &out, NULL); return pack_scalar(code, out); }
#define WATER2_TYPE "QBB$"
#define MAKE_WATER2(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double b); \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double b) { double out = 0; int32_t code = rm_helmholtz_##name(a, b, &out, NULL); return pack_scalar(code, out); }
#define WATER4_TYPE "QBBBB$"
#define MAKE_WATER4(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { double out = 0; int32_t code = rm_helmholtz_##name(a, b, c, d, &out, NULL); return pack_scalar(code, out); }
#define WATER_CRITICAL_TYPE "QBBQ$"
#define MAKE_WATER_CRITICAL(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double t, double rho, XLOPER12 *input); \
    EXPORT XLOPER12 *WINAPI xll_##name(double t, double rho, XLOPER12 *input) { \
        double values[5]; size_t count = 0; if (!read_flat(input, values, 1, 5, &count) || count != 5) { return error_result(xlerrValue); } \
        rm_helmholtz_water_conductivity_critical critical = {values[0], values[1], values[2], values[3], values[4]}; \
        double out = 0; int32_t code = rm_helmholtz_##name(t, rho, &critical, &out, NULL); return pack_scalar(code, out); }
#define WATER_MELT_TYPE "QBB$"
#define MAKE_WATER_MELT(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double ice, double t); \
    EXPORT XLOPER12 *WINAPI xll_##name(double ice, double t) { \
        uint32_t form = 0; if (!integer(ice, &form) || form > 4) { return error_result(xlerrNum); } \
        double out = 0; int32_t code = rm_helmholtz_##name((int32_t)form, t, &out, NULL); return pack_scalar(code, out); }
#define WATER_RANGE_TYPE "QB$"
#define MAKE_WATER_RANGE(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double ice); \
    EXPORT XLOPER12 *WINAPI xll_##name(double ice) { \
        uint32_t form = 0; if (!integer(ice, &form) || form > 4) { return error_result(xlerrNum); } \
        rm_helmholtz_melting_range_values out = {0}; int32_t code = rm_helmholtz_##name((int32_t)form, &out, NULL); \
        const double values[] = {out.lo, out.hi}; return numbers(code, values, 2); }
#define ANC_U_TYPE "QQBBBQBBB$"
#define MAKE_ANC_U(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, XLOPER12 * sd_terms, double sd_a, double sd_b, double sd_c); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double b, double c, XLOPER12 * sd_terms, double sd_a, double sd_b, double sd_c) { \
        READ_TABLE(input, ancillary_term, 2, terms, len) \
        int bad = valid_sd(sd_c) ? 0 : xlerrNum; if (bad == 0) { bad = exact_range(sd_terms); } if (bad == 0) { bad = exact_sd(sd_a); } if (bad == 0) { bad = exact_sd(sd_b); } \
        if (bad != 0) { return error_result(bad); } \
        rm_measured_out out = {0}; int32_t code = rm_helmholtz_##name(terms, len, a, b, (rm_measured){c, sd_c}, &out, NULL); return pack_measured(code, &out); }
#define SURF_U_TYPE "QQBBQBB$"
#define MAKE_SURF_U(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double c, XLOPER12 * sd_terms, double sd_a, double sd_c); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 * input, double a, double c, XLOPER12 * sd_terms, double sd_a, double sd_c) { \
        READ_TABLE(input, ancillary_term, 2, terms, len) \
        int bad = valid_sd(sd_c) ? 0 : xlerrNum; if (bad == 0) { bad = exact_range(sd_terms); } if (bad == 0) { bad = exact_sd(sd_a); } \
        if (bad != 0) { return error_result(bad); } \
        rm_measured_out out = {0}; int32_t code = rm_helmholtz_##name(terms, len, a, (rm_measured){c, sd_c}, &out, NULL); return pack_measured(code, &out); }
#define WATER1_U_TYPE "QBB$"
#define MAKE_WATER1_U(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double sd_a); \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double sd_a) { \
        rm_measured_out out = {0}; int32_t code = rm_helmholtz_##name((rm_measured){a, sd_a}, &out, NULL); return pack_measured(code, &out); }
#define WATER2_U_TYPE "QBBBB$"
#define MAKE_WATER2_U(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double sd_a, double sd_b); \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double sd_a, double sd_b) { \
        rm_measured_out out = {0}; int32_t code = rm_helmholtz_##name((rm_measured){a, sd_a}, (rm_measured){b, sd_b}, &out, NULL); return pack_measured(code, &out); }
#define WATER4_U_TYPE "QBBBBBBBB$"
#define MAKE_WATER4_U(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double sd_a, double sd_b, double sd_c, double sd_d); \
    EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double sd_a, double sd_b, double sd_c, double sd_d) { \
        rm_measured_out out = {0}; \
        int32_t code = rm_helmholtz_##name((rm_measured){a, sd_a}, (rm_measured){b, sd_b}, (rm_measured){c, sd_c}, (rm_measured){d, sd_d}, &out, NULL); return pack_measured(code, &out); }
#define WATER_CRITICAL_U_TYPE "QBBQBBQ$"
#define MAKE_WATER_CRITICAL_U(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double t, double rho, XLOPER12 *input, double sd_t, double sd_rho, XLOPER12 *sd_input); \
    EXPORT XLOPER12 *WINAPI xll_##name(double t, double rho, XLOPER12 *input, double sd_t, double sd_rho, XLOPER12 *sd_input) { \
        double values[5]; size_t count = 0; if (!read_flat(input, values, 1, 5, &count) || count != 5) { return error_result(xlerrValue); } \
        double sds[5] = {0}; size_t sd_count = 0; int bad = read_sd_cells(sd_input, sds, 5, &sd_count); \
        if (bad == 0 && sd_count != 0 && sd_count != 5) { bad = xlerrValue; } \
        for (size_t i = 0; bad == 0 && i < 5; ++i) { if (!valid_sd(sds[i])) { bad = xlerrNum; } } \
        if (bad != 0) { return error_result(bad); } \
        rm_helmholtz_water_conductivity_critical_u critical = {{values[0], sds[0]}, {values[1], sds[1]}, {values[2], sds[2]}, {values[3], sds[3]}, {values[4], sds[4]}}; \
        rm_measured_out out = {0}; int32_t code = rm_helmholtz_##name((rm_measured){t, sd_t}, (rm_measured){rho, sd_rho}, &critical, &out, NULL); return pack_measured(code, &out); }
#define WATER_MELT_U_TYPE "QBBBB$"
#define MAKE_WATER_MELT_U(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(double ice, double t, double sd_ice, double sd_t); \
    EXPORT XLOPER12 *WINAPI xll_##name(double ice, double t, double sd_ice, double sd_t) { \
        uint32_t form = 0; if (!integer(ice, &form) || form > 4) { return error_result(xlerrNum); } \
        int bad = valid_sd(sd_t) ? exact_sd(sd_ice) : xlerrNum; if (bad != 0) { return error_result(bad); } \
        rm_measured_out out = {0}; int32_t code = rm_helmholtz_##name((int32_t)form, (rm_measured){t, sd_t}, &out, NULL); return pack_measured(code, &out); }
static void text(XLOPER12 *out, XCHAR *buffer, const char *ascii);
#define VERSION_TYPE "Q$"
#define MAKE_VERSION(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(void); \
    EXPORT XLOPER12 *WINAPI xll_##name(void) { \
        static _Thread_local XCHAR buffer[256]; \
        text(&result, buffer, rm_helmholtz_##name()); return &result; }
#define UDF(name, id, shape, help) MAKE_##shape(name)
#include "udf_list.h"
#undef UDF
static void text(XLOPER12 *out, XCHAR *buffer, const char *ascii) {
    size_t len = strlen(ascii);
    if (len > 255) { len = 255; }
    buffer[0] = (XCHAR)len;
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)ascii[i]; }
    out->xltype = xltypeStr; out->val.str = buffer;
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *types, const char *name, const char *help) {
    char argument_names[] = "input,a,b,c,d,e,f,g,h,i,j,k"; size_t commas = strlen(types) > 2 ? strlen(types) - 3 : 0;
    for (char *c = argument_names; *c != '\0'; ++c) { if (*c == ',' && commas-- == 0) { *c = '\0'; break; } }
    if (strlen(types) == 2) { argument_names[0] = '\0'; }
    const char *strings[] = {procedure, types, name, argument_names, "1", "ricemath helmholtz", "", "", help};
    XCHAR buffers[9][256]; XLOPER12 values[9]; XLOPER12 registered = {0}; XLOPER12 *args[10];
    args[0] = module;
    for (size_t i = 0; i < 9; ++i) { if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; } else { text(&values[i], buffers[i], strings[i]); } args[i + 1] = &values[i]; }
    /* Numeric macro type registers worksheet functions. */

    return excel12v(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype == xltypeNum;
}
typedef struct { const char *procedure; const char *types; const char *name; const char *help; } Registration;
static const Registration registry[] = {
#define UDF(name, id, shape, help) {"xll_" #name, shape##_TYPE, "HELMHOLTZ." #id, help},
#include "udf_list.h"
#undef UDF
};
EXPORT int WINAPI xlAutoOpen(void);
EXPORT int WINAPI xlAutoOpen(void) {
    LOAD_PROC(excel, GetModuleHandleW(NULL), "MdCallBack12");
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof registry / sizeof registry[0]; ++i) { const Registration *r = &registry[i]; ok = register_udf(&module, r->procedure, r->types, r->name, r->help) & ok; }
    XLOPER12 *owned[] = {&module}; (void)excel12v(xlFree, NULL, 1, owned); return ok;
}
EXPORT int WINAPI xlAutoClose(void);
EXPORT int WINAPI xlAutoClose(void) { return 1; }
EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR buffer[256];
    if (action == NULL || !((action->xltype == xltypeNum && action->val.num == 1) || (action->xltype == xltypeInt && action->val.w == 1))) { return error_result(xlerrValue); }
    text(&result, buffer, "ricemath helmholtz"); return &result;
}
