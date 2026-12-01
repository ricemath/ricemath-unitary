Read the repository plan and current entangling-power work before changing it.
Address the function-budget finding by reusing existing oracle helpers and simplifying test helpers.
Preserve reference coverage and public behavior; run the focused Rust tests and declared gate.
Do not change the plan, protected seed files, fixture files, or git metadata.
The implementation is present; combine the five test functions into two to reduce the task total from eleven to eight without dropping assertions or oracle rows.
Focused replay passed in 0.04 s; gate found cognitive complexity 21/20 in the combined helper. Move the near-zero accuracy checks to the test entry point, retaining both precisions and the eight-function budget.
Complete: eight task functions (three APIs, three generator functions, two test functions); all reference rows and both-precision assertions retained. Focused tests passed; full gate passed including clippy, Python lint, std/no_std suites, documentation and microcontroller build, ending GATE GREEN.
