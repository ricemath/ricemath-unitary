README.md and tests/readme_for_users.rs are already written by the earlier run.
The owner answered the open point: update the heading names and order in the two heading tests of
tests/doc_examples.rs, link Perl to perl/lib/Math/RiceMath/Unitary.pm, keep the link test as it is.
Plan: apply that, change the Perl link in README and the new test, run the focused tests, then tools/gate.sh.
Done: README Perl link, readme_for_users Perl link, doc_examples heading list and "What you can calculate" split. Committed.
Tried: cargo (not on PATH), ~/.cargo/bin/cargo and tools/gate.sh; this session refused all of them, so no test ran here.
The earlier run had the gate green with the same heading patch; that run also allowed "perl/", which this run does not need because the link now goes to a real file.
Last: the launcher must run cargo test --offline --test readme_for_users --test doc_examples and tools/gate.sh.
