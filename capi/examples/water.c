/* Ordinary water uses mass SI units and caller-supplied critical inputs. */
#include "ricemath_helmholtz.h"
#include <stdio.h>

int main(void) {
    double out = 0;
    rm_helmholtz_melting_range_values range = {0};
    const rm_helmholtz_water_conductivity_critical critical = {4200, 4000, .001, 0, 0};
    if (rm_helmholtz_water_viscosity(298.15, 998, &out, NULL) != 0) { return 1; }
    (void)printf("viscosity = %.12g Pa s\n", out);
    if (rm_helmholtz_water_viscosity_enhanced(298.15, 998, 0, 0, &out, NULL) != 0) { return 1; }
    (void)printf("enhanced viscosity = %.12g Pa s\n", out);
    if (rm_helmholtz_water_conductivity(298.15, 998, &out, NULL) != 0) { return 1; }
    (void)printf("conductivity = %.12g W/(m K)\n", out);
    if (rm_helmholtz_water_conductivity_enhanced(298.15, 998, &critical, &out, NULL) != 0) { return 1; }
    (void)printf("enhanced conductivity = %.12g W/(m K)\n", out);
    if (rm_helmholtz_melting_pressure(0, 260, &out, NULL) != 0) { return 1; }
    (void)printf("melting pressure = %.12g Pa\n", out);
    if (rm_helmholtz_melting_range(0, &range, NULL) != 0) { return 1; }
    (void)printf("melting range = %.12g to %.12g K\n", range.lo, range.hi);
    if (rm_helmholtz_sublimation_pressure(230, &out, NULL) != 0) { return 1; }
    (void)printf("sublimation pressure = %.12g Pa\n", out);
    return 0;
}
