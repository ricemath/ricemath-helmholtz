The task clears one E501 finding in the wheel test without changing behavior.
Read PLAN.md, AGENTS.md and PROVENANCE.md; reproduced Ruff E501 at line 104.
Both lint baselines already omit the target file, so there is no matching entry to remove.
Wrap only the docstring, then run focused lint checks and the declared project gate.
