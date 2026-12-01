I will write the first how-to guide pages linked by the README, with runnable public API examples.
I will take input limits, errors, and accuracy statements from the repository specs and validation report.
I will mirror every new Rust block in tests/doc_examples.rs and run the focused tests and project gate.
The work stays in documentation and its example tests; no library behavior or fixture changes are planned.
Read the README, specs, rustdoc, and validation report; selected all five linked tasks and added a guide coverage test before creating pages.
- 2026-12-01T17:55:37Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-60b19867d9b64bf9aed5e2c7e2fd787a.md, tests/doc_examples.rs.
The coverage test failed on the missing guide as expected. Wrote five pages and mirrored their five Rust blocks as named tests, including printed results and bounded checks.
All five runnable examples passed; coverage caught rustfmt wrapping one import. Matched the page import to its formatted test; the first gate passed lint checks and is running tests.
Focused documentation tests pass (14 tests, 0.01 s); all guide links resolve locally. Gate passed default tests and validation-report comparison; no-default-features tests are running.
Completed five guides and their runnable examples. Full tools/gate.sh finished GATE GREEN, including no-default-features tests, rustdoc, and the microcontroller build; local links and whitespace checks passed.
