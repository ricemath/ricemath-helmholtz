/* Given the guide, check registered names and the example through XLL exports. */
typedef XLOPER12 *(WINAPI *DocDerivs)(XLOPER12 *, double, double);
static int doc_result(char *line, size_t capacity, const char *name, const XLOPER12 *value, int derivative) {
    if (value == NULL) { return 0; }
    if (value->xltype == xltypeErr && value->val.err == xlerrNum) {
        (void)snprintf(line, capacity, "%s = #NUM!", name); return 1;
    }
    if (derivative) {
        if (value->xltype != xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != 6 || value->val.array.lparray == NULL) { return 0; }
        value = value->val.array.lparray;
    }
    if (value->xltype != xltypeNum) { return 0; }
    (void)snprintf(line, capacity, "%s = %.12g", name, value->val.num); return 1;
}
static unsigned doc_example(HMODULE dll, char lines[4][160]) {
    Ancillary pressure; DocDerivs ideal; DocDerivs power;
    LOAD_PROC(pressure, dll, "xll_ancillary_pressure");
    LOAD_PROC(ideal, dll, "xll_alpha0"); LOAD_PROC(power, dll, "xll_power_terms");
    if (pressure == NULL || ideal == NULL || power == NULL) { return 1; }
    /* Synthetic caller data, not a fluid coefficient set or oracle fixture. */
    XLOPER12 anc_cells[] = {{.val.num = 0.125, .xltype = xltypeNum}, {.val.num = 1.5, .xltype = xltypeNum}};
    XLOPER12 ideal_cells[] = {{.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum},
        {.val.num = 2.5, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
    XLOPER12 power_cells[] = {{.val.num = 0.125, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum},
        {.val.num = 1.5, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum}};
    XLOPER12 anc = {.val.array = {anc_cells, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 id = {.val.array = {ideal_cells, 5, 1}, .xltype = xltypeMulti};
    XLOPER12 pw = {.val.array = {power_cells, 1, 5}, .xltype = xltypeMulti};
    int valid = doc_result(lines[0], sizeof lines[0], "HELMHOLTZ.ANCILLARY_PRESSURE", pressure(&anc, 400, 200, 300), 0);
    valid &= doc_result(lines[1], sizeof lines[1], "HELMHOLTZ.ALPHA0 (a)", ideal(&id, 0.5, 1.25), 1);
    valid &= doc_result(lines[2], sizeof lines[2], "HELMHOLTZ.POWER_TERMS (a)", power(&pw, 0.5, 1.25), 1);
    const XLOPER12 *bad = pressure(&anc, 0, 200, 300);
    if (bad == NULL || bad->xltype != xltypeErr || bad->val.err != xlerrNum) { return 1; }
    valid &= doc_result(lines[3], sizeof lines[3], "HELMHOLTZ.ANCILLARY_PRESSURE (invalid t_crit)", bad, 0);
    if (!valid) { fprintf(stderr, "XLL documentation example returned an unexpected type\n"); return 1; }
    for (size_t i = 0; i < 4; ++i) { puts(lines[i]); }
    return 0;
}
static void doc_trim(char *line) { line[strcspn(line, "\r\n")] = '\0'; }
static unsigned doc_block(FILE *file, char expected[4][160]) {
    char line[2048];
    if (fgets(line, sizeof line, file) == NULL) { return 1; }
    doc_trim(line);
    if (strcmp(line, "```text") != 0) { fprintf(stderr, "XLL example: expected ```text, got: %s\n", line); return 1; }
    for (size_t i = 0; i < 5; ++i) {
        const char *want = i < 4 ? expected[i] : "```";
        if (fgets(line, sizeof line, file) == NULL) { line[0] = '\0'; }
        doc_trim(line);
        if (strcmp(line, want) != 0) {
            fprintf(stderr, "XLL example line %llu differs:\nexpected: %s\nactual:   %s\n", (unsigned long long)(i + 1), want, line); return 1;
        }
    }
    return 0;
}
static unsigned check_document(HMODULE dll) {
    char example[4][160]; unsigned errors = doc_example(dll, example);
    if (errors != 0) { return errors; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "Missing XLL document: docs/excel-xll.md\n"); return 1; }
    char line[2048]; unsigned listed[UDF_COUNT] = {0}; unsigned blocks = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        for (size_t i = 0; i < UDF_COUNT; ++i) {
            char cell[160]; (void)snprintf(cell, sizeof cell, "| `%s` |", expected_registry[i].name);
            if (strncmp(line, cell, strlen(cell)) == 0) { ++listed[i]; }
        }
        doc_trim(line);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) { ++blocks; errors += doc_block(file, example); }
        if (strstr(line, "TODO") != NULL) { fprintf(stderr, "XLL document contains TODO: %s\n", line); ++errors; }
    }
    if (ferror(file) != 0) { ++errors; }
    (void)fclose(file);
    if (blocks != 1) { fprintf(stderr, "XLL document needs exactly one example block\n"); ++errors; }
    for (size_t i = 0; i < UDF_COUNT; ++i) {
        if (listed[i] != 1) { fprintf(stderr, "XLL document needs one function row: %s\n", expected_registry[i].name); ++errors; }
    }
    return errors;
}
