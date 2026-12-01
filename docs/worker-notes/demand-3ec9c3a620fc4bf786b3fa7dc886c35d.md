Plan: tests/gates2.rs first (own parser of tests/data/gates2*.tsv), then rxx/ryy/rzz/cphase/fsim/controlled in src/gates.rs,
then tools/oracle/gen_gates2.py, the data pair, spec/gates2.yaml. Why: 0.2 gates row, file set fixed by the task.
- start: read AGENTS.md, gates.rs, common/mod.rs; the named oracle python path may be missing, checking.
- wrote gates, tests (route P pass, replay fails: no data), generator (ruff clean), spec. No mpmath on this machine: data pair not generated. Next: gate check.
- final: code+tests+generator+spec done; data pair is a header-only placeholder; need generator run on a machine with mpmath/numpy/scipy.
