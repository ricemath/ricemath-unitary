# Worker notes demand-03cb041c21bc49e7ade51929fceb276c
- Plan: ci.yml gate job -> image digest, fetch-depth 0, safe.directory, drop tool install steps.
- gate-setup.sh: keep only cargo fetch loop; gate-prerequisites.mjs: replace setup-audit cases with new ones.
- Not changing tools/gate.sh. Check: does gate.sh call tools the image lacks (report in commit msg).
- ci.yml and gate-setup.sh rewritten. gate-setup keeps NUL-safe lock loop (proven loop breaks on spaces; existing test covers it). Next: gate-prerequisites.mjs
- gate.sh run started in background; local run timed out at 580s in Go race tests; rerun with longer limit -> /tmp/gate-full.txt
- 2026-12-27T19:47:06Z launcher: no commit for 60 s; 187 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-03cb041c21bc49e7ade51929fceb276c.md.
- 2026-12-27T19:48:06Z launcher: no commit for 60 s; 248 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-03cb041c21bc49e7ade51929fceb276c.md.
- 2026-12-27T19:49:11Z launcher: no commit for 62 s; 312 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-03cb041c21bc49e7ade51929fceb276c.md.
- 2026-12-27T19:50:17Z launcher: no commit for 60 s; 378 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-03cb041c21bc49e7ade51929fceb276c.md.
