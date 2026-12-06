/* Fixed-interface MEX gateway. Copyright (c) 2026 Kevin J. Rice */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <mex.h>
#include "ricemath_helmholtz.h"

enum fixed_kind { FIXED_NONE, FIXED_ERROR_KIND, FIXED_ERROR_KIND_NAME, FIXED_VERSION };
struct entry { const char *name; int argc; enum fixed_kind kind; mxArray *(*call)(const mxArray *[]); };

static void invalid(const char *reason)
{
    mexErrMsgIdAndTxt("ricemath:helmholtz:invalid_input", "%s", reason);
}

/* Convert one input to a full real double array; any other input is invalid. */
static mxArray *real_input(const mxArray *input, const char *what)
{
    if (!mxIsNumeric(input) || mxIsComplex(input) || mxIsSparse(input)) {
        invalid(what);
        return NULL;
    }
    if (mxIsDouble(input)) {
        return mxDuplicateArray(input);
    }
    mxArray *converted = NULL;
    mxArray *slot = mxDuplicateArray(input);
    const int failed = mexCallMATLAB(1, &converted, 1, &slot, "double");
    mxDestroyArray(slot);
    if (failed != 0 || converted == NULL) {
        invalid(what);
        return NULL;
    }
    return converted;
}
/* A scalar argument; NaN and infinities reach the C function, which judges them. */
static double scalar_arg(const mxArray *input)
{
    mxArray *converted = real_input(input, "argument must be a full real numeric value");
    if (mxGetNumberOfElements(input) != 1) {
        invalid("argument must be a real scalar");
        return 0.0;
    }
    const double value = mxGetPr(converted)[0];
    mxDestroyArray(converted);
    return value;
}

/* A term table: an empty array or a rows-by-cols real matrix with at most MAX_TERMS rows. */
static const double *table_arg(const mxArray *input, size_t cols, size_t *rows, mxArray **holder)
{
    *holder = real_input(input, "term table must be a full real numeric matrix");
    *rows = 0;
    if (mxGetNumberOfElements(input) == 0) {
        return NULL;
    }
    if (mxGetNumberOfDimensions(input) != 2 || mxGetN(input) != cols ||
        mxGetM(input) > RM_HELMHOLTZ_MAX_TERMS) {
        invalid("term table has the wrong number of columns or more than 64 rows");
        return NULL;
    }
    *rows = mxGetM(input);
    return mxGetPr(*holder);
}
static uint32_t u32_field(double value)
{
    if (!(value >= 0.0 && value <= 4294967295.0) || trunc(value) != value) {
        invalid("integer term field out of range");
        return 0U;
    }
    return (uint32_t)value;
}
/* Turn a nonzero C code into an error. The message holds the C detail for the call helper. */
static void check_code(int32_t code, const rm_helmholtz_error_detail *detail)
{
    if (code != 0) {
        char identifier[64];
        char text[512];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:helmholtz:%s",
                       rm_helmholtz_error_kind_name(rm_helmholtz_error_kind(code)));
        (void)snprintf(text, sizeof(text), "RM_STATUS\t%d\t%u\t%llu\t%llu\t%llu\t%.17g\t%.17g\t%s\t%s",
                       (int)code, (unsigned)detail->set, (unsigned long long)detail->expected,
                       (unsigned long long)detail->found, (unsigned long long)detail->index,
                       detail->expected_value, detail->found_value, detail->field, detail->reason);
        mexErrMsgIdAndTxt(identifier, "%s", text);
    }
}
static mxArray *single_scalar(float value)
{
    mxArray *result = mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL);
    *(float *)mxGetData(result) = value;
    return result;
}
/* Allocations used by nested coefficient slices are reclaimed on MEX return or error. */
static const mxArray *struct_field(const mxArray *input, const char *name)
{
    if (!mxIsStruct(input) || mxGetNumberOfElements(input) != 1) {
        invalid("argument must be a scalar struct");
        return NULL;
    }
    const mxArray *field = mxGetField(input, 0, name);
    if (field == NULL) {
        invalid("missing C struct field");
    }
    return field;
}
static int32_t i32_arg(const mxArray *input)
{
    const double value = scalar_arg(input);
    if (!(value >= -2147483648.0 && value <= 2147483647.0) || trunc(value) != value) {
        invalid("integer argument out of range");
        return 0;
    }
    return (int32_t)value;
}
#include "ricemath_helmholtz_mex_calls.h"

static const struct entry entries[] = {
#include "ricemath_helmholtz_mex_table.h"
};

static mxArray *evaluate(const struct entry *entry, const mxArray *input)
{
    if (entry->kind == FIXED_VERSION) {
        return mxCreateString(rm_helmholtz_version());
    }
    mxArray *converted = real_input(input, "code must be a full real numeric array of int32 values");
    const size_t count = mxGetNumberOfElements(input);
    const double *values = mxGetPr(converted);
    for (size_t idx = 0; idx < count; ++idx) {
        if (!isfinite(values[idx]) || values[idx] < -2147483648.0 ||
            values[idx] > 2147483647.0 || trunc(values[idx]) != values[idx]) {
            mxDestroyArray(converted);
            invalid("code must contain finite integers in the int32 range");
            return NULL;
        }
    }
    const int text = entry->kind == FIXED_ERROR_KIND_NAME;
    mxArray *result = text ? mxCreateCellArray(mxGetNumberOfDimensions(input), mxGetDimensions(input)) :
        mxCreateNumericArray(mxGetNumberOfDimensions(input), mxGetDimensions(input), mxINT32_CLASS, mxREAL);
    for (size_t idx = 0; idx < count; ++idx) {
        const int32_t code = (int32_t)values[idx];
        if (text) {
            mxSetCell(result, (mwIndex)idx, mxCreateString(rm_helmholtz_error_kind_name(code)));
        } else {
            int32_t *out = mxGetData(result);
            out[idx] = rm_helmholtz_error_kind(code);
        }
    }
    mxDestroyArray(converted);
    if (text && count == 1) {
        mxArray *scalar = mxDuplicateArray(mxGetCell(result, 0));
        mxDestroyArray(result);
        return scalar;
    }
    return result;
}
static mxArray *function_names(void)
{
    mxArray *result = mxCreateCellMatrix(sizeof(entries) / sizeof(entries[0]), 1);
    for (size_t idx = 0; idx < sizeof(entries) / sizeof(entries[0]); ++idx) {
        mxSetCell(result, (mwIndex)idx, mxCreateString(entries[idx].name));
    }
    return result;
}
static const struct entry *find_entry(const char *name)
{
    for (size_t idx = 0; idx < sizeof(entries) / sizeof(entries[0]); ++idx) {
        if (strcmp(name, entries[idx].name) == 0) {
            return &entries[idx];
        }
    }
    return NULL;
}

static mxArray *dispatch(const char *name, int nrhs, const mxArray *prhs[])
{
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        return function_names();
    }
    const struct entry *entry = find_entry(name);
    if (entry == NULL) {
        return NULL;
    }
    if (nrhs != entry->argc + 1) {
        invalid("wrong number of arguments");
        return NULL;
    }
    return entry->call != NULL ? entry->call(prhs) : evaluate(entry, nrhs > 1 ? prhs[1] : NULL);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1 ||
        mxGetString(prhs[0], name, sizeof(name)) != 0 ||
        strlen(name) != mxGetNumberOfElements(prhs[0])) {
        invalid("expected a function name and at most one output");
        return;
    }
    mxArray *result = dispatch(name, nrhs, prhs);
    if (result == NULL) {
        invalid("unknown fixed-interface function");
    } else if (nlhs == 1) {
        plhs[0] = result;
    } else {
        mxDestroyArray(result);
    }
}
