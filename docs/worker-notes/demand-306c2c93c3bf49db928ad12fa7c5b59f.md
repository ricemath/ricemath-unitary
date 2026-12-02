Implement C API fixture replay and null-pointer coverage in capi/tests/replay.rs.
Implement independent concurrent replay in capi/tests/threads.rs.
Read the repository plan and API before writing tests; preserve fixture provenance and file scope.
Verify a failing baseline, the zxz mutation, focused timings, and the full project gate.
- 2026-12-02T11:46:01Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-306c2c93c3bf49db928ad12fa7c5b59f.md.
- 2026-12-02T11:47:02Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-306c2c93c3bf49db928ad12fa7c5b59f.md.
Replay and null tests now pass for 369 rows, 70 errors and 26 functions in each precision (0.09 s combined); initial compile exposed a table-generator match error, corrected before execution. Next add independent threaded replay and run the mutation check.
Thread replay passed 102 selected rows in 0.20 s. Lint requires helpers inside a cfg(test) module; added inline common modules without importing the root fixture reader. Reducing macro expansion complexity and formatted line count next.
Both focused test targets pass after lint fixes; replay 0.09 s, threads 0.10 s. All helper comparisons inspect float bits and all detail fields; output comparisons are independent of C conversion implementations. Compressing repeated macro declarations to meet the row limit, then checking the deliberate zxz misdispatch.
Workspace Clippy passes without exceptions. The deliberate zxz export mutation was rejected by replay with zxz_angles row identities; restored capi/src/lib.rs exactly. Next finish the line budget and run the gate.
Final readable macro suites cover all fields within the 400-line test budget. Latest focused timings: replay plus null checks 0.22 s; threads 0.19 s. Mutation yielded 30 zxz_angles differences; its diagnostics were on stderr, causing the temporary harness's stdout-only assertion after the expected failure; restoration ran in finally.
Complete: final tools/gate.sh exited 0 and ended GATE GREEN, including workspace Clippy/tests, C smoke and no_std target builds. Test files total 386 lines (398 including these notes); all 26 functions, 369 rows and 70 errors per precision pass; no production or fixture change remains. Launcher handles the commit.
