/* Guide contract checks and fixture replay, included by the harness build. */
#include "replay.c"
static int docs_vector_line(char *line, size_t capacity, const char *label,
                            const XLOPER12 *value, size_t width) {
    if (value == NULL || value->xltype != xltypeMulti ||
        value->val.array.rows != 1 || value->val.array.columns != (int32_t)width ||
        value->val.array.lparray == NULL) { return 0; }
    int used = snprintf(line, capacity, "%s:", label);
    if (used < 0 || (size_t)used >= capacity) { return 0; }
    size_t offset = (size_t)used;
    for (size_t i = 0; i < width; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        if (cell->xltype != xltypeNum) { return 0; }
        used = snprintf(line + offset, capacity - offset, " %.12g", cell->val.num);
        if (used < 0 || (size_t)used >= capacity - offset) { return 0; }
        offset += (size_t)used;
    }
    return 1;
}
static int docs_example(HMODULE module, char lines[4][256]) {
    const double angle[] = {0.5};
    const double coordinates[] = {0.3, 0.2, 0.1};
    const double pair[] = {0.3, 0.2, 0.1, 0.2, 0.1, 0};
    const double invalid[] = {NAN};
    if (!docs_vector_line(lines[0], 256, "UNITARY.RX(0.5)",
                          invoke_s2(module, "xll_rx", angle, 1), 8) ||
        !docs_vector_line(lines[1], 256, "UNITARY.MAKHLIN_FROM_WEYL(c)",
                          invoke_v33(module, "xll_makhlin_from_weyl", coordinates, 3), 3)) { return 0; }
    const XLOPER12 *value = invoke_vvs(module, "xll_canonical_process_fidelity", pair, 6);
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    int used = snprintf(lines[2], 256, "UNITARY.CANONICAL_PROCESS_FIDELITY(c,d): %.12g", value->val.num);
    if (used < 0 || used >= 256 ||
        !is_error(invoke_s2(module, "xll_rx", invalid, 1), xlerrNum)) { return 0; }
    (void)snprintf(lines[3], 256, "UNITARY.RX(NaN): #NUM!");
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    return 1;
}
static void docs_trim(char *line) { line[strcspn(line, "\r\n")] = '\0'; }
static int docs_difference(size_t number, const char *expected, const char *actual) {
    (void)fprintf(stderr, "docs/excel-xll.md:%llu: first differing line\nexpected: %s\nactual:   %s\n",
                  (unsigned long long)number, expected, actual);
    return 0;
}
static int docs_output(FILE *file, size_t *number, const char *const lines[4]) {
    char line[1024];
    for (size_t i = 0; i < 6; ++i) {
        const char *expected = "```";
        if (i == 0) { expected = "```text"; }
        else if (i < 5) { expected = lines[i - 1]; }
        ++*number;
        if (fgets(line, sizeof line, file) == NULL) { return docs_difference(*number, expected, "<end of file>"); }
        docs_trim(line);
        if (strcmp(line, expected) != 0) { return docs_difference(*number, expected, line); }
    }
    return 1;
}
static int docs_function(const char *line, unsigned *seen) {
    if (strncmp(line, "| `UNITARY.", 11) != 0) { return 1; }
    for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) {
        char prefix[128];
        (void)snprintf(prefix, sizeof prefix, "| `%s` |", ids[i]);
        if (strncmp(line, prefix, strlen(prefix)) == 0) {
            ++seen[i]; return seen[i] == 1 && registered[i] == 1;
        }
    }
    return 0;
}
static int docs_read(FILE *file, const char *const lines[4]) {
    char line[1024]; size_t number = 0; unsigned blocks = 0;
    unsigned seen[sizeof ids / sizeof *ids] = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        ++number; docs_trim(line);
        if (!docs_function(line, seen)) { return docs_difference(number, "one registered Excel id per table row", line); }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++blocks;
            if (blocks != 1 || !docs_output(file, &number, lines)) { return 0; }
        }
    }
    if (ferror(file) != 0 || blocks != 1) {
        (void)fprintf(stderr, "docs/excel-xll.md: unreadable file or missing unique example marker\n"); return 0;
    }
    for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) {
        if (seen[i] != 1) { (void)fprintf(stderr, "docs/excel-xll.md: missing function %s\n", ids[i]); return 0; }
    }
    return 1;
}
static int docs_check(HMODULE module) {
    char lines[4][256] = {{0}};
    if (!docs_example(module, lines)) { (void)fprintf(stderr, "XLL guide example: unexpected UDF result\n"); return 0; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)fprintf(stderr, "docs/excel-xll.md: cannot open guide\n"); return 0; }
    const char *const expected[] = {lines[0], lines[1], lines[2], lines[3]};
    int ok = docs_read(file, expected);
    if (fclose(file) != 0) { return 0; }
    return ok;
}
