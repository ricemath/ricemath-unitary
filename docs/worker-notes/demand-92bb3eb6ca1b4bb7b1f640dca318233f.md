# Worker notes: UNITARY-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB
Plan: make wasm/js an installable npm package (@ricemath/unitary), add load() with no argument that reads
the packaged .wasm, add wasm/build-npm.sh, wasm/js/README.md, .github/workflows/npm.yml (OIDC only) and
the node test wasm/tests/package.mjs (npm pack + offline install + load()).
- start: surveyed wasm/js, root Cargo.toml (0.1.0), workflows.
- package.mjs passes (36 s cold build); npm.yml written; next: tsc check, docs/wasm.md section
- docs/wasm.md npm section; running tools/gate.sh
