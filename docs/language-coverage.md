# Language coverage

Each language folder of this library should have each function of the C header. When a
function is not there, the reason is in the table below, or the function is in the list
`tools/language_gaps.txt` and a later change writes it. The check tool
`tools/check_language_functions.py` compares the two and runs in the gate.

| language | function | reason |
| --- | --- | --- |
| fortran | mixture_alpha | The Fortran model layer does not marshal nested component lists; call the C library for these records, as described in fortran/README.md. |
| fortran | mixture_alpha_departure | The Fortran model layer does not marshal nested component lists; call the C library for these records, as described in fortran/README.md. |
