/* Given a console Excel host, verify registration and the four ancillary exports. */
#include "xll_abi.h"
#include "ricemath_helmholtz.h"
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
static unsigned seen[4];
static int fail_register;
static int same_text(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static void check(int condition) { if (!condition) { ++failures; } }
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {7, 'h', 'o', 's', 't', '.', 'e', 'x'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { ++failures; return 1; }
    ++registrations;
    check(same_text(args[6], "ricemath helmholtz"));
#define UDF(name, id, shape, help) \
    if (same_text(args[3], "HELMHOLTZ." #id)) { \
        ++seen[shape##_INDEX_##name]; \
        check(same_text(args[1], "xll_" #name)); \
        check(same_text(args[2], shape##_EXPECT)); check(same_text(args[9], help)); \
    }
#define ANC_EXPECT "QQBBB$"
#define SURF_EXPECT "QQBB$"
#define ANC_INDEX_ancillary_pressure 0
#define ANC_INDEX_ancillary_liquid_density 1
#define ANC_INDEX_ancillary_vapor_density 2
#define SURF_INDEX_surface_tension 3
#include "udf_list.h"
#undef UDF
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
#define UDF(name, id, shape, help) TEST_##shape(name)
#include "udf_list.h"
#undef UDF
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 2; }
    Lifecycle open; LOAD_PROC(open, dll, "xlAutoOpen");
    Lifecycle close; LOAD_PROC(close, dll, "xlAutoClose");
    Manager manager; LOAD_PROC(manager, dll, "xlAddInManagerInfo12");
    if (open == NULL || close == NULL || manager == NULL) { return 2; }
    check(open() == 1); check(registrations == 4);
    for (size_t i = 0; i < 4; ++i) { check(seen[i] == 1); }
    XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(same_text(manager(&action), "ricemath helmholtz"));
    action.val.num = 0; error(manager(&action), xlerrValue);
    action.xltype = xltypeInt; action.val.w = 1; check(same_text(manager(&action), "ricemath helmholtz"));
#define UDF(name, id, shape, help) test_##name(dll);
#include "udf_list.h"
#undef UDF
    check(frees > 1); check(close() == 1);
    fail_register = 1; check(open() == 0);
    check(FreeLibrary(dll) != 0);
    printf("XLL: %u registrations; %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
