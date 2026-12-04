/* Own interface declarations, for 64-bit Windows only. No SDK header required. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <windows.h> // IWYU pragma: export
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The largest ABI union member occupies 24 bytes, aligned to 8; a 4-byte
 * xltype follows at 24, then 4 tail bytes round the whole object to 32. */
_Static_assert(sizeof(void *) == 8, "64-bit pointers");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (*ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
