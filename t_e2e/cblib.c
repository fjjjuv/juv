#include <stdint.h>
typedef int64_t (*juv_cb)(int64_t);
__declspec(dllexport) int64_t apply_n(juv_cb cb, int64_t n) {
    int64_t s = 0;
    for (int64_t i = 0; i < n; i++) s += cb(i);
    return s;
}
__declspec(dllexport) int64_t twice(juv_cb cb, int64_t x) {
    return cb(cb(x));
}
