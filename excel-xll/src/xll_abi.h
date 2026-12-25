#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own declarations of interoperability facts; only 64-bit Windows is supported.
 * No SDK header or sample was consulted. Public reference recalled, not fetched. */
#include <windows.h> // IWYU pragma: export
#include <stddef.h>
#include <stdint.h>
#include <string.h>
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
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The largest union arm occupies 24 bytes. The 4-byte type follows at 24;
 * 8-byte union alignment rounds 28 bytes up to the 32-byte Win64 record. */
_Static_assert(sizeof(void *) == 8, "Win64 pointers");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel type offset");
_Static_assert(sizeof(XLOPER12) == 32, "Excel record size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64, xltypeMissing = 128, xltypeNil = 256,
       xltypeInt = 2048, xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNum = 36, xlerrNA = 42, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
/* Win64 function pointers have one representation; copy the loader address. */
static inline void load_proc(void *dest, HMODULE module, const char *name) {
    FARPROC address = GetProcAddress(module, name);
    memcpy(dest, (const void *)&address, sizeof address);
}
#define LOAD_PROC(dest, module, name) load_proc((void *)&(dest), (module), (name))
#define ANC_TYPE "QQBBB$"
#define SURF_TYPE "QQBB$"
#endif
