# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: the made-up coefficient sets and test fluids, route O (mpmath at 60 digits of the method formulas, `findroot` of the defining equations) and route S (`mpmath.diff` of the value-only Helmholtz functions at 110 digits, the residuals of the solver equations, the critical point). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each function and output. It is not code under test. `formulas.py` also uses its float64 pressure to bracket roots (the roots are then refined at 60 digits). |
| `routex.py` | Route X: textbook forms in numpy float64 and scipy `brentq`/`fsolve`. |
| `gen_fixtures.py` | Writes `values.tsv`, `values_f32.tsv`, `cases.tsv` and `MANIFEST`. It stops when routes O and S differ, or when the float64 mirror and the oracle differ on whether a value exists. |

Run from the repository root (about 90 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py`, `routex.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`,
so the gate fails until the generator is run again. Function rows do not run it and do not edit this
directory.
