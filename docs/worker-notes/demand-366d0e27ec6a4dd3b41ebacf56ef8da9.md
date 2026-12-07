# Worker notes demand-366d0e27

Plan: add include list to Cargo.toml (plus extra paths tests read), target/ in .gitignore, gate step for cargo package list/size,
node tests, release.yml, checklist section; then prove with cargo package + cargo test in a copy.
- edited Cargo.toml include + .gitignore; next: packaged-test experiment
- 2026-12-07T18:31:03Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md.
- gate step added and run; packed-copy cargo test cannot pass (normalized Cargo.toml, lint self-test); next node tests, release.yml
- node tests + release.yml written
- 2026-12-07T18:33:40Z launcher: no commit for 60 s; 278 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:34:41Z launcher: no commit for 60 s; 338 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:35:44Z launcher: no commit for 60 s; 401 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:36:46Z launcher: no commit for 60 s; 464 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:37:47Z launcher: no commit for 60 s; 524 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:38:47Z launcher: no commit for 60 s; 585 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:39:50Z launcher: no commit for 61 s; 647 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:40:50Z launcher: no commit for 60 s; 708 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:41:52Z launcher: no commit for 60 s; 769 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- checklist + NEEDS_OWNER.json written; gate running
- 2026-12-07T18:43:54Z launcher: no commit for 60 s; 892 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:45:00Z launcher: no commit for 64 s; 958 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:46:11Z launcher: no commit for 62 s; 1029 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:47:11Z launcher: no commit for 60 s; 1089 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
- 2026-12-07T18:48:13Z launcher: no commit for 60 s; 1151 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-366d0e27ec6a4dd3b41ebacf56ef8da9.md, tools/gate.sh.
