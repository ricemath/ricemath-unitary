# Notes demand-144d4cf1c8d64aeda0e8377cf17b4c26
Plan: make perl/ tests skip with reason when C library, results file, or files outside perl/ are absent; add NAME and VERSION_FROM to Makefile.PL; keep gate running them against built library.
- tarball build (Makefile.PL, distcheck, dist) passes; make test passes with all perl tests skipped or ok. Fixed perltidy alignment in 00-dist.t and wrapped Changes check in 22-pod.t SKIP. Cannot run gate: FFI::Platypus and Perl::Tidy absent here.
