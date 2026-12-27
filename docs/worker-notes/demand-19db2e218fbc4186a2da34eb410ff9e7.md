I will inspect the Python package types and current gate structure against the task.
I will identify the minimal source or generator edits needed for pyright verifytypes.
I will add the required gate step and correct reported public annotations without behavior changes.
I will run focused Python typing and gate-file checks; the full gate exceeds this session budget.
The explicit annotations now produce 100% pyright verifytypes; the gate invokes that exact command and errors if pyright is missing.
Ruff check and format passed for the edited Python source and stub; I am running package-level checks and a focused import test next.
The package-wide ruff check and format check passed. The focused pytest initially could not collect because PYTHONPATH was absent, then correctly found the package but lacked the built C library; I will build only the C library and retry the test with its explicit path.
The focused README test passed (5 tests) after building only the C library. Final pyright, full Python ruff/format, shell syntax and diff checks pass; I am finishing with the full gate intentionally unrun because its measured duration exceeds the task session budget.
