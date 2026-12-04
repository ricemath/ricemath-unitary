/* Native Excel entry points over the checked C library. */
#include <stddef.h>
#include <stdint.h>
#include <windows.h> // NOLINT(misc-include-cleaner): Required preamble for MinGW component headers.
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_unitary.h"
#include <string.h>
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 cells[41];
static int excel(int function, XLOPER12 *output, int count, XLOPER12 **args) {
    return callback == NULL ? 1 : callback(function, count, args, output);
}
static XLOPER12 *error_result(int32_t status) {
    int32_t kind = rm_unitary_error_kind(status);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_UNITARY_INVALID_INPUT || kind == RM_UNITARY_NO_VALUE ? xlerrNum : xlerrValue;
    return &result;
}
static XLOPER12 *numbers(const double *values, size_t count) {
    if (count > sizeof cells / sizeof *cells) { return error_result(RM_UNITARY_UNKNOWN_ERROR); }
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
static int32_t slice(XLOPER12 *input, double *values, size_t length, int matrix) {
    XLOPER12 converted = {0}; XLOPER12 type = {0};
    XLOPER12 *args[] = {input, &type}; int32_t status = RM_UNITARY_INVALID_INPUT;
    type.xltype = xltypeInt; type.val.w = xltypeMulti;
    if (input == NULL || excel(xlCoerce, &converted, 2, args) != xlretSuccess) { return RM_UNITARY_UNKNOWN_ERROR; }
    if ((converted.xltype & 0x0FFFU) == xltypeMulti && converted.val.array.lparray != NULL &&
        converted.val.array.rows > 0 && converted.val.array.columns > 0 &&
        (size_t)converted.val.array.rows <= length && (size_t)converted.val.array.columns <= length &&
        (size_t)converted.val.array.rows * (size_t)converted.val.array.columns == length &&
        (matrix == 0 || (converted.val.array.rows == 2 && converted.val.array.columns == 4))) {
        status = RM_UNITARY_OK;
        for (size_t i = 0; i < length; ++i) {
            const XLOPER12 *cell = &converted.val.array.lparray[i];
            if (cell->xltype == xltypeNum) { values[i] = cell->val.num; }
            else if (cell->xltype == xltypeInt) { values[i] = (double)cell->val.w; }
            else { status = RM_UNITARY_INVALID_INPUT; break; }
        }
    }
    XLOPER12 *release[] = {&converted}; (void)excel(xlFree, NULL, 1, release); return status;
}
typedef int32_t (*Euler)(const rm_unitary_mat2 *, rm_unitary_euler_angles *, rm_unitary_error_detail *);
static XLOPER12 *euler(XLOPER12 *input, Euler function) {
    double values[8]; rm_unitary_mat2 matrix = {0}; rm_unitary_euler_angles angles = {0};
    int32_t status = slice(input, values, 8, 1);
    if (status != 0) { return error_result(status); }
    for (size_t i = 0; i < 4; ++i) { matrix.m[i / 2][i % 2].re = values[2 * i]; matrix.m[i / 2][i % 2].im = values[2 * i + 1]; }
    status = function(&matrix, &angles, NULL);
    const double output[] = {angles.theta, angles.phi, angles.lambda, angles.phase};
    return status == 0 ? numbers(output, 4) : error_result(status);
}
typedef int32_t (*Chamber)(const double *, rm_unitary_chamber_reduction *, rm_unitary_error_detail *);
static XLOPER12 *chamber(XLOPER12 *input, Chamber function) {
    double phases[4]; double output[41] = {0}; rm_unitary_chamber_reduction reduction = {0};
    int32_t status = slice(input, phases, 4, 0);
    if (status != 0) { return error_result(status); }
    status = function(phases, &reduction, NULL);
    if (status != 0) { return error_result(status); }
    if (reduction.count > RM_UNITARY_MAX_MOVES) { return error_result(RM_UNITARY_UNKNOWN_ERROR); }
    memcpy(output, reduction.theta, sizeof reduction.theta);
    memcpy(output + 4, reduction.raw, sizeof reduction.raw); memcpy(output + 7, reduction.c, sizeof reduction.c);
    for (size_t i = 0; i < reduction.count; ++i) {
        output[10 + 3 * i] = (double)reduction.moves[i].kind;
        output[11 + 3 * i] = (double)reduction.moves[i].a; output[12 + 3 * i] = (double)reduction.moves[i].b;
    }
    output[10 + 3 * reduction.count] = (double)reduction.count;
    return numbers(output, 11 + 3 * reduction.count);
}
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *xll_##fn(XLOPER12 *input); \
    XLOPER12 *xll_##fn(XLOPER12 *input) { return shape(input, rm_unitary_##fn); }
#include "udf_list.h"
#undef UDF
static int text(XLOPER12 *value, XCHAR *buffer, const char *ascii) {
    size_t length = strlen(ascii); if (length > 255) { return 0; }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)ascii[i]; }
    value->xltype = xltypeStr; value->val.str = buffer; return 1;
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *name, const char *argument, const char *help) {
    XCHAR strings[10][256]; XLOPER12 values[10] = {0}; XLOPER12 *args[11] = {module}; XLOPER12 registered = {0};
    const char *const labels[] = {procedure, "QQ$", name, argument, "1", "ricemath unitary", "", "", help, "Four finite phases (radians), or unitary 2 by 4 re, im pairs."};
    for (size_t i = 0; i < 10; ++i) {
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        else if (text(&values[i], strings[i], labels[i]) == 0) { return 0; }
        args[i + 1] = &values[i];
    }
    return excel(xlfRegister, &registered, 11, args) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int xlAutoOpen(void);
int xlAutoOpen(void) {
    HMODULE host = GetModuleHandleW(NULL);
    FARPROC address = host == NULL ? NULL : GetProcAddress(host, "MdCallBack12");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0}; int ok = 1;
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
#define UDF(fn, id, shape, help) ok = register_udf(&module, "xll_" #fn, "UNITARY." #id, strcmp(#shape, "chamber") == 0 ? "phases" : "u", help) && ok;
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, NULL, 1, release); return ok;
}
__declspec(dllexport) int xlAutoClose(void);
int xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[] = {16, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 'u', 'n', 'i', 't', 'a', 'r', 'y'};
    result.xltype = xltypeErr; result.val.err = xlerrValue;
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1.0) || (action->xltype == xltypeInt && action->val.w == 1))) { result.xltype = xltypeStr; result.val.str = name; }
    return &result;
}
