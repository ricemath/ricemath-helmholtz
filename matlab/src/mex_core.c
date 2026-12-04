/* Fixed-interface MEX gateway. Copyright (c) 2026 Kevin J. Rice */
#include <math.h>
#include <string.h>
#include <mex.h>
#include "ricemath_helmholtz.h"

enum fixed_kind { FIXED_ERROR_KIND, FIXED_ERROR_KIND_NAME, FIXED_VERSION };
struct entry { const char *name; int argc; enum fixed_kind kind; };
static const struct entry entries[] = {
#include "ricemath_helmholtz_mex_table.h"
};

static void invalid(const char *reason)
{
    mexErrMsgIdAndTxt("ricemath:helmholtz:invalid_input", "%s", reason);
}

static mxArray *evaluate(const struct entry *entry, const mxArray *input)
{
    if (entry->kind == FIXED_VERSION) {
        return mxCreateString(rm_helmholtz_version());
    }
    if (!mxIsNumeric(input) || mxIsComplex(input) || mxIsSparse(input)) {
        invalid("code must be a full real numeric array of int32 values");
        return NULL;
    }
    mxArray *converted = NULL;
    mxArray *slot = mxDuplicateArray(input);
    const int failed = mexCallMATLAB(1, &converted, 1, &slot, "double");
    mxDestroyArray(slot);
    if (failed != 0 || converted == NULL) {
        invalid("code could not be converted to double");
        return NULL;
    }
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

static mxArray *dispatch(const char *name, int nrhs, const mxArray *prhs[])
{
    mxArray *result = NULL;
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        result = mxCreateCellMatrix(sizeof(entries) / sizeof(entries[0]), 1);
        for (size_t idx = 0; idx < sizeof(entries) / sizeof(entries[0]); ++idx) {
            mxSetCell(result, (mwIndex)idx, mxCreateString(entries[idx].name));
        }
    } else {
        for (size_t idx = 0; idx < sizeof(entries) / sizeof(entries[0]); ++idx) {
            if (strcmp(name, entries[idx].name) == 0) {
                if (nrhs != entries[idx].argc + 1) {
                    invalid("wrong number of arguments");
                    return NULL;
                }
                result = evaluate(&entries[idx], nrhs > 1 ? prhs[1] : NULL);
                return result;
            }
        }
    }
    return result;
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
