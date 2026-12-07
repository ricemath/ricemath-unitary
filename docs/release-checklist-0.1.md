# Release checklist 0.1.0 (the owner publishes)

State on 2026-12-01: version 0.1.0 is set, `publish = false` is still set, nothing is tagged, pushed or
published.

**Open item:** `cargo package --list` has not been run (see "Commands run in this row"). Step 2 must be
done before any publish.

## Owner steps

Run each command from the repository root. "Expected" is what a good run shows; it was not observed in
this row unless "Commands run in this row" says so.

### 1. Licence check

    grep -n '^license' Cargo.toml
    ls LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md

Expected: `license = "MIT OR Apache-2.0"` with its line number, then the four file names. Read `NOTICE`
and `PROVENANCE.md` and confirm that they are complete. `libm` is the only dependency.

### 2. Package list review

    cargo package --list --allow-dirty --offline

Expected: one path per line. It must contain:

- `Cargo.toml`, `Cargo.lock`, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`;
- `CITATION.cff` (the VERSION test of `src/lib.rs` reads it, as it reads `Cargo.lock`);
- every file of `src/`;
- `tests/common/mod.rs` (the tests and `examples/validation_report.rs` use it);
- `tests/fixtures/values.tsv`, `tests/fixtures/values_f32.tsv` (read by `tests/common/mod.rs`),
  `tests/fixtures/MANIFEST`;
- `examples/validation_report.rs`;
- `docs/validation-report.json` (the README names it; no test and not the example reads it).

`Cargo.toml` has no `include` or `exclude` key, so Cargo is expected to take every file that git tracks.
That includes files you may not want in a public crate: `AGENTS.md`, `CLAUDE.md`, `.cargo/config.toml`,
`tools/`, and anything left under `docs/worker-notes/`. Decide before publishing. Adding an `exclude`
key is a change of its own; run this step again after it.

### 3. Remove `publish = false`

Delete the line `publish = false` and its comment in `Cargo.toml`, then commit.

    grep -c '^publish' Cargo.toml
    git commit -am "Allow publishing 0.1.0"

Expected: `0` from `grep` (its exit code is then 1); one commit with one changed file.

### 4. Dry run of the publish

    cargo publish --dry-run

This may need the network. Expected: the lines `Packaging ricemath-unitary v0.1.0`, `Verifying`, a
successful build, and at the end a warning that the upload is aborted because of the dry run.

### 5. Tag

    git tag -a v0.1.0 -m "ricemath-unitary 0.1.0"
    git tag -l v0.1.0

Expected: no output from the first command; `v0.1.0` from the second.

### 6. Push

    git push origin HEAD v0.1.0

Expected: the branch is updated and `[new tag] v0.1.0 -> v0.1.0`. Check first that the `repository` URL
of `Cargo.toml` is the repository you push to.

### After the dry run: the publish

    cargo publish

Expected: the upload of `ricemath-unitary v0.1.0`. A published version cannot be replaced.

## Decisions open for the owner

Adjustments to the plan row QUANTUM-3 (from `PLAN.md`):

1. No dependency on the sibling `ricemath-qinfo`; shared code is written again here. A later shared base
   crate is an owner decision.
2. Solovay-Kitaev is later (it needs a gate set, a net and a search).
3. "Cartan" means the KAK decomposition of `SU(4)`; other Cartan decompositions are later.
4. Route X is numpy and scipy in float64; Qiskit, toqito and Cirq were not installed or read.
5. Fidelity and distance functions take any dimension up to 16; the decompositions are for one and two
   qubits only.
6. Inputs within the unitarity rule are accepted and treated as their unitary polar factor.

Later, not in 0.1:

- Solovay-Kitaev;
- decompositions of three or more qubits (quantum Shannon decomposition);
- the minimal CNOT count and gate synthesis from the KAK factors;
- other Euler bases (XYX, PSX, ZSX);
- the diamond-norm distance (plan row QUANTUM-5);
- the Python package (its own repository), calculator pages, a C ABI and other languages;
- the platform matrix of the owner decision of 2026-11-28.

## Commands run in this row

### `cargo package --list --allow-dirty --offline`

**Not run. There is no result.** The session that made this row asked for permission to run it and had
nobody to grant it; the command was not retried in another form. So the package content is **not
verified**.

What was checked instead, which does not replace the command: `git ls-files` shows every file named in
step 2 as tracked, and `Cargo.toml` has no `include` or `exclude` key.

### `tools/gate.sh`

Run as `nice -n 10 tools/gate.sh` with version 0.1.0. Last lines:

    == no_std build for a microcontroller target (thumbv7em-none-eabihf)
       Compiling libm v0.2.16
       Compiling ricemath-unitary v0.1.0
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.80s

    GATE GREEN

(The local path after the crate version is left out.)

## crates.io package

`Cargo.toml` has an `include` list: the Rust crate and its release files only. The gate step
`crates.io package: file list and size` checks the list of `cargo package --list --allow-dirty --offline`
and the size of its gzip tar archive. Its output line on this repository:

    crates.io package ok: 89 files, archive 384402 bytes

Extra paths of the `include` list (tuple `EXTRA` of the gate step): **none**. The tests of the crate's
functions read only files under `tests/` (`tests/data/`, `tests/fixtures/`), and `src/lib.rs` reads
`CITATION.cff` and `Cargo.lock`; all of these are in the package.

Files left out of the package (owner answer 2026-12-07: the package holds the crate and the tests of its
functions, not the tests of the repository), each by one `"!/..."` entry at the end of `include`:

- `tests/doc_examples.rs`: reads `docs/metadata.toml`, `docs/guide/` and the `docs/*.md` pages linked from
  `README.md`, and checks the `Cargo.toml` that cargo rewrites in the package.
- `tests/fn_docs.rs`: reads `tools/gate.sh` and runs `tools/lint/check_fn_docs.py`.
- `tests/lint_standard.rs`: runs the lint self-test of `tools/lint/` on the whole repository.
- `tests/sverif.rs`: reads `spec/`, `go/*.go` and `capi/include/ricemath_unitary.h`.
- `examples/validation_report.rs`: reads `docs/validation-report.json`.

### Trusted publishing (owner steps, after the first publish by hand)

1. crates.io, crate `ricemath-unitary`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-unitary-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: make the environment `crates-io` with required reviewers.
3. A pushed tag `v<version>` then runs `.github/workflows/release.yml`; it publishes nothing for a
   version that is on crates.io.

### Proof (run once, not a gate step)

`cargo package --allow-dirty --offline`, last line:

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.20s

`cargo test --offline` in a copy of `package/ricemath-unitary-0.1.0/` in a temporary folder outside the
repository (exit 0, every test passed), last line:

    all doctests ran in 0.48s; merged doctests compilation took 0.44s

The tests left out above still run in the repository through `tools/gate.sh`.
