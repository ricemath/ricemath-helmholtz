I will inspect the Python package types and current gate structure against the task.
I will identify the minimal source or generator edits needed for pyright verifytypes.
I will add the required gate step and correct reported public annotations without behavior changes.
I will run focused Python typing and gate-file checks; the full gate exceeds this session budget.
The explicit annotations now produce 100% pyright verifytypes; the gate invokes that exact command and errors if pyright is missing.
Ruff check and format passed for the edited Python source and stub; I am running package-level checks and a focused import test next.
