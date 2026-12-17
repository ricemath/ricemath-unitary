Plan: add r/ package (.Call wrappers over capi lib), tests replaying C results, gate steps, README page, check_pages update. Reading perl/ pattern first.
- 2026-12-17T14:39:12Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-12a453d035604bbb8f9d9edace5ac46c.md.
step1: r/ layout, C wrapper via dlopen+dlsym (header copied to r/src, gate cmp). R/Rscript cannot run in this sandbox (approval denied): R code untested.
