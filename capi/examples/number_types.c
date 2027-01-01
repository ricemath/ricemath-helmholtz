/* Number type examples; all output storage belongs to the caller. */
#include "ricemath_helmholtz.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    float single = 0;
    double ratio = 0;
    double integer = 0;
    const rm_ratio temperature = {260, 1};
    if (rm_helmholtz_sublimation_pressure_f32(260.0f, &single, NULL) != 0
        || rm_helmholtz_sublimation_pressure_ratio(temperature, &ratio, NULL) != 0
        || rm_helmholtz_sublimation_pressure_i64(INT64_C(260), &integer, NULL) != 0) {
        return 1;
    }
    printf("f32: %.6g Pa\nratio: %.6g Pa\ni64: %.6g Pa\n", (double)single, ratio, integer);
    return 0;
}
