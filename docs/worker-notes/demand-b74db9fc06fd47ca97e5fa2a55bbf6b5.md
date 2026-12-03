Implement the part 3 Perl bindings and tests using the existing C ABI.
Inspect the current export table and record conversions before editing.
Write failing coverage first, then add bindings and POD within the authorized scope.
Run focused Perl checks and the project gate; record any blocking scope conflict.
Baseline part 3 test failed all 52 names; added table entries and C exports using the packet exception.
C release build passed and all 52 Perl names now exist; adding direct-core bit comparisons and C smoke coverage.
C smoke passed 749 checks. Split matrix conversion from the shared wrapper to meet McCabe 20.
Generated result digests from a separate direct Rust-core executable for two inputs in f64 and f32; Perl lint passes.
Focused part 2 and part 3 tests passed 456 assertions; full gate running. Grouped POD to keep additions small.
Rust lint and C/JS/Python/shell lint stages passed. Reduced duplicated phase-slice boundary code and binding metadata.
Gate passed no_std tests, documentation, microcontroller builds, regenerated-header check and all 749 C checks; WebAssembly stage running.
WebAssembly equal-bit replay (738 rows) and Python tests (31) passed; Go and Perl gate stages remain.
Gate stopped at staticcheck because its default cache is read-only. Rerunning with writable temporary caches, without changing gate settings.
