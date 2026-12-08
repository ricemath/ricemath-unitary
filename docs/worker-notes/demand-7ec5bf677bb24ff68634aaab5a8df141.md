Plan: rewrite README.md for crates.io users and add tests/readme_for_users.rs, as the task states.
Found: tests/doc_examples.rs pins the old headings and rejects a folder link, so two task rules conflict.
Ran: new test 4/4 pass; doc_examples 3 fail on old headings and the perl/ link; with a 3-spot patch 17/17 pass. Next: full gate with the patch applied temporarily.
