/* Registration and UDF contract checks; independent Excel callback host. */
#include <stdint.h>
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <stringapiset.h>
#include <winnls.h>
#include "xll_abi.h"
#include "ricemath_unitary.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static int failures;
static unsigned registered[56];
static unsigned frees;
static int coerce_failure;
static const char *const names[] = {
#define UDF(fn, id, shape, help) #fn,
#include "udf_list.h"
#undef UDF
};
static const char *const ids[] = {
#define UDF(fn, id, shape, help) "UNITARY." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const signatures[] = {     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QB$",     "QB$",     "QB$",     "QBBB$",     "QBBB$",     "QQQ$",     "QB$",     "QB$",     "QB$",     "QB$",     "QBB$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQQB$",     "QQ$",     "QQ$",     "QBQ$",     "QBQQ$",     "QBQQ$",     "QBQQ$",     "QBQQ$",     "QBQQ$",     "QBQQ$",     "QQ$",     "QQQ$",     "QQQ$",     "QQQ$",     "QQQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQ$",     "QQB$",     "QQB$",     "QQ$", }; 
static void check(int condition, const char *message) {
    if (!condition) { (void)fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
static int matches(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        (size_t)value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR filename[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && count == 0 && result != NULL) {
        result->xltype = xltypeStr; result->val.str = filename; return xlretSuccess;
    }
    if (function == xlFree) { ++frees; return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL && result != NULL) {
        if (coerce_failure != 0) { return 1; }
        *result = *args[0]; return xlretSuccess;
    }
    if (function == xlfRegister && count == 11 && args != NULL && result != NULL) {
        for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) {
            if (matches(args[3], ids[i]) != 0) {
                char procedure[80];
                (void)snprintf(procedure, sizeof procedure, "xll_%s", names[i]);
                ++registered[i]; check(matches(args[1], procedure), "export name");
                check(matches(args[2], signatures[i]), "thread-safe type text");
                check(matches(args[6], "ricemath unitary"), "category");
                result->xltype = xltypeNum; result->val.num = (double)i + 1.0; return xlretSuccess;
            }
        }
    }
    check(0, "unexpected callback"); return 1;
}
typedef XLOPER12 *(*Udf)(XLOPER12 *);
static void verify_result(const XLOPER12 *result, const double *expected, size_t width) {
    check(result != NULL && result->xltype == xltypeMulti, "multi result");
    if (result == NULL || result->xltype != xltypeMulti) { return; }
    int shape = result->val.array.rows == 1 && result->val.array.columns == (int32_t)width && result->val.array.lparray != NULL;
    check(shape, "result shape"); if (shape == 0) { return; }
    for (size_t i = 0; i < width; ++i) {
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &result->val.array.lparray[i].val.num, sizeof actual_bits);
        memcpy(&expected_bits, &expected[i], sizeof expected_bits);
        check(result->val.array.lparray[i].xltype == xltypeNum && actual_bits == expected_bits, "C result bits");
    }
}
static int is_error(const XLOPER12 *value, int32_t code) {
    return value != NULL && value->xltype == xltypeErr && value->val.err == code;
}
static void exercise(HMODULE module, size_t row) {
    if (row >= sizeof names / sizeof *names) { check(0, "UDF row bound"); return; }
    double input[8] = {1, 0, 0, 0, 0, 0, 1, 0};
    double expected[41] = {0};
    size_t length = row == 0 ? 4 : 8;
    size_t width = 4;
    XLOPER12 cells[8] = {0};
    XLOPER12 argument = {0};
    char procedure[80]; Udf call = NULL;
    FARPROC address;
    int32_t status;
    if (row == 0) {
        rm_unitary_chamber_reduction output = {0};
        for (size_t i = 0; i < 4; ++i) { input[i] = (double)i - 1.5; }
        status = rm_unitary_weyl_chamber(input, &output, NULL);
        memcpy(expected, output.theta, sizeof output.theta);
        memcpy(expected + 4, output.raw, sizeof output.raw);
        memcpy(expected + 7, output.c, sizeof output.c);
        check(output.count <= RM_UNITARY_MAX_MOVES, "C move count");
        if (output.count > RM_UNITARY_MAX_MOVES) { return; }
        width = 11 + 3 * output.count;
        expected[width - 1] = (double)output.count;
        for (size_t i = 0; i < output.count; ++i) {
            expected[10 + 3 * i] = (double)output.moves[i].kind;
            expected[11 + 3 * i] = (double)output.moves[i].a;
            expected[12 + 3 * i] = (double)output.moves[i].b;
        }
    } else {
        rm_unitary_mat2 matrix = {0};
        check(rm_unitary_u3(0.7, 0.3, -0.4, &matrix, NULL) == 0, "construct input");
        for (size_t i = 0; i < 4; ++i) { input[2 * i] = matrix.m[i / 2][i % 2].re; input[2 * i + 1] = matrix.m[i / 2][i % 2].im; }
        rm_unitary_euler_angles output = {0};
        if (row == 1) { status = rm_unitary_zxz_angles(&matrix, &output, NULL); }
        else if (row == 2) { status = rm_unitary_xyx_angles(&matrix, &output, NULL); }
        else { status = rm_unitary_xzx_angles(&matrix, &output, NULL); }
        expected[0] = output.theta; expected[1] = output.phi;
        expected[2] = output.lambda; expected[3] = output.phase;
    }
    check(status == 0, "C baseline");
    for (size_t i = 0; i < length; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = input[i]; }
    argument.xltype = xltypeMulti; argument.val.array.lparray = cells;
    argument.val.array.rows = row == 0 ? 1 : 2; argument.val.array.columns = 4;
    (void)snprintf(procedure, sizeof procedure, "xll_%s", names[row]);
    address = GetProcAddress(module, procedure); memcpy((void *)&call, (const void *)&address, sizeof call);
    check(call != NULL, "UDF export"); if (call == NULL) { return; }
    const XLOPER12 *result = call(&argument);
    verify_result(result, expected, width);
    argument.val.array.columns = 3; result = call(&argument);
    check(is_error(result, xlerrNum), "wrong slice length");
    argument.val.array.columns = 4; cells[0].val.num = NAN; result = call(&argument);
    check(is_error(result, xlerrNum), "invalid numeric input");
    coerce_failure = 1; result = call(&argument); coerce_failure = 0;
    check(is_error(result, xlerrValue), "coercion failure");
}
#include "replay.c" // NOLINT(bugprone-suspicious-include): Replay shares the harness callback host and checks.
#include "docs.c" // NOLINT(bugprone-suspicious-include): Guide checks share the registered UDFs and replay invocation helpers.
int main(int argc, char **argv) {
    WCHAR path[1024]; int (*open_addin)(void) = NULL; FARPROC address;
    if (argc < 3 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    check(module != NULL, "load XLL"); if (module == NULL) { return 1; }
    address = GetProcAddress(module, "xlAutoOpen"); memcpy((void *)&open_addin, (const void *)&address, sizeof open_addin);
    check(open_addin != NULL, "xlAutoOpen export");
    if (open_addin != NULL) { check(open_addin() == 1, "xlAutoOpen"); }
    for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) { check(registered[i] == 1, "registered once"); if (i < 4) { exercise(module, i); } }
    coverage(); smoke(module); check(replay(module, argv[2]) == 0, "fixture replay");
    check(docs_check(module), "XLL guide");
    check(frees > 0, "Excel allocations freed");
    check(FreeLibrary(module) != 0, "unload XLL");
    (void)printf("XLL harness: %d failures, %u UDFs\n", failures, (unsigned)(sizeof ids / sizeof *ids));
    return failures == 0 ? 0 : 1;
}
