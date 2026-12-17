# UNITARY-COBOL-BINDING-IN-COBOL-DIRECTORY

Will add a GnuCOBOL binding under cobol/ over capi/include/ricemath_unitary.h: copybooks for structs, status codes and constants, CALL each C function, COMP-2/COMP-1 for float types, BY VALUE for scalars, PROCEDURE-POINTER callbacks where possible. Tests replay repository fixtures. Gate script requires cobc (GnuCOBOL 3+). User page cobol/README.md wired into check_pages like the other language pages.

Why: owner request 2026-12-16; cobc 3.2 is installed and permitted. Write from the header and this repo only. No GPL. No push.

Next: read AGENTS.md, PLAN.md, the header, python/ and go/ layout, gate.sh, and check cobc --version.
cobc (GnuCOBOL) 3.2.0 is installed. Header has 115 C functions, no callback parameters. Batch functions are Rust-only. Layout follows fortran/ plus copybooks. Fixture replay uses the same TSV as fortran (C bit results). Building capi release, then an ABI probe for COMP-1, COMP-2 and BY VALUE.
- 2026-12-17T20:59:35Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:00:36Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:01:36Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:02:37Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:03:37Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:04:38Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:06:40Z launcher: no commit for 61 s; 515 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:07:41Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:08:42Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:09:42Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:10:43Z launcher: no commit for 60 s; 758 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:11:44Z launcher: no commit for 60 s; 818 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:12:44Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:13:45Z launcher: no commit for 60 s; 940 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:14:45Z launcher: no commit for 60 s; 1000 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
- 2026-12-17T21:15:46Z launcher: no commit for 60 s; 1060 s elapsed. Files changed so far: docs/worker-notes/demand-cbd2d4c79d65459ebc2bdba307779eed.md.
