Implement the Makhlin invariant row using the prescribed formulas and operation order.
Write replay and property tests first, then verify they fail before implementation.
Restrict implementation changes to the assigned module, test, and spec; preserve fixtures and helpers.
Run focused tests in both feature modes and the declared project gate.
Read the plan, stub, spec, and shared test helpers; CodeGraph index has zero files, so used direct reads.
Added replay tests and properties for both precisions; next verify the expected missing-function failure.
Confirmed the new tests fail with unresolved invariant imports before implementation; implemented both formulas in the prescribed order with input checks and examples.
Focused tests pass: 8 tests in default mode and 8 in no-default-features mode, each suite taking 0.01 seconds; full gate started.
Full tools/gate.sh passed with final line GATE GREEN: formatting, clippy, fixture/spec checks, all tests in both modes, doctests, docs, and microcontroller no_std build.
Completed both invariant APIs, documentation, implemented spec status, and replay/property tests; fixtures and protected shared files were not edited. No remaining work.
