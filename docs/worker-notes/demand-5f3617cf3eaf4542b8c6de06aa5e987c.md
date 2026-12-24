Start: read AGENTS.md, check python/ for the 29 missing functions, add them with tests.
- 2026-12-24T20:17:48Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
- 2026-12-24T20:18:48Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
- 2026-12-24T20:19:49Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
- 2026-12-24T20:20:50Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
- 2026-12-24T20:21:50Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
- 2026-12-24T20:22:51Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
- 2026-12-24T20:23:52Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
Found python impl largely done; gate shows 7 failures (pyo3 parity, replay count 55!=26); docs functions.md/CHANGELOG lack new functions
- 2026-12-24T20:25:53Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
- 2026-12-24T20:26:53Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
- 2026-12-24T20:27:54Z launcher: no commit for 60 s; 696 s elapsed. Files changed so far: docs/worker-notes/demand-5f3617cf3eaf4542b8c6de06aa5e987c.md.
Plan: add 29 fns to python/pyo3/src (new file extra.rs), fix test_replay counts; then docs/CHANGELOG
added pyo3 extra.rs, fixed test_replay; next run gate pytest, docs
pyo3 29 fns + stubs + tests pass; committing; next docs/CHANGELOG then full gate
