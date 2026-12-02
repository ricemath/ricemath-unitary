I will document the C library and add the small C example in the authorized paths.
I will use the current header and wrapper as the API source, including caller-owned error details.
I will capture example output from execution, verify a changed expected value fails, and run the project gate.
The launcher owns commits; this note will record validation and timing for its commit message.
- 2026-12-02T12:03:48Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-cd535f6f699d4ba1b97183fac766fa6f.md, tools/gate.sh.
The new gate check failed as expected before the example existed. Added the example and API document; README's existing licence heading is 'Citations and licence', so the new section precedes it without renaming it.
