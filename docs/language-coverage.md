# Language coverage

Each language package of this library should have the same functions as the C header. A function that a
language does not have, and that has a reason, is in the table below. A function that is not written yet
is in `tools/language_gaps.txt`; other tasks write those. `tools/check_language_functions.py` checks both
lists in the gate.

| language | function | reason |
| --- | --- | --- |
| excel-xll | version | a worksheet function with no argument is not in the add-in table; the version is the file version of the add-in |
