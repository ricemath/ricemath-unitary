Plan: tests/gates2.rs first (own parser of tests/data/gates2*.tsv), then rxx/ryy/rzz/cphase/fsim/controlled in src/gates.rs,
then tools/oracle/gen_gates2.py, the data pair, spec/gates2.yaml. Why: 0.2 gates row, file set fixed by the task.
- start: read AGENTS.md, gates.rs, common/mod.rs; the named oracle python path may be missing, checking.
