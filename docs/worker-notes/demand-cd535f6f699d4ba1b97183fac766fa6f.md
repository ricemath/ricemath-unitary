I will document the C library and add the small C example in the authorized paths.
I will use the current header and wrapper as the API source, including caller-owned error details.
I will capture example output from execution, verify a changed expected value fails, and run the project gate.
The launcher owns commits; this note will record validation and timing for its commit message.
- 2026-12-02T12:03:48Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-cd535f6f699d4ba1b97183fac766fa6f.md, tools/gate.sh.
The new gate check failed as expected before the example existed. Added the example and API document; README's existing licence heading is 'Citations and licence', so the new section precedes it without renaming it.
Focused check passed for static and shared linking; added gate step took 0.363 s. Changing one expected number failed with a diff (exit 1); restored the captured output. Simulated missing cc: skip message and GATE GREEN verified.
The full gate stopped at GCC's analyzer: generated coordinate output declarations are const, so GCC treats the arrays as uninitialized. Initialized the example arrays; the documented outputs still come from the successful library calls. Running the full gate again.
GCC now passes. clang-tidy required one variable declaration per statement; split the three declarations, keeping the example under 50 lines. Checking C lint directly before repeating the gate.
The 42-line example now passes GCC, clang-tidy and cppcheck. Its output still matches the captured block for static and shared linking. The full gate has passed C and script lint and is compiling/running the Rust tests.
The full gate is still in its first Rust test compilation with no new output; no check failure has been reported. Documentation contains all 26 function rows, the complete detail layout and the generated output; whitespace checks pass.
Workspace tests, C ABI detail tests, fixture replay, thread tests and doctests passed; the validation report matches. The full gate is compiling the no_std host test configuration next.
Complete: tools/gate.sh exited 0 and ended GATE GREEN, including host no_std tests, thumbv7em-none-eabihf core and C static builds, 92 C smoke checks, and both example links/output comparisons. For the launcher commit message: added step 0.363 s; deliberate expected-number mutation failed with diff exit 1 and correct output was restored. No git writes performed.
