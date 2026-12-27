# Worker notes: UNITARY-PERL-LICENCE-FILE-HAS-THE-APACHE-TEXT

- Plan: add a LICENSE check to perl/t/00-dist.t (the existing distribution test; no 21-dist.t exists), run it red first.
- Replace the web-pointer sentence in perl/LICENSE with the full text of LICENSE-APACHE, MIT text kept.
- No tool in tools/ writes perl/LICENSE (grep checked), so nothing to regenerate.
- CHANGELOG.d/ does not exist; add the line to the Unreleased section of CHANGELOG.md.
- Run gate last; it must end with GATE GREEN.
