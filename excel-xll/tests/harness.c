/* Given a console Excel host, verify registration and all numerical exports. */
#include "xll_abi.h"
#include "ricemath_helmholtz.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <errhandlingapi.h>

static unsigned failures;
static unsigned registrations;
static unsigned frees;
enum {
#define UDF(name, id, shape, help) INDEX_##name,
#include "udf_list.h"
#undef UDF
    UDF_COUNT
};
static unsigned seen[UDF_COUNT];
static int fail_register;
static int same_text(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static void check(int condition) { if (!condition) { ++failures; } }
#define VERSION_EXPECT "Q$"
#define ANC_U_EXPECT "QQBBBQBBB$"
#define SURF_U_EXPECT "QQBBQBB$"
#define WATER1_U_EXPECT "QBB$"
#define WATER2_U_EXPECT "QBBBB$"
#define WATER4_U_EXPECT "QBBBBBBBB$"
#define WATER_CRITICAL_U_EXPECT "QBBQBBQ$"
#define WATER_MELT_U_EXPECT "QBBBB$"
#define WATER2_EXPECT "QBB$"
#define WATER4_EXPECT "QBBBB$"
#define WATER_CRITICAL_EXPECT "QBBQ$"
#define WATER_MELT_EXPECT "QBB$"
#define WATER_RANGE_EXPECT "QB$"
#define WATER1_EXPECT "QB$"
#define ANC_EXPECT "QQBBB$"
#define SURF_EXPECT "QQBB$"
#define AT_EXPECT "QQBBBB$"
#define PW_EXPECT "QQBB$"
#define GA_EXPECT "QQBB$"
#define NA_EXPECT "QQBB$"
#define DE_EXPECT "QQBB$"
#define ID_EXPECT "QQBB$"
#define RE_EXPECT "QQBB$"
#define SC_EXPECT "QQQB$"
#define F2_STATE_VALUES_EXPECT "QQBB$"
#define F2_STATE_DERIVED_VALUES_EXPECT "QQBB$"
#define DENS_EXPECT "QQBBB$"
#define F1_SPINODAL_EXPECT "QQB$"
#define F3_SATURATION_VALUES_EXPECT "QQBBB$"
#define F4_SATURATION_P_VALUES_EXPECT "QQBBBB$"
#define F3_VAPORIZATION_VALUES_EXPECT "QQBBB$"
#define F3_SATURATION_SLOPES_VALUES_EXPECT "QQBBB$"
#define F2_FLASH_VALUES_EXPECT "QQBB$"
#define F4_PX_FLASH_EXPECT "QQBBBB$"
#define F4_QUALITY_FLASH_EXPECT "QQBBBB$"
#define F5_QUALITY_FLASH_EXPECT "QQBBBBB$"
#define F4_DENSITY_FLASH_EXPECT "QQBBBB$"
#define F1_SCALAR_EXPECT "QQB$"
#define F2_SCALAR_EXPECT "QQBB$"
#define AUTO_EXPECT "QQQQQBB$"
#define F2_CRITICAL_POINT_VALUES_EXPECT "QQBB$"
#define F1_SATURATION_VALUES_EXPECT "QQB$"
#define AUTO_T_EXPECT "QQQQB$"
#define MIX_GERG_EXPECT "QQQQ$"
#define MIX_LJ_EXPECT "QQQQ$"
#define MIX_ALPHA_EXPECT "QQQBBBB$"
#define MIX_DEP_EXPECT "QQQBB$"
#define MIX_ALPHA_DEP_EXPECT "QQQBBQBB$"
typedef struct { const char *procedure; const char *types; const char *name; const char *help; } ExpectedRegistration;
static const ExpectedRegistration expected_registry[] = {
#define UDF(name, id, shape, help) {"xll_" #name, shape##_EXPECT, "HELMHOLTZ." #id, help},
#include "udf_list.h"
#undef UDF
};
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {7, 'h', 'o', 's', 't', '.', 'e', 'x'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { ++failures; return 1; }
    ++registrations;
    check(same_text(args[6], "ricemath helmholtz"));
    for (size_t i = 0; i < UDF_COUNT; ++i) {
        const ExpectedRegistration *r = &expected_registry[i]; if (!same_text(args[3], r->name)) { continue; }
        ++seen[i]; if (strcmp(r->procedure, "xll_version") == 0) { check(same_text(args[4], "")); } check(same_text(args[1], r->procedure)); check(same_text(args[2], r->types)); check(same_text(args[9], r->help));
    }
    result->xltype = fail_register ? xltypeErr : xltypeNum;
    result->val.num = 1;
    return xlretSuccess;
}
typedef XLOPER12 * (WINAPI *Ancillary)(XLOPER12 *, double, double, double);
typedef XLOPER12 * (WINAPI *Surface)(XLOPER12 *, double, double);
typedef int (WINAPI *Lifecycle)(void);
typedef XLOPER12 * (WINAPI *Manager)(const XLOPER12 *);
static void numeric(const XLOPER12 *result, double expected) {
    if (result == NULL || result->xltype != xltypeNum) { ++failures; return; }
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits, &result->val.num, sizeof actual_bits);
    memcpy(&expected_bits, &expected, sizeof expected_bits); check(actual_bits == expected_bits);
}
static void error(const XLOPER12 *result, int expected) {
    check(result != NULL && result->xltype == xltypeErr && result->val.err == expected);
}
/* Made-up caller inputs, not oracle fixtures. */
static rm_helmholtz_ancillary_term example_term(void) {
    const rm_helmholtz_ancillary_term term = {0.125, 1.5}; return term;
}
#define SETUP rm_helmholtz_ancillary_term term = example_term(); \
XLOPER12 cells[2] = {{.val.num = term.n, .xltype = xltypeNum}, {.val.num = term.t, .xltype = xltypeNum}}; \
XLOPER12 terms = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti}; \
double expected = 0;
#define TEST_ANC(name) static void test_##name(HMODULE dll) { \
    SETUP \
    Ancillary udf; LOAD_PROC(udf, dll, "xll_" #name); \
    if (udf == NULL) { ++failures; return; } \
    check(rm_helmholtz_##name(&term, 1, 400, 200, 300, &expected, NULL) == 0); \
    numeric(udf(&terms, 400, 200, 300), expected); error(udf(&terms, 0, 200, 300), xlerrNum); \
    terms.val.array.columns = 1; error(udf(&terms, 400, 200, 300), xlerrValue); terms.val.array.columns = 2; \
    terms.val.array.lparray[0].xltype = xltypeStr; error(udf(&terms, 400, 200, 300), xlerrValue); terms.val.array.lparray[0].xltype = xltypeNum; \
    terms.val.array.rows = 65; error(udf(&terms, 400, 200, 300), xlerrValue); terms.val.array.rows = 1; \
}
#define TEST_SURF(name) static void test_##name(HMODULE dll) { \
    SETUP \
    Surface udf; LOAD_PROC(udf, dll, "xll_" #name); \
    if (udf == NULL) { ++failures; return; } \
    check(rm_helmholtz_##name(&term, 1, 400, 300, &expected, NULL) == 0); \
    numeric(udf(&terms, 400, 300), expected); error(udf(&terms, 0, 300), xlerrNum); \
}
TEST_ANC(ancillary_pressure)
TEST_ANC(ancillary_liquid_density)
TEST_ANC(ancillary_vapor_density)
TEST_SURF(surface_tension)
/* Given a model range of one text cell, each new UDF returns a value error, not a crash. */
static void test_critical_shapes(HMODULE dll) {
    typedef XLOPER12 * (WINAPI *Point)(XLOPER12 *, double, double);
    typedef XLOPER12 * (WINAPI *Spinodal)(XLOPER12 *, double);
    typedef XLOPER12 * (WINAPI *FromAncillary)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
    Point point; Spinodal spinodal; FromAncillary ancillary;
    LOAD_PROC(point, dll, "xll_critical_point"); LOAD_PROC(spinodal, dll, "xll_saturation_t_from_spinodal");
    LOAD_PROC(ancillary, dll, "xll_saturation_t_from_ancillary");
    if (point == NULL || spinodal == NULL || ancillary == NULL) { ++failures; return; }
    XLOPER12 cell = {.xltype = xltypeStr};
    XLOPER12 model = {.val.array = {&cell, 1, 1}, .xltype = xltypeMulti};
    error(point(&model, 300, 10000), xlerrValue);
    error(spinodal(&model, 300), xlerrValue);
    error(ancillary(&model, &model, &model, 300), xlerrValue);
}
/* Given a header export without a registration row, fail and name it. */
static unsigned check_exports(void) {
    FILE *file = fopen("capi/include/ricemath_helmholtz.h", "r"); if (file == NULL) { return 1; }
    char line[2048]; unsigned missing = 0; unsigned exports = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char name[128]; if (sscanf(line, "int32_t rm_helmholtz_%127[a-z0-9_]", name) != 1 || strstr(name, "_f32") != NULL || strcmp(name, "error_kind") == 0) { continue; }
        /* The forms of this language come with its own task. */
        const size_t length = strlen(name);
        if ((length > 6 && strcmp(name + length - 6, "_ratio") == 0)
            || (length > 4 && strcmp(name + length - 4, "_i64") == 0)) { continue; }
        char key[136]; (void)snprintf(key, sizeof key, "|%s|", name);
        if (strstr("|reducing_gerg|reducing_lj|mixture_alpha|departure|mixture_alpha_departure|", key) != NULL) { continue; } /* struct arguments: no worksheet cell holds them */
        int found = 0;
        for (size_t i = 0; i < UDF_COUNT; ++i) { if (strcmp(name, expected_registry[i].procedure + 4) == 0) { found = 1; } }
        ++exports;
        if (!found) { fprintf(stderr, "Missing UDF row: rm_helmholtz_%s\n", name); ++missing; }
    }
    (void)fclose(file); return missing + (exports != 47 ? 1U : 0U);
}
/* Given tests/data/uncertain_reference.tsv, the _U functions give value bits of the plain call and the std_dev of the table. */
typedef XLOPER12 *(WINAPI *AncU)(XLOPER12 *, double, double, double, XLOPER12 *, double, double, double);
typedef XLOPER12 *(WINAPI *SurfU)(XLOPER12 *, double, double, XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *MeltU)(double, double, double, double);
typedef XLOPER12 *(WINAPI *WaterOne)(double);
typedef XLOPER12 *(WINAPI *WaterTwo)(double, double);
static int water_ice(const char *name);
static int is_row(const XLOPER12 *r) {
    return r != NULL && r->xltype == xltypeMulti && r->val.array.rows == 1 && r->val.array.columns == 3 && r->val.array.lparray != NULL
        && r->val.array.lparray[0].xltype == xltypeNum && r->val.array.lparray[1].xltype == xltypeNum && r->val.array.lparray[2].xltype == xltypeStr;
}
static int note_is(const XLOPER12 *r, const char *text) { return is_row(r) && same_text(&r->val.array.lparray[2], text); }
/* The note cell holds the near_limit warning as text: it starts with "near_limit". */
static int note_warns(const XLOPER12 *r) {
    static const char word[] = "near_limit";
    if (!is_row(r) || r->val.array.lparray[2].val.str == NULL || r->val.array.lparray[2].val.str[0] < sizeof word - 1) { return 0; }
    for (size_t i = 0; i + 1 < sizeof word; ++i) { if (r->val.array.lparray[2].val.str[i + 1] != (unsigned char)word[i]) { return 0; } }
    return 1;
}
static void row_matches(const XLOPER12 *r, double plain, double std_dev) {
    check(is_row(r));
    if (!is_row(r)) { return; }
    numeric(&r->val.array.lparray[0], plain);
    check(fabs(r->val.array.lparray[1].val.num - std_dev) <= 1e-9 * fabs(std_dev));
    check(note_is(r, "") || note_warns(r));
}
typedef struct { HMODULE dll; XLOPER12 *terms; XLOPER12 *zeros; unsigned anc_rows; unsigned wat_rows; } UncertainCtx;
typedef struct { char kind[16]; char name[64]; double t; double u; double want; } RefRow;
/* Split one reference line into kind, name, t, u, g, want; strtod gives the numbers. */
static int parse_ref(char *line, RefRow *row) {
    char *context = NULL; char *field[6]; size_t n = 0;
    for (char *p = strtok_s(line, " \t\r\n", &context); p != NULL && n < 6; p = strtok_s(NULL, " \t\r\n", &context)) { field[n++] = p; }
    if (n != 6 || strlen(field[0]) >= sizeof row->kind || strlen(field[1]) >= sizeof row->name) { return 0; }
    (void)snprintf(row->kind, sizeof row->kind, "%s", field[0]); (void)snprintf(row->name, sizeof row->name, "%s", field[1]);
    double gradient = 0; double *dest[4] = {&row->t, &row->u, &gradient, &row->want};
    for (size_t i = 0; i < 4; ++i) { char *end = NULL; *dest[i] = strtod(field[2 + i], &end); if (end == field[2 + i] || *end != '\0') { return 0; } }
    return 1;
}
static void ancillary_row(UncertainCtx *c, const RefRow *row) {
    char plain_name[96]; char u_name[96]; (void)snprintf(plain_name, sizeof plain_name, "xll_%s", row->name); (void)snprintf(u_name, sizeof u_name, "xll_%s_u", row->name);
    if (strncmp(row->name, "surface", 7) == 0) {
        Surface p; SurfU f; LOAD_PROC(p, c->dll, plain_name); LOAD_PROC(f, c->dll, u_name); check(p != NULL && f != NULL); if (p == NULL || f == NULL) { return; }
        double plain = p(c->terms, 250, row->t)->val.num; row_matches(f(c->terms, 250, row->t, c->zeros, 0, row->u), plain, row->want);
    } else {
        Ancillary p; AncU f; LOAD_PROC(p, c->dll, plain_name); LOAD_PROC(f, c->dll, u_name); check(p != NULL && f != NULL); if (p == NULL || f == NULL) { return; }
        double plain = p(c->terms, 250, 2.0e6, row->t)->val.num; row_matches(f(c->terms, 250, 2.0e6, row->t, c->zeros, 0, 0, row->u), plain, row->want);
    }
    ++c->anc_rows;
}
static void water_row(UncertainCtx *c, const RefRow *row) {
    if (strncmp(row->name, "melting_pressure_", 17) == 0) {
        WaterTwo p; MeltU f; LOAD_PROC(p, c->dll, "xll_melting_pressure"); LOAD_PROC(f, c->dll, "xll_melting_pressure_u"); check(p != NULL && f != NULL); if (p == NULL || f == NULL) { return; }
        int ice = water_ice(row->name + 17); double plain = p(ice, row->t)->val.num; row_matches(f(ice, row->t, 0, row->u), plain, row->want); ++c->wat_rows;
    } else if (strcmp(row->name, "sublimation_pressure") == 0) {
        WaterOne p; WaterTwo f; LOAD_PROC(p, c->dll, "xll_sublimation_pressure"); LOAD_PROC(f, c->dll, "xll_sublimation_pressure_u"); check(p != NULL && f != NULL); if (p == NULL || f == NULL) { return; }
        double plain = p(row->t)->val.num; row_matches(f(row->t, row->u), plain, row->want); ++c->wat_rows;
    }
}
static void reference_rows(UncertainCtx *c) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r"); check(file != NULL); if (file == NULL) { return; }
    char line[2048]; RefRow row;
    while (fgets(line, sizeof line, file) != NULL) {
        if (!parse_ref(line, &row)) { continue; }
        if (strcmp(row.kind, "anc") == 0) { ancillary_row(c, &row); } else if (strcmp(row.kind, "wat") == 0) { water_row(c, &row); }
    }
    (void)fclose(file); check(c->anc_rows == 48); check(c->wat_rows == 36);
}
static void refusal_rows(UncertainCtx *c, XLOPER12 *zero_cells) {
    XLOPER12 *terms = c->terms; XLOPER12 *zeros = c->zeros; HMODULE dll = c->dll;
    AncU pressure; LOAD_PROC(pressure, dll, "xll_ancillary_pressure_u"); if (pressure == NULL) { ++failures; return; }
    XLOPER12 missing = {.xltype = xltypeMissing};
    Ancillary plain_pressure; LOAD_PROC(plain_pressure, dll, "xll_ancillary_pressure"); if (plain_pressure == NULL) { ++failures; return; }
    const double exact_value = plain_pressure(terms, 250, 2.0e6, 200)->val.num;
    row_matches(pressure(terms, 250, 2.0e6, 200, &missing, 0, 0, 0), exact_value, 0);
    check(note_warns(pressure(terms, 250, 2.0e6, 249.9, zeros, 0, 0, 0.2)));
    error(pressure(terms, 250, 2.0e6, 200, zeros, 0, 0, -1), xlerrNum);
    error(pressure(terms, 250, 2.0e6, 200, zeros, 0, 0, (double)NAN), xlerrNum);
    error(pressure(terms, 250, 2.0e6, 200, zeros, 1, 0, 0.5), xlerrValue);
    error(pressure(terms, 250, 2.0e6, 300, zeros, 0, 0, 0.5), xlerrNum);
    zero_cells[0].val.num = 1; error(pressure(terms, 250, 2.0e6, 200, zeros, 0, 0, 0.5), xlerrValue); zero_cells[0].val.num = 0;
    SurfU jump; LOAD_PROC(jump, dll, "xll_surface_tension_dt_u"); if (jump == NULL) { ++failures; return; }
    XLOPER12 one_cells[2] = {{.val.num = 1.0, .xltype = xltypeNum}, {.val.num = 1.5, .xltype = xltypeNum}};
    XLOPER12 one = {.val.array = {one_cells, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 one_zero_cells[2] = {{.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
    XLOPER12 one_zero = {.val.array = {one_zero_cells, 1, 2}, .xltype = xltypeMulti};
    error(jump(&one, 250, 250, &one_zero, 0, 0.1), xlerrNA);
}
static void uncertain_rows(HMODULE dll) {
    /* Same synthetic terms as tests/uncertain.rs: not a real-fluid model. */
    XLOPER12 cells[6] = {{.val.num = -4.0, .xltype = xltypeNum}, {.val.num = 1.5, .xltype = xltypeNum}, {.val.num = 1.25, .xltype = xltypeNum},
        {.val.num = 2.5, .xltype = xltypeNum}, {.val.num = 0.75, .xltype = xltypeNum}, {.val.num = 1.75, .xltype = xltypeNum}};
    XLOPER12 terms = {.val.array = {cells, 3, 2}, .xltype = xltypeMulti};
    XLOPER12 zero_cells[6] = {{.val.num = 0, .xltype = xltypeNum}, {.xltype = xltypeNil}, {.val.num = 0, .xltype = xltypeNum},
        {.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
    XLOPER12 zeros = {.val.array = {zero_cells, 3, 2}, .xltype = xltypeMulti};
    UncertainCtx ctx = {dll, &terms, &zeros, 0, 0};
    reference_rows(&ctx); refusal_rows(&ctx, zero_cells);
}
/* Given the native stream, every f64 UDF result must preserve bits and errors. */
#include <stdlib.h>
#include <inttypes.h>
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
static unsigned replay(HMODULE dll, const char *path) {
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
static void test_mixture(HMODULE dll) {
    typedef XLOPER12 *(WINAPI *RedFn)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *MixFn)(XLOPER12 *, XLOPER12 *, double, double, double, double);
    typedef XLOPER12 *(WINAPI *DepFn)(XLOPER12 *, XLOPER12 *, double, double);
    typedef XLOPER12 *(WINAPI *MixDepFn)(XLOPER12 *, XLOPER12 *, double, double, XLOPER12 *, double, double);
    RedFn rg; RedFn rl; MixFn ma; DepFn dep; MixDepFn mad;
    LOAD_PROC(rg, dll, "xll_reducing_gerg"); LOAD_PROC(rl, dll, "xll_reducing_lj");
    LOAD_PROC(ma, dll, "xll_mixture_alpha"); LOAD_PROC(dep, dll, "xll_departure");
    LOAD_PROC(mad, dll, "xll_mixture_alpha_departure");
    if (rg == NULL || rl == NULL || ma == NULL || dep == NULL || mad == NULL) { ++failures; return; }
    const double xv[] = {0.25, 0.75};
    const double pv[] = {200, 8000, 300, 5000};
    const double gv[] = {1.25, 0.875, 0.75, 1.125};
    const double lv[] = {-12.5, 0.0000152587890625};
    const double cv[] = {2, 200, 8000, 1, -2, 2.5, 0, 0, 1, 0, 0, -0.5, 1, 1.25, 0, 0, 300, 5000, 1, -2, 2.5, 0, 0, 1, 0, 0, -0.5, 1, 1.25, 0, 0};
    const double dv[] = {1, 0.75, 1, 1, -0.5, 1, 1.25, 0, 0, 0.25, 2, 0.5, 1, 0.5, 0.5, 0.5};
    XLOPER12 xc[2]; XLOPER12 pc[4]; XLOPER12 gc[4]; XLOPER12 lc[2]; XLOPER12 cc[31]; XLOPER12 dc[16];
    XLOPER12 xr = replay_range(xv, 2, 1, xc); XLOPER12 pr = replay_range(pv, 4, 2, pc);
    XLOPER12 gr = replay_range(gv, 4, 4, gc); XLOPER12 lr = replay_range(lv, 2, 2, lc);
    XLOPER12 cr = replay_range(cv, 31, 1, cc); XLOPER12 dr = replay_range(dv, 16, 1, dc);
    const rm_helmholtz_pure_critical pure[2] = {{200, 8000}, {300, 5000}};
    const rm_helmholtz_gerg_pair gp = {1.25, 0.875, 0.75, 1.125};
    const rm_helmholtz_lj_pair lp = {-12.5, 0.0000152587890625};
    double a[2] = {0}; double b[2] = {0}; rm_helmholtz_reducing r = {0};
    check(rm_helmholtz_reducing_gerg(xv, pure, 2, &gp, 1, a, b, &r, NULL) == 0);
    const double want_rg[] = {r.t_r, r.rho_r, a[0], a[1], b[0], b[1]};
    check(replay_equal(rg(&xr, &pr, &gr), want_rg, 6, 0));
    check(rm_helmholtz_reducing_lj(xv, pure, 2, &lp, 1, a, b, &r, NULL) == 0);
    const double want_rl[] = {r.t_r, r.rho_r, a[0], a[1], b[0], b[1]};
    check(replay_equal(rl(&xr, &pr, &lr), want_rl, 6, 0));
    const rm_helmholtz_power_term pw = {-0.5, 1, 1.25, 0, 0};
    const rm_helmholtz_gerg_term gg = {0.25, 2, 0.5, 1, 0.5, 0.5, 0.5};
    const rm_helmholtz_component comps[2] = {
        {pure[0], {1, -2, 2.5, NULL, 0, NULL, 0}, {&pw, 1, NULL, 0, NULL, 0}},
        {pure[1], {1, -2, 2.5, NULL, 0, NULL, 0}, {&pw, 1, NULL, 0, NULL, 0}},
    };
    const rm_helmholtz_reducing red = {275, 5500};
    const rm_helmholtz_departure_pair dp = {0.75, &pw, 1, &gg, 1};
    rm_helmholtz_mixture_values mv = {0}; rm_helmholtz_derivs md = {0};
    check(rm_helmholtz_mixture_alpha(xv, comps, 2, &red, 0.5, 1.25, a, b, &mv, NULL) == 0);
    const double want_ma[] = {mv.ideal.a, mv.ideal.a_d, mv.ideal.a_t, mv.ideal.a_dd, mv.ideal.a_dt, mv.ideal.a_tt, mv.residual.a, mv.residual.a_d, mv.residual.a_t, mv.residual.a_dd, mv.residual.a_dt, mv.residual.a_tt, a[0], a[1], b[0], b[1]};
    check(replay_equal(ma(&xr, &cr, 275, 5500, 0.5, 1.25), want_ma, 16, 0));
    check(rm_helmholtz_departure(xv, 2, &dp, 1, 0.5, 1.25, a, &md, NULL) == 0);
    const double want_dep[] = {md.a, md.a_d, md.a_t, md.a_dd, md.a_dt, md.a_tt, a[0], a[1]};
    check(replay_equal(dep(&xr, &dr, 0.5, 1.25), want_dep, 8, 0));
    check(rm_helmholtz_mixture_alpha_departure(xv, comps, 2, &red, 0.5, 1.25, a, b, &mv, &dp, 1, NULL) == 0);
    const double want_mad[] = {mv.ideal.a, mv.ideal.a_d, mv.ideal.a_t, mv.ideal.a_dd, mv.ideal.a_dt, mv.ideal.a_tt, mv.residual.a, mv.residual.a_d, mv.residual.a_t, mv.residual.a_dd, mv.residual.a_dt, mv.residual.a_tt, a[0], a[1], b[0], b[1]};
    check(replay_equal(mad(&xr, &cr, 275, 5500, &dr, 0.5, 1.25), want_mad, 16, 0));
    error(dep(&xr, &dr, -1, 1.25), xlerrNum);
}
/* Given the guide, check registered names and the example through XLL exports. */
typedef XLOPER12 *(WINAPI *DocDerivs)(XLOPER12 *, double, double);
static int doc_result(char *line, size_t capacity, const char *name, const XLOPER12 *value, int derivative) {
    if (value == NULL) { return 0; }
    if (value->xltype == xltypeErr && value->val.err == xlerrNum) {
        (void)snprintf(line, capacity, "%s = #NUM!", name); return 1;
    }
    if (derivative) {
        if (value->xltype != xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != 6 || value->val.array.lparray == NULL) { return 0; }
        value = value->val.array.lparray;
    }
    if (value->xltype != xltypeNum) { return 0; }
    (void)snprintf(line, capacity, "%s = %.12g", name, value->val.num); return 1;
}
static unsigned doc_example(HMODULE dll, char lines[4][160]) {
    Ancillary pressure; DocDerivs ideal; DocDerivs power;
    LOAD_PROC(pressure, dll, "xll_ancillary_pressure");
    LOAD_PROC(ideal, dll, "xll_alpha0"); LOAD_PROC(power, dll, "xll_power_terms");
    if (pressure == NULL || ideal == NULL || power == NULL) { return 1; }
    /* Synthetic caller data, not a fluid coefficient set or oracle fixture. */
    XLOPER12 anc_cells[] = {{.val.num = 0.125, .xltype = xltypeNum}, {.val.num = 1.5, .xltype = xltypeNum}};
    XLOPER12 ideal_cells[] = {{.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum},
        {.val.num = 2.5, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
    XLOPER12 power_cells[] = {{.val.num = 0.125, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum},
        {.val.num = 1.5, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum}};
    XLOPER12 anc = {.val.array = {anc_cells, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 id = {.val.array = {ideal_cells, 5, 1}, .xltype = xltypeMulti};
    XLOPER12 pw = {.val.array = {power_cells, 1, 5}, .xltype = xltypeMulti};
    int valid = doc_result(lines[0], sizeof lines[0], "HELMHOLTZ.ANCILLARY_PRESSURE", pressure(&anc, 400, 200, 300), 0);
    valid &= doc_result(lines[1], sizeof lines[1], "HELMHOLTZ.ALPHA0 (a)", ideal(&id, 0.5, 1.25), 1);
    valid &= doc_result(lines[2], sizeof lines[2], "HELMHOLTZ.POWER_TERMS (a)", power(&pw, 0.5, 1.25), 1);
    const XLOPER12 *bad = pressure(&anc, 0, 200, 300);
    if (bad == NULL || bad->xltype != xltypeErr || bad->val.err != xlerrNum) { return 1; }
    valid &= doc_result(lines[3], sizeof lines[3], "HELMHOLTZ.ANCILLARY_PRESSURE (invalid t_crit)", bad, 0);
    if (!valid) { fprintf(stderr, "XLL documentation example returned an unexpected type\n"); return 1; }
    for (size_t i = 0; i < 4; ++i) { puts(lines[i]); }
    return 0;
}
static void doc_trim(char *line) { line[strcspn(line, "\r\n")] = '\0'; }
static unsigned doc_block(FILE *file, char expected[4][160]) {
    char line[2048];
    if (fgets(line, sizeof line, file) == NULL) { return 1; }
    doc_trim(line);
    if (strcmp(line, "```text") != 0) { fprintf(stderr, "XLL example: expected ```text, got: %s\n", line); return 1; }
    for (size_t i = 0; i < 5; ++i) {
        const char *want = i < 4 ? expected[i] : "```";
        if (fgets(line, sizeof line, file) == NULL) { line[0] = '\0'; }
        doc_trim(line);
        if (strcmp(line, want) != 0) {
            fprintf(stderr, "XLL example line %llu differs:\nexpected: %s\nactual:   %s\n", (unsigned long long)(i + 1), want, line); return 1;
        }
    }
    return 0;
}
static unsigned check_document(HMODULE dll) {
    char example[4][160]; unsigned errors = doc_example(dll, example);
    if (errors != 0) { return errors; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "Missing XLL document: docs/excel-xll.md\n"); return 1; }
    char line[2048]; unsigned listed[UDF_COUNT] = {0}; unsigned blocks = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        for (size_t i = 0; i < UDF_COUNT; ++i) {
            char cell[160]; (void)snprintf(cell, sizeof cell, "| `%s` |", expected_registry[i].name);
            if (strncmp(line, cell, strlen(cell)) == 0) { ++listed[i]; }
        }
        doc_trim(line);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) { ++blocks; errors += doc_block(file, example); }
        if (strstr(line, "TODO") != NULL) { fprintf(stderr, "XLL document contains TODO: %s\n", line); ++errors; }
    }
    if (ferror(file) != 0) { ++errors; }
    (void)fclose(file);
    if (blocks != 1) { fprintf(stderr, "XLL document needs exactly one example block\n"); ++errors; }
    for (size_t i = 0; i < UDF_COUNT; ++i) {
        if (listed[i] != 1) { fprintf(stderr, "XLL document needs one function row: %s\n", expected_registry[i].name); ++errors; }
    }
    return errors;
}
/* Given independent generated water rows, worksheet calls preserve their bounds. */
#include <math.h>
#include <stdlib.h>

typedef XLOPER12 *(WINAPI *WaterOne)(double);
typedef XLOPER12 *(WINAPI *WaterTwo)(double, double);
typedef XLOPER12 *(WINAPI *WaterFour)(double, double, double, double);
typedef XLOPER12 *(WINAPI *WaterCritical)(double, double, XLOPER12 *);

static void water_close(const XLOPER12 *value, double expected, double rel) {
    check(value != NULL && value->xltype == xltypeNum);
    if (value != NULL && value->xltype == xltypeNum) {
        check(fabs(value->val.num - expected) <= rel * fabs(expected));
    }
}
static size_t water_fields(char *line, char **fields, size_t limit) {
    size_t count = 0;
    for (char *token = strtok(line, "\t\r\n"); token != NULL && count < limit;
         token = strtok(NULL, "\t\r\n")) { fields[count++] = token; }
    return count;
}
static void water_transport_check(const XLOPER12 *result, char **fields, int conductivity) {
    size_t col = conductivity ? 8U : 5U; double rel = strtod(fields[col + 2], NULL);
    water_close(result, strtod(fields[col], NULL), rel);
    water_close(result, strtod(fields[col + 1], NULL), rel);
}
static void water_transport_row(char **fields, int conductivity, WaterTwo base,
    WaterFour enhanced_mu, WaterCritical enhanced_lambda) {
    double t = strtod(fields[1], NULL); double rho = strtod(fields[2], NULL);
    if (strstr(fields[0], "enhanced") == NULL) {
        water_transport_check(base(t, rho), fields, conductivity); return;
    }
    if (!conductivity) {
        water_transport_check(enhanced_mu(t, rho, strtod(fields[3], NULL), strtod(fields[4], NULL)), fields, conductivity); return;
    }
    double values[5]; XLOPER12 cells[5];
    for (size_t i = 0; i < 5; ++i) { values[i] = strtod(fields[i + 3], NULL); }
    XLOPER12 input = replay_range(values, 5, 1, cells);
    const XLOPER12 result = *enhanced_lambda(t, rho, &input);
    water_transport_check(&result, fields, conductivity);
}
static void water_transport(HMODULE dll, int conductivity) {
    WaterTwo base; WaterFour enhanced_mu; WaterCritical enhanced_lambda;
    LOAD_PROC(base, dll, conductivity ? "xll_water_conductivity" : "xll_water_viscosity");
    LOAD_PROC(enhanced_mu, dll, "xll_water_viscosity_enhanced");
    LOAD_PROC(enhanced_lambda, dll, "xll_water_conductivity_enhanced");
    check(base != NULL && enhanced_mu != NULL && enhanced_lambda != NULL);
    if (base == NULL || enhanced_mu == NULL || enhanced_lambda == NULL) { return; }
    FILE *file = fopen(conductivity ? "tests/data/water_conductivity.tsv" : "tests/data/water_viscosity.tsv", "r");
    check(file != NULL); if (file == NULL) { return; }
    char line[2048]; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
        char *fields[12]; size_t count = water_fields(line, fields, 12);
        check(count == (conductivity ? 12U : 9U)); if (count != (conductivity ? 12U : 9U)) { continue; }
        water_transport_row(fields, conductivity, base, enhanced_mu, enhanced_lambda); ++rows;
    }
    (void)fclose(file); check(rows > 10);
    error(base(0, 0), xlerrNum); error(enhanced_mu(0, 0, 0, 0), xlerrNum);
    const double values[5] = {0, 1, 1, 0, 0}; XLOPER12 cells[5];
    XLOPER12 input = replay_range(values, 5, 1, cells);
    error(enhanced_lambda(1, 0, &input), xlerrNum);
}
static int water_ice(const char *name) {
    const char *forms[] = {"Ih", "III", "V", "VI", "VII"};
    for (int i = 0; i < 5; ++i) { if (strcmp(name, forms[i]) == 0) { return i; } }
    return 0;
}
static void water_melting_row(char **fields, WaterTwo melt, WaterOne range, WaterOne sub) {
    int ice = water_ice(fields[1]);
        double t = strtod(fields[2], NULL); XLOPER12 *result;
        if (strcmp(fields[0], "melting_range") == 0) {
            result = range(ice); check(result != NULL && result->xltype == xltypeMulti);
            if (result == NULL || result->xltype != xltypeMulti) { return; }
            result = &result->val.array.lparray[t == 0 ? 0 : 1];
        } else if (strcmp(fields[0], "melting_pressure") == 0) { result = melt(ice, t); }
        else { result = sub(t); }
        if (strcmp(fields[3], "-") != 0) { error(result, xlerrNum); }
        else { double rel = strcmp(fields[0], "melting_range") == 0 ? 1e-6 : strtod(fields[5], NULL); water_close(result, strtod(fields[4], NULL), rel); }
}
static void water_melting(HMODULE dll) {
    WaterTwo melt; WaterOne range; WaterOne sub;
    LOAD_PROC(melt, dll, "xll_melting_pressure"); LOAD_PROC(range, dll, "xll_melting_range");
    LOAD_PROC(sub, dll, "xll_sublimation_pressure");
    check(melt != NULL && range != NULL && sub != NULL);
    if (melt == NULL || range == NULL || sub == NULL) { return; }
    FILE *file = fopen("tests/data/water_melting.tsv", "r"); check(file != NULL); if (file == NULL) { return; }
    char line[2048]; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
        char *fields[7]; if (water_fields(line, fields, 7) != 7) { check(0); continue; }
        water_melting_row(fields, melt, range, sub);
        ++rows;
    }
    (void)fclose(file); check(rows > 70); error(range(-1), xlerrNum); error(melt(.5, 260), xlerrNum);
}
static void water_tests(HMODULE dll) {
    unsigned before = failures;
    water_transport(dll, 0); if (failures != before) { fprintf(stderr, "Water viscosity: %u failures\n", failures - before); }
    before = failures;
    water_transport(dll, 1); if (failures != before) { fprintf(stderr, "Water conductivity: %u failures\n", failures - before); }
    before = failures;
    water_melting(dll); if (failures != before) { fprintf(stderr, "Water melting: %u failures\n", failures - before); }
}

static void water_shown(const char *label, double value) {
    char expected[160]; (void)snprintf(expected, sizeof expected, "%s = %.12g", label, value);
    FILE *file = fopen("docs/excel-xll.md", "r"); check(file != NULL); if (file == NULL) { return; }
    char line[2048]; int found = 0;
    while (fgets(line, sizeof line, file) != NULL) { if (strstr(line, expected) != NULL) { found = 1; } }
    (void)fclose(file); if (!found) { fprintf(stderr, "Missing water example: %s\n", expected); } check(found);
}
static void water_examples(HMODULE dll) {
    WaterTwo mu; WaterFour mue; WaterTwo lambda; WaterCritical lambdae;
    WaterTwo melt; WaterOne range; WaterOne sub;
    LOAD_PROC(mu, dll, "xll_water_viscosity"); LOAD_PROC(mue, dll, "xll_water_viscosity_enhanced");
    LOAD_PROC(lambda, dll, "xll_water_conductivity"); LOAD_PROC(lambdae, dll, "xll_water_conductivity_enhanced");
    LOAD_PROC(melt, dll, "xll_melting_pressure"); LOAD_PROC(range, dll, "xll_melting_range"); LOAD_PROC(sub, dll, "xll_sublimation_pressure");
    check(mu != NULL && mue != NULL && lambda != NULL && lambdae != NULL && melt != NULL && range != NULL && sub != NULL);
    if (mu == NULL || mue == NULL || lambda == NULL || lambdae == NULL || melt == NULL || range == NULL || sub == NULL) { return; }
    water_shown("viscosity", mu(298.15, 998)->val.num);
    water_shown("enhanced viscosity", mue(298.15, 998, 0, 0)->val.num);
    water_shown("conductivity", lambda(298.15, 998)->val.num);
    const double values[5] = {4200, 4000, .001, 0, 0}; XLOPER12 cells[5];
    XLOPER12 input = replay_range(values, 5, 1, cells);
    water_shown("enhanced conductivity", lambdae(298.15, 998, &input)->val.num);
    water_shown("melting pressure", melt(0, 260)->val.num);
    const XLOPER12 *bounds = range(0); check(bounds->xltype == xltypeMulti);
    if (bounds->xltype == xltypeMulti) {
        water_shown("melting lower", bounds->val.array.lparray[0].val.num);
        water_shown("melting upper", bounds->val.array.lparray[1].val.num);
    }
    water_shown("sublimation pressure", sub(230)->val.num);
}

int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 2; }
    Lifecycle open; LOAD_PROC(open, dll, "xlAutoOpen");
    Lifecycle close; LOAD_PROC(close, dll, "xlAutoClose");
    Manager manager; LOAD_PROC(manager, dll, "xlAddInManagerInfo12");
    if (open == NULL || close == NULL || manager == NULL) { return 2; }
    check(open() == 1); check(registrations == UDF_COUNT);
    for (size_t i = 0; i < UDF_COUNT; ++i) { check(seen[i] == 1); check(GetProcAddress(dll, expected_registry[i].procedure) != NULL); }
    XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(same_text(manager(&action), "ricemath helmholtz"));
    action.val.num = 0; error(manager(&action), xlerrValue);
    action.xltype = xltypeInt; action.val.w = 1; check(same_text(manager(&action), "ricemath helmholtz"));
    /* Given the linked library, when VERSION runs twice, then its text matches the C version. */
    typedef XLOPER12 *(WINAPI *Version)(void);
    Version version; LOAD_PROC(version, dll, "xll_version");
    check(version != NULL);
    if (version != NULL) {
        check(same_text(version(), rm_helmholtz_version()));
        check(same_text(version(), rm_helmholtz_version()));
    }
    test_ancillary_pressure(dll); test_ancillary_liquid_density(dll); test_ancillary_vapor_density(dll); test_surface_tension(dll); test_critical_shapes(dll); test_mixture(dll);
    failures += check_exports();
    water_tests(dll);
    uncertain_rows(dll);
    water_examples(dll);
    failures += check_document(dll);
    if (strcmp(argv[2], "--docs") != 0) { failures += replay(dll, argv[2]); }
    check(frees > 1); check(close() == 1);
    fail_register = 1; check(open() == 0);
    check(FreeLibrary(dll) != 0);
    printf("XLL: %u registrations; %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
