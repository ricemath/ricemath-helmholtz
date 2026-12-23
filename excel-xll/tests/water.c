/* Given independent generated water rows, worksheet calls preserve their bounds. */
#include <math.h>
#include <stdlib.h>

typedef XLOPER12 *(WINAPI *WaterOne)(double);
typedef XLOPER12 *(WINAPI *WaterTwo)(double, double);
typedef XLOPER12 *(WINAPI *WaterFour)(double, double, double, double);
typedef XLOPER12 *(WINAPI *WaterCritical)(double, double, XLOPER12 *);

static void water_close(XLOPER12 *value, double expected, double rel) {
    check(value != NULL && value->xltype == xltypeNum);
    if (value != NULL && value->xltype == xltypeNum) {
        check(fabs(value->val.num - expected) <= rel * fabs(expected));
    }
}
static size_t water_fields(char *line, char **fields, size_t limit) {
    size_t count = 0;
    for (char *token = strtok(line, "\t\r\n"); token != NULL && count < limit;
         token = strtok(NULL, "\t\r\n")) { fields[count++] = token; }
    return count;
}
static void water_transport(HMODULE dll, int conductivity) {
    WaterTwo base; WaterFour enhanced_mu; WaterCritical enhanced_lambda;
    LOAD_PROC(base, dll, conductivity ? "xll_water_conductivity" : "xll_water_viscosity");
    LOAD_PROC(enhanced_mu, dll, "xll_water_viscosity_enhanced");
    LOAD_PROC(enhanced_lambda, dll, "xll_water_conductivity_enhanced");
    check(base != NULL && enhanced_mu != NULL && enhanced_lambda != NULL);
    if (base == NULL || enhanced_mu == NULL || enhanced_lambda == NULL) { return; }
    FILE *file = fopen(conductivity ? "tests/data/water_conductivity.tsv" : "tests/data/water_viscosity.tsv", "r");
    check(file != NULL); if (file == NULL) { return; }
    char line[2048]; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
        char *fields[12]; size_t count = water_fields(line, fields, 12);
        check(count == (conductivity ? 12U : 9U)); if (count != (conductivity ? 12U : 9U)) { continue; }
        double t = strtod(fields[1], NULL); double rho = strtod(fields[2], NULL);
        XLOPER12 *result;
        if (strstr(fields[0], "enhanced") == NULL) { result = base(t, rho); }
        else if (!conductivity) { result = enhanced_mu(t, rho, strtod(fields[3], NULL), strtod(fields[4], NULL)); }
        else {
            double values[5]; XLOPER12 cells[5];
            for (size_t i = 0; i < 5; ++i) { values[i] = strtod(fields[i + 3], NULL); }
            XLOPER12 input = replay_range(values, 5, 1, cells);
            result = enhanced_lambda(t, rho, &input);
        }
        size_t col = conductivity ? 8U : 5U; double rel = strtod(fields[col + 2], NULL);
        water_close(result, strtod(fields[col], NULL), rel);
        water_close(result, strtod(fields[col + 1], NULL), rel); ++rows;
    }
    (void)fclose(file); check(rows > 10);
    error(base(0, 0), xlerrNum); error(enhanced_mu(0, 0, 0, 0), xlerrNum);
    double values[5] = {0, 1, 1, 0, 0}; XLOPER12 cells[5];
    XLOPER12 input = replay_range(values, 5, 1, cells);
    error(enhanced_lambda(1, 0, &input), xlerrNum);
}
static void water_melting(HMODULE dll) {
    WaterTwo melt; WaterOne range; WaterOne sub;
    LOAD_PROC(melt, dll, "xll_melting_pressure"); LOAD_PROC(range, dll, "xll_melting_range");
    LOAD_PROC(sub, dll, "xll_sublimation_pressure");
    check(melt != NULL && range != NULL && sub != NULL);
    if (melt == NULL || range == NULL || sub == NULL) { return; }
    FILE *file = fopen("tests/data/water_melting.tsv", "r"); check(file != NULL); if (file == NULL) { return; }
    char line[2048]; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
        char *fields[7]; if (water_fields(line, fields, 7) != 7) { check(0); continue; }
        int ice = strcmp(fields[1], "Ih") == 0 ? 0 : strcmp(fields[1], "III") == 0 ? 1 : strcmp(fields[1], "V") == 0 ? 2 : strcmp(fields[1], "VI") == 0 ? 3 : 4;
        double t = strtod(fields[2], NULL); XLOPER12 *result;
        if (strcmp(fields[0], "melting_range") == 0) {
            result = range(ice); check(result != NULL && result->xltype == xltypeMulti);
            if (result == NULL || result->xltype != xltypeMulti) { continue; }
            result = &result->val.array.lparray[t == 0 ? 0 : 1];
        } else if (strcmp(fields[0], "melting_pressure") == 0) { result = melt(ice, t); }
        else { result = sub(t); }
        if (strcmp(fields[3], "-") != 0) { error(result, xlerrNum); }
        else { double rel = strcmp(fields[0], "melting_range") == 0 ? 1e-6 : strtod(fields[5], NULL); water_close(result, strtod(fields[4], NULL), rel); }
        ++rows;
    }
    (void)fclose(file); check(rows > 70); error(range(-1), xlerrNum); error(melt(.5, 260), xlerrNum);
}
static void water_tests(HMODULE dll) {
    water_transport(dll, 0); water_transport(dll, 1); water_melting(dll);
}
