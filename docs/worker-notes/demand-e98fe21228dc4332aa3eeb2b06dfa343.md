I will add a harness check for the XLL guide before writing the guide.
I will document the registered functions, installation and unsigned-file unblock steps from repository sources.
I will add only the requested README bullet, validate example mismatch detection, and run the project gate.
The launcher owns commits; I will keep the requested changes on disk.
Read the XLL registration and ABI sources: 56 UDFs; the gate includes replay.c directly, so docs.c will use the same inclusion pattern. The Rust Windows target is absent; mingw-w64 and Wine are available.
Wrote docs.c first and wired it into the harness. The strict cross-compile found mingw printf and C11 array-qualifier issues; corrected both. Preparing a temporary host adapter to exercise the actual UDF source despite the missing Rust Windows target.
- 2026-12-04T14:51:45Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-e98fe21228dc4332aa3eeb2b06dfa343.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
The first host harness run failed only because the guide was missing, as required. Added the complete guide and generated its example block from exported UDF output; the host harness now checks all 56 registrations and 369 f64 fixture rows.
Negative checks rejected each altered example line, missing/unknown/duplicate function ids, a missing marker, an extra output line and truncation; restored guide passes. Started strict XLL lint and the full project gate.
The gate found that a second source-include lint exception exceeds the fixed harness baseline. The guide checker itself passes strict clang-tidy; cppcheck requested const input arrays. Resolving inclusion without changing protected lint files, then rerunning the gate.
Verified the README differs from the original base only by the requested bullet and separating blank line, the guide has no TODO, and the directly compiled replay helpers are byte-for-byte unchanged. The full gate has passed its lint stages and is running the workspace tests.
Kept the fixed lint baseline by compiling the existing replay helpers directly in harness.c; docs.c uses its one existing include exception. C additions remain below 400 lines, all protected files are untouched, and the host harness passes again. Corrected the three-CNOT circuit table to take rotation angles and return M4.
Strict mingw compilation, cppcheck and the full XLL clang-tidy configuration now pass with the original exception count. The project gate is still compiling/running its existing tests; no protected files were changed.
