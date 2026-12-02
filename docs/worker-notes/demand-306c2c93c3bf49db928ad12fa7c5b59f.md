Implement C API fixture replay and null-pointer coverage in capi/tests/replay.rs.
Implement independent concurrent replay in capi/tests/threads.rs.
Read the repository plan and API before writing tests; preserve fixture provenance and file scope.
Verify a failing baseline, the zxz mutation, focused timings, and the full project gate.
- 2026-12-02T11:46:01Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-306c2c93c3bf49db928ad12fa7c5b59f.md.
- 2026-12-02T11:47:02Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-306c2c93c3bf49db928ad12fa7c5b59f.md.
Replay and null tests now pass for 369 rows, 70 errors and 26 functions in each precision (0.09 s combined); initial compile exposed a table-generator match error, corrected before execution. Next add independent threaded replay and run the mutation check.
Thread replay passed 102 selected rows in 0.20 s. Lint requires helpers inside a cfg(test) module; added inline common modules without importing the root fixture reader. Reducing macro expansion complexity and formatted line count next.
