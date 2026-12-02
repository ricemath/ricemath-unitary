Implement Python part 4 within the assigned file set.
Reuse fixture replay helpers to prove concurrent calls preserve bits and errors.
Add a checked Python example and document the full API and thread contract.
Run focused Python checks and the project gate; leave git writes to the launcher.
Checked replay helpers and native prototypes; the empty CodeGraph index required direct reads. Adding tests first.
Added example/document checks and thread tests first; running expected failing example test before writing its implementation.
Release C library built; reran example tests to establish missing-doc failure before implementation.
Implemented the example, full API guide, and exact scoped root-file additions; copied the existing C output block without typing reference values.
All 31 Python tests passed in 0.79 s, including thread replay and exact Python/C example agreement. Fixing strict lint findings before the full gate.
Strict ruff checks now pass; full gate has passed fixture/spec checks and clippy and reached workspace tests. Strengthened API table coverage checks.
Reviewed base diff: only the four requested new files, exact three root-file additions, and required worker notes. Gate workspace compilation is still running.
