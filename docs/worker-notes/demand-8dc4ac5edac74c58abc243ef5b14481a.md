Worker notes, HELM-MATLAB-3 continuation.
- The gate passes every step up to "lint standard v1", where it stops: the Python (file, code) pairs that ruff reports differ from the empty tools/lint/ruff-baseline.toml.
- The matlab files (test_replay.m, test_errors.m, ricemath_helmholtz_call.m) are already in the tree.
- ruff and python invocations need approval in this session, so I cannot list the pairs. Likely source: tools/matlab/gen_mex.py (E501 at lines 223 and 225, and probably more).
- I made no code edit: guessing ruff codes without running ruff could make the baseline wrong.
- Next step for whoever can run ruff: run `ruff check --config tools/lint/ruff.toml tools tests`, then fix gen_mex.py (allowed by the owner answer) or add exact baseline pairs.
