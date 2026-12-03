I will reproduce the two TypeScript lint findings in wasm/js/unitary.js.
I will keep runtime behavior, arithmetic order, and public signatures unchanged.
I will inspect the lint configuration and baseline before making a minimal typing fix.
I will run focused checks and the declared project gate, then record the results.
The baseline has no JavaScript entry; tsc and the wasm Rust target are absent. Added only JSDoc assertions for the mixed matrix callback and instantiate result; next run syntax, lint, and gate checks.
Recovered TypeScript 5.9.3 from the existing npm cache without network access; the configured TypeScript check now passes. Syntax, strict Clippy, and lint baseline checks pass; the full gate is running.
The launcher snapshots advanced HEAD during validation, so the first baseline reproduction accidentally used the fixed source. I will compare with the pre-fix revision explicitly while the gate continues.
The explicit pre-fix revision reproduces exactly TS2769 and TS2339, and the fixed source has zero findings under the same configuration. The gate passed workspace tests and is checking no_std mode; WebAssembly replay remains unavailable because its Rust target is not installed.
Correction: TypeScript glob discovery selects unitary.d.ts instead of unitary.js with the same basename, so the configured pass alone is insufficient and the preceding reproduction claim was premature. I am explicitly including the JavaScript source under the unchanged compiler options to validate both revisions. Runtime syntax trees match after ignoring comments and redundant parentheses; C smoke checks and native tests pass.
Explicit JavaScript checking now confirms exactly TS2769 and TS2339 before the fix and no diagnostics afterward. Public API files and the baseline are unchanged. The gate stopped only on staticcheck writing its read-only default cache; rerunning with XDG_CACHE_HOME in target/ and cached tsc on PATH.
The second gate run includes cached tsc and has passed native, no_std, documentation, C smoke (621 checks), and Python checks. It is now running Go lint with writable caches. Only wasm/js/unitary.js and the required worker notes differ from the task base.
Go lint reports zero issues, race tests pass, and benchmarks complete; the gate is finishing its cross builds. The two JSDoc changes preserve the runtime syntax tree and public declarations.
Final verification is waiting only for Go cross builds; all available checks of the JavaScript change pass, and no further edits are needed.
