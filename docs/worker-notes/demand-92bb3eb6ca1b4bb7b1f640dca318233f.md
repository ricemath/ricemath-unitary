# Worker notes: UNITARY-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB
Plan: make wasm/js an installable npm package (@ricemath/unitary), add load() with no argument that reads
the packaged .wasm, add wasm/build-npm.sh, wasm/js/README.md, .github/workflows/npm.yml (OIDC only) and
the node test wasm/tests/package.mjs (npm pack + offline install + load()).
- start: surveyed wasm/js, root Cargo.toml (0.1.0), workflows.
- package.mjs passes (36 s cold build); npm.yml written; next: tsc check, docs/wasm.md section
- docs/wasm.md npm section; running tools/gate.sh
- 2026-12-07T23:41:38Z launcher: no commit for 60 s; 246 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-92bb3eb6ca1b4bb7b1f640dca318233f.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/unitary.d.ts, wasm/js/unitary.js, wasm/tests/package.mjs.
- 2026-12-07T23:42:40Z launcher: no commit for 61 s; 307 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-92bb3eb6ca1b4bb7b1f640dca318233f.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/unitary.d.ts, wasm/js/unitary.js, wasm/tests/package.mjs.
- 2026-12-07T23:43:42Z launcher: no commit for 60 s; 369 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-92bb3eb6ca1b4bb7b1f640dca318233f.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/unitary.d.ts, wasm/js/unitary.js, wasm/tests/package.mjs.
- 2026-12-07T23:44:42Z launcher: no commit for 60 s; 429 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-92bb3eb6ca1b4bb7b1f640dca318233f.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/unitary.d.ts, wasm/js/unitary.js, wasm/tests/package.mjs.
- 2026-12-07T23:45:45Z launcher: no commit for 61 s; 492 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-92bb3eb6ca1b4bb7b1f640dca318233f.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/unitary.d.ts, wasm/js/unitary.js, wasm/tests/package.mjs.
- 2026-12-07T23:46:48Z launcher: no commit for 61 s; 555 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-92bb3eb6ca1b4bb7b1f640dca318233f.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/unitary.d.ts, wasm/js/unitary.js, wasm/tests/package.mjs.
