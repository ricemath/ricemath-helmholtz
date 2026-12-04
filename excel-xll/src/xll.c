#include "xll_abi.h"
#include "ricemath_helmholtz.h"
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
static int read_terms(XLOPER12 *input, rm_helmholtz_ancillary_term *terms, size_t *len) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (excel == NULL || input == NULL || excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return 0; }
    int valid = (multi.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && multi.val.array.columns == 2 &&
        multi.val.array.rows >= 0 && multi.val.array.rows <= RM_HELMHOLTZ_MAX_TERMS &&
        (multi.val.array.rows == 0 || multi.val.array.lparray != NULL);
    if (valid) {
        *len = (size_t)multi.val.array.rows;
        for (size_t i = 0; i < *len; ++i) {
            const XLOPER12 *n = &multi.val.array.lparray[i * 2]; const XLOPER12 *t = &multi.val.array.lparray[i * 2 + 1];
            if (n->xltype != xltypeNum || t->xltype != xltypeNum) { valid = 0; break; }
            terms[i].n = n->val.num; terms[i].t = t->val.num;
        }
    }
    XLOPER12 *owned[] = {&multi};
    (void)excel12v(xlFree, NULL, 1, owned);
    return valid;
}
#define EXPORT __declspec(dllexport)
typedef int32_t (*AncillaryFunction)(const rm_helmholtz_ancillary_term *, size_t, double, double, double, double *, rm_helmholtz_error_detail *);
typedef int32_t (*SurfaceFunction)(const rm_helmholtz_ancillary_term *, size_t, double, double, double *, rm_helmholtz_error_detail *);
static XLOPER12 *call_ancillary(AncillaryFunction function, XLOPER12 *input, double tc, double xc, double t) {
    rm_helmholtz_ancillary_term terms[RM_HELMHOLTZ_MAX_TERMS]; size_t len = 0; double value = 0;
    if (!read_terms(input, terms, &len)) { return error_result(xlerrValue); }
    int32_t code = function(terms, len, tc, xc, t, &value, NULL); return finish(code, value);
}
static XLOPER12 *call_surface(SurfaceFunction function, XLOPER12 *input, double tc, double t) {
    rm_helmholtz_ancillary_term terms[RM_HELMHOLTZ_MAX_TERMS]; size_t len = 0; double value = 0;
    if (!read_terms(input, terms, &len)) { return error_result(xlerrValue); }
    int32_t code = function(terms, len, tc, t, &value, NULL); return finish(code, value);
}
#define MAKE_ANC(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *input, double tc, double xc, double t); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *input, double tc, double xc, double t) { \
        return call_ancillary(rm_helmholtz_##name, input, tc, xc, t); \
    }
#define MAKE_SURF(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *input, double tc, double t); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *input, double tc, double t) { \
        return call_surface(rm_helmholtz_##name, input, tc, t); \
    }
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
    const char *strings[] = {procedure, types, name, "terms,t_crit,critical_value,t", "1", "ricemath helmholtz", "", "", help};
    XCHAR buffers[9][256]; XLOPER12 values[9]; XLOPER12 registered = {0}; XLOPER12 *args[10];
    args[0] = module;
    for (size_t i = 0; i < 9; ++i) { text(&values[i], buffers[i], strings[i]); args[i + 1] = &values[i]; }
    /* macro_type is numeric; surface tension has three input names. */
    values[4].xltype = xltypeNum; values[4].val.num = 1;
    if (strcmp(types, SURF_TYPE) == 0) { text(&values[3], buffers[3], "terms,t_crit,t"); }
    return excel12v(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype == xltypeNum;
}
EXPORT int WINAPI xlAutoOpen(void);
EXPORT int WINAPI xlAutoOpen(void) {
    LOAD_PROC(excel, GetModuleHandleW(NULL), "MdCallBack12");
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok = register_udf(&module, "xll_" #name, shape##_TYPE, "HELMHOLTZ." #id, help) && ok;
#include "udf_list.h"
#undef UDF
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
