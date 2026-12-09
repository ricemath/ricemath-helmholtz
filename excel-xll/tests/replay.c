/* Given the native stream, every f64 UDF result must preserve bits and errors. */
#if !defined(_WIN64)
/* The XLL ABI exists on 64-bit Windows only; another host compiles this unit with no code. */
typedef int replay_requires_win64;
#else
#include "xll_abi.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <inttypes.h>
unsigned replay(HMODULE dll, const char *path);
typedef struct { const char *name; size_t model; size_t scalars; size_t width; } ReplayShape;
static const ReplayShape replay_shapes[] = {
    {"alpha0", 1, 2, 1},     {"alphar", 2, 2, 1},     {"power_terms", 0, 2, 5},     {"gauss_terms", 0, 2, 7},     {"nonanalytic_terms", 0, 2, 8},     {"ancillary_pressure", 0, 3, 2},     {"ancillary_liquid_density", 0, 3, 2},     {"ancillary_vapor_density", 0, 3, 2},
    {"state", 3, 2, 1},     {"density_pt", 3, 3, 1},     {"flash_pt", 3, 2, 1},     {"saturation_t", 3, 3, 1},     {"saturation_p", 3, 4, 1},     {"virial_b", 3, 1, 1},     {"virial_c", 3, 1, 1},     {"boyle_temperature", 3, 2, 1},
    {"surface_tension", 0, 2, 2},     {"surface_tension_dt", 0, 2, 2},     {"ancillary_pressure_dt", 0, 3, 2},     {"ancillary_liquid_density_dt", 0, 3, 2},     {"ancillary_vapor_density_dt", 0, 3, 2},     {"sinh_cosh_terms", 0, 1, 2},     {"double_exp_terms", 0, 2, 7},     {"spinodal_densities", 3, 1, 1},
    {"ancillary_temperature", 0, 4, 2},     {"saturation_p_from_ancillary", 3, 2, 1},     {"state_derived", 3, 2, 1},     {"vaporization", 3, 3, 1},     {"saturation_slopes", 3, 3, 1},     {"flash_ph", 3, 4, 1},     {"flash_ps", 3, 4, 1},     {"flash_tq", 3, 4, 1},
    {"flash_pq", 3, 5, 1},     {"flash_trho", 3, 4, 1},     {"virial_b_dt", 3, 1, 1},     {"joule_thomson_zero_density", 3, 1, 1},     {"joule_thomson_inversion_zero_density", 3, 2, 1},
};
static size_t decode_bits(char *text, double *values, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; char *context = NULL;
    for (const char *p = strtok_s(text, ",", &context); p != NULL; p = strtok_s(NULL, ",", &context)) {
        char *end = NULL; uint64_t bits = strtoull(p, &end, 16);
        if (strlen(p) != 16 || end == NULL || *end != '\0' || n == capacity) { return capacity + 1; }
        memcpy(&values[n++], &bits, sizeof bits);
    }
    return n;
}
static XLOPER12 replay_range(const double *a, size_t count, size_t width, XLOPER12 *cells) {
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = a[i]; }
    XLOPER12 value = {.val.array = {cells, (int32_t)(count / width), (int32_t)width}, .xltype = xltypeMulti}; return value;
}
static size_t ideal_size(const double *a) { return 5 + 2 * (size_t)(a[3] + a[4]); }
static size_t residual_size(const double *a) { return 3 + 5 * (size_t)a[0] + 7 * (size_t)a[1] + 8 * (size_t)a[2]; }
#define REPLAY_CALL(signature, ...) do { typedef XLOPER12 *(WINAPI *Fn) signature; Fn fn; LOAD_PROC(fn, dll, procedure); return *fn(__VA_ARGS__); } while (0)
static XLOPER12 replay_auto(HMODULE dll, const char *procedure, XLOPER12 *input, const double *b, size_t n) {
    XLOPER12 extra[2048]; XLOPER12 third[2048]; XLOPER12 fourth[2048];
    size_t np = (size_t)b[2] * 2; size_t nl = (size_t)b[3 + np] * 2;
    XLOPER12 p = replay_range(b + 3, np, 2, extra); XLOPER12 l = replay_range(b + 4 + np, nl, 2, third);
    XLOPER12 v = replay_range(b + 4 + np + nl, n - 4 - np - nl, 2, fourth);
    REPLAY_CALL((XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double), input, &p, &l, &v, b[0], b[1]);
}
static XLOPER12 replay_call(HMODULE dll, const char *procedure, size_t k, const double *a, size_t n) {
    XLOPER12 cells[2048]; const ReplayShape *shape = &replay_shapes[k]; size_t prefix = 0;
    switch (shape->model) {
        case 1: prefix = ideal_size(a); break;
        case 2: prefix = residual_size(a); break;
        case 3: prefix = 8 + ideal_size(a + 8); prefix += residual_size(a + prefix); break;
        default: break;
    }
    const double *b = a + prefix;
    if (k == 21) {
        XLOPER12 extra[2048]; size_t ns = (size_t)a[1] * 2;
        XLOPER12 sinh = replay_range(a + 2, ns, 2, cells); XLOPER12 cosh = replay_range(a + 2 + ns, n - 2 - ns, 2, extra);
        REPLAY_CALL((XLOPER12 *, XLOPER12 *, double), &sinh, &cosh, a[0]);
    }
    XLOPER12 input;
    if (prefix != 0) { input = replay_range(a, prefix, 1, cells); }
    else { input = replay_range(a + shape->scalars, n - shape->scalars, shape->width, cells); }
    if (k == 25) { return replay_auto(dll, procedure, &input, b, n - prefix); }
    switch (shape->scalars) {
        case 1: REPLAY_CALL((XLOPER12 *, double), &input, b[0]);
        case 2: REPLAY_CALL((XLOPER12 *, double, double), &input, b[0], b[1]);
        case 3: REPLAY_CALL((XLOPER12 *, double, double, double), &input, b[0], b[1], b[2]);
        case 4: REPLAY_CALL((XLOPER12 *, double, double, double, double), &input, b[0], b[1], b[2], b[3]);
        default: REPLAY_CALL((XLOPER12 *, double, double, double, double, double), &input, b[0], b[1], b[2], b[3], b[4]);
    }
}
#undef REPLAY_CALL
static int same_bits(double a, double b) { uint64_t x = 0; uint64_t y = 0; memcpy(&x, &a, sizeof x); memcpy(&y, &b, sizeof y); return x == y; }
static int replay_equal(const XLOPER12 *got, const double *expected, size_t n, int status) {
    if (status != 0) { int kind = status & 255; return got->xltype == xltypeErr && got->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
    if (n == 1) { return got->xltype == xltypeNum && same_bits(got->val.num, expected[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (got->val.array.lparray[i].xltype != xltypeNum || !same_bits(got->val.array.lparray[i].val.num, expected[i])) { return 0; } }
    return 1;
}
typedef struct { unsigned valid[37]; unsigned differences; size_t rows; size_t count; size_t skipped; } ReplayCounts;
static void replay_row(HMODULE dll, char **f, ReplayCounts *counts) {
    if (strcmp(f[1], "53") != 0) { return; }
    size_t k = (size_t)strtoul(f[2], NULL, 10); if (k >= 37) { ++counts->differences; return; }
    char procedure[128]; (void)snprintf(procedure, sizeof procedure, "xll_%s", replay_shapes[k].name);
    if (GetProcAddress(dll, procedure) == NULL) { ++counts->skipped; return; }
    double args[2048] = {0}; double expected[32] = {0}; size_t n = decode_bits(f[4], args, 2048); size_t m = decode_bits(f[5], expected, 32);
    if (n > 2048 || m > 32) { ++counts->differences; return; }
    int status = (int)strtol(f[6], NULL, 10); XLOPER12 got = replay_call(dll, procedure, k, args, n); ++counts->count;
    if (!replay_equal(&got, expected, m, status)) { if (counts->differences++ < 10) { fprintf(stderr, "%s: %s differs\n", f[3], procedure); } }
    else if (status == 0) { ++counts->valid[k]; }
}
unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { fprintf(stderr, "Missing results file: %s\n", path); return 1; }
    char line[65536]; size_t end = 0; ReplayCounts counts = {0}; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (size_t)strtoull(line + 4, NULL, 10); ended = 1; continue; }
        char *f[8]; char *context = NULL; size_t nf = 0;
        for (char *p = strtok_s(line, "\t\r\n", &context); p != NULL && nf < 8; p = strtok_s(NULL, "\t\r\n", &context)) { f[nf++] = p; }
        if (ended || nf != 8 || strcmp(f[0], "R") != 0) { ++counts.differences; continue; }
        ++counts.rows; replay_row(dll, f, &counts);
    }
    if (ferror(file) != 0 || !ended || counts.rows != end) { ++counts.differences; }
    (void)fclose(file);
    for (size_t k = 0; k < 37; ++k) { char procedure[128]; (void)snprintf(procedure, sizeof procedure, "xll_%s", replay_shapes[k].name); if (GetProcAddress(dll, procedure) != NULL && counts.valid[k] == 0) { fprintf(stderr, "No valid replay: rm_helmholtz_%s\n", replay_shapes[k].name); ++counts.differences; } }
    printf("XLL replay: %llu f64 rows; %llu unregistered; %u differences\n", (unsigned long long)counts.count, (unsigned long long)counts.skipped, counts.differences); return counts.differences;
}
#endif
