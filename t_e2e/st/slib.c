#include <stdint.h>
#include <string.h>
#ifdef _WIN32
#define API __declspec(dllexport)
#else
#define API
#endif
/* Point(x:int, y:float-bits) → x + (int)y */
API int64_t sum_xy(int64_t* p) {
    double y; int64_t b = p[1];
    memcpy(&y, &b, 8);
    return p[0] + (int64_t)y;
}
/* Person(name:str, age:int) → première lettre + age */
API int64_t who(int64_t* p) {
    const char* s = (const char*)p[0];
    return (int64_t)s[0] + p[1];
}
/* → Point : buffer statique (mémoire au callee) */
API int64_t* mk_point(void) {
    static int64_t buf[2];
    double y = 1.5;
    buf[0] = 42;
    memcpy(&buf[1], &y, 8);
    return buf;
}
/* → Person */
API int64_t* mk_person(void) {
    static int64_t buf[2];
    buf[0] = (int64_t)"ada";
    buf[1] = 36;
    return buf;
}
