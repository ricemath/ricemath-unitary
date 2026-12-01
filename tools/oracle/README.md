# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy: the oracle environment
`ricemath-oracles` of the owner's machine has them. The gate does not run them; it checks their output
with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: route O (the definition or the stated method of each function in mpmath at 60 digits: closed forms of the gates, the polar factor by `eighe`, `eig` for the symmetric unitary phases, the chamber steps, the Euler angles), route S (an independent mpmath calculation: `expm`, the polar factor by `svd_c`, real symmetric eigenvectors and Rayleigh quotients, Makhlin invariants, log and asin forms, expanded forms, block norms) and route X (numpy and scipy in float64). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs, step by step (the polish, the joint Jacobi method, the chamber steps). It sets the tolerance factor `k` of each row. It is not code under test. |
| `gen_fixtures.py` | The inputs (named gates, structured and seeded random operators, all f32 values), the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror differs from the oracle by more than a branch limit, or when an error row of the mirror differs. It prints the largest O-S gap. |

Run from the repository root (about 15 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
