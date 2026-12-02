Fix canonical fidelity generator post-check findings within the authorized file set.
Reuse existing matrix helpers and remove unnecessary functions without changing oracle routes.
Verify generator reproducibility, focused Rust tests, and the project gate.
Reproduced all reported Python diagnostics; existing oracle helpers can replace duplicate reference machinery and reduce function count.
Generator now reuses oracle helpers and has two functions; pyright, vulture, refurb and ruff pass. Regeneration leaves both reference tables byte-identical.
