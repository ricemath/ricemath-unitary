Plan: create perl/ dist (Unitary.pm, Makefile.PL, MANIFEST, .perlcriticrc, .perltidyrc, t/00-dist.t), add Perl steps to tools/gate.sh before GATE GREEN, add the AGENTS.md item 8 in section 6.
Why: task UNITARY-PERL-1 (owner decision D50, FFI::Platypus binding); perl, podchecker, prove are installed; perlcritic and perltidy are not (steps SKIPPED).
