I will reproduce the two TypeScript lint findings in wasm/js/unitary.js.
I will keep runtime behavior, arithmetic order, and public signatures unchanged.
I will inspect the lint configuration and baseline before making a minimal typing fix.
I will run focused checks and the declared project gate, then record the results.
The baseline has no JavaScript entry; tsc and the wasm Rust target are absent. Added only JSDoc assertions for the mixed matrix callback and instantiate result; next run syntax, lint, and gate checks.
