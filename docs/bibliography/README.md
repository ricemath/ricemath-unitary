# Bibliography register

Every public function shows where its method comes from and how it works inside. The register is
three text files and one folder; `python3 -I tools/bibliography.py --check` (run by `tools/gate.sh`)
checks them, and `--write` makes the generated files (`works.bib`, `docs/pages/bibliography.md`, the
`# References` part of each rustdoc, the `Sources:` line of each function in `docs/pages/functions.md`
and one line in `README.md`). Do not edit a generated file by hand.

## works.toml
One table for each work, for example `[brent1973]` (first author and year). Keys: `kind` (paper, book,
standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`,
`volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were
checked and the date, or "no". A work is a pointer: it does not say that anyone read it.

## functions.toml
One table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain
accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = a list of
`{work, locator, read, via, role}`; `note`.
- `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. A work that
  nobody read has `read = "none"` and `locator = "missing"`.
- `role` is formula, algorithm, constants, range or see-also.
- `kind` is published (a correlation or standard), textbook, derived (this repository derives it),
  definition (a definition or simple helper), algorithm, constants, or same-as (a bulk, `_u`, `_into`
  or typed form; `of` is the plain function; no refs).

## docs/methods/<module>.md
A section for each function that is not same-as: what it calculates, the equation with symbols and
units, the steps that the code does (branches, series, iteration, stop rule), the valid range and
errors, and the derivation or the source. Write what the code does; read the code.

## Complete and incomplete
A function is complete when it is: `definition` or `derived`, with the definition or a full derivation
from stated starting equations in its section; or another kind with one ref that has a locator and
`read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.
`docs/missing-citations.txt` has one line `name<TAB>reason` for each function that is not complete.
`docs/bibliography/first-gaps.txt` has the names at the start; it only gets shorter.

## What the check does
It fails, with the name and what to write, when: a public function has no entry and is not in the gap
list; a complete function is in the gap list; a gap name is not in `first-gaps.txt`; a name does not
exist in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no
locator; a spec citation has `work:` with a `read` that says more than the register; a generated file
differs from what `--write` gives.
