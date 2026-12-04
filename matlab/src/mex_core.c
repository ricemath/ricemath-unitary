/* C library dispatch. Copyright (c) 2026 Kevin J. Rice. */
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_unitary.h"
typedef mxArray *(*Call)(const mxArray *const *, mxArray **);
typedef struct { const char *name; size_t nargs; Call wide; Call narrow; } Binding;
static void require_size(const mxArray *value, size_t count) {
    if ((!mxIsDouble(value) && !mxIsSingle(value)) || mxIsSparse(value) || mxGetNumberOfElements(value) != count) { mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "Expected a full single/double array of %zu entries", count); }
}
static void require_real(const mxArray *value, size_t count) { require_size(value, count); if (mxIsComplex(value)) { mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "Expected real input"); } }
static double number(const mxArray *value, size_t index, int imaginary) {
    const void *data = imaginary != 0 ? mxGetImagData(value) : mxGetData(value);
    if (data == NULL) { return 0.0; }
    return mxIsSingle(value) ? (double)((const float *)data)[index] : ((const double *)data)[index];
}
static size_t dimension(const mxArray *value) {
    require_real(value, 1);
    const double d = number(value, 0, 0);
    if (!(d >= 1.0 && d <= RM_UNITARY_MAX_DIM)) { mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "d must be in 1..16"); }
    const size_t result = (size_t)d;
    if ((double)result != d) { mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "d must be an integer"); }
    return result;
}
static size_t require_vector(const mxArray *value, size_t limit, int real_only) {
    const size_t count = mxGetNumberOfElements(value);
    require_size(value, count);
    if (mxGetNumberOfDimensions(value) != 2 || (count != 0 && mxGetM(value) != 1 && mxGetN(value) != 1) || count > limit || (real_only != 0 && mxIsComplex(value))) {
        mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "Expected a vector of at most %zu entries with the required real/complex type", limit);
    }
    return count;
}
static mxArray *write_error(int32_t status, const rm_unitary_error_detail *detail) {
    const char *fields[] = {"status", "kind_name", "code", "set", "field", "reason"};
    mxArray *result = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(result, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(result, 0, "kind_name", mxCreateString(rm_unitary_error_kind_name(status)));
    mxSetField(result, 0, "code", mxCreateDoubleScalar((double)detail->code));
    mxSetField(result, 0, "set", mxCreateDoubleScalar((double)detail->set));
    mxSetField(result, 0, "field", mxCreateString(detail->field));
    mxSetField(result, 0, "reason", mxCreateString(detail->reason));
    const char *optional[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    for (unsigned int i = 0; i < 5; ++i) {
        if ((detail->set & (1U << i)) != 0) {
            mxArray *value;
            if (i < 3) {
                value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                *(uint64_t *)mxGetData(value) = integers[i];
            } else {
                value = mxCreateDoubleScalar(i == 3 ? detail->expected_value : detail->found_value);
            }
            (void)mxAddField(result, optional[i]);
            mxSetField(result, 0, optional[i], value);
        }
    }
    return result;
}
#include "ricemath_unitary_mex_table.h"
static const Binding *lookup(const char *name) {
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) { if (strcmp(name, bindings[i].name) == 0) { return &bindings[i]; } }
    mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "Unknown function: %s", name);
    return NULL;
}
static mxArray *functions(void) {
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    mxArray *result = mxCreateCellMatrix((mwSize)(count + 1), 1);
    for (size_t i = 0; i < count; ++i) { mxSetCell(result, (mwIndex)i, mxCreateString(bindings[i].name)); }
    mxSetCell(result, (mwIndex)count, mxCreateString("version"));
    return result;
}
static mxArray *evaluate(const Binding *binding, const mxArray *prhs[], mxArray **error) {
    for (size_t j = 0; j < binding->nargs; ++j) {
        if (!mxIsCell(prhs[j + 1]) || mxGetNumberOfElements(prhs[j + 1]) != mxGetNumberOfElements(prhs[1])) { mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "Expected equally shaped argument cells"); }
    }
    mxArray *result = mxCreateCellArray(mxGetNumberOfDimensions(prhs[1]), mxGetDimensions(prhs[1]));
    for (size_t i = 0; i < mxGetNumberOfElements(prhs[1]); ++i) {
        const mxArray *args[8] = {NULL}; int narrow = 0;
        for (size_t j = 0; j < binding->nargs; ++j) {
            args[j] = mxGetCell(prhs[j + 1], (mwIndex)i);
            if (args[j] == NULL) { mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "Empty argument cell"); }
            narrow = narrow || mxIsSingle(args[j]);
        }
        mxArray *value = (narrow != 0 ? binding->narrow : binding->wide)(args, error);
        if (*error != NULL) { mxDestroyArray(result); return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxSetCell(result, (mwIndex)i, value);
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof(name)) != 0) { mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "Expected function name and at most two outputs"); }
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        if (nrhs != 1) { mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "Command takes no arguments"); }
        plhs[0] = strcmp(name, "version") == 0 ? mxCreateString(rm_unitary_version()) : functions();
        return;
    }
    const Binding *binding = lookup(name);
    if (binding == NULL) { return; }
    if ((size_t)(nrhs - 1) != binding->nargs) { mexErrMsgIdAndTxt("ricemath:unitary:invalid_input", "Wrong argument count"); }
    mxArray *error = NULL;
    plhs[0] = evaluate(binding, prhs, &error);
    if (nlhs > 1) { plhs[1] = error != NULL ? error : mxCreateDoubleMatrix(0, 0, mxREAL); }
    else if (error != NULL) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:unitary:%s", rm_unitary_error_kind_name((int32_t)mxGetScalar(mxGetField(error, 0, "status"))));
        mxDestroyArray(error);
        mexErrMsgIdAndTxt(identifier, "C status requires the two-output gateway form");
    }
}
