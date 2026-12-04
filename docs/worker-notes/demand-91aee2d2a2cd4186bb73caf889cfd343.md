Continue existing XLL implementation; resolve retained lint-exception failures.
Inspect XLL comments and lint detection before changing source.
Keep fixes inside assigned files; verify focused lint checks and full gate.
Reproduced both baseline failures. Removed exception comments and redundant Windows component includes; checking umbrella-header diagnostics.
