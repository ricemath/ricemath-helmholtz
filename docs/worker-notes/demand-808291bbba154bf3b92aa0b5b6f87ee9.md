Refactor generator lint findings without changing numerical operations or fixture bytes.
Inspect lint configuration and current baseline, then make narrowly scoped changes.
Run focused lint checks and project gate; record any blocked verification.
Initial lint check reproduces 57 findings. CodeGraph has no indexed files; direct reads are required.
MANIFEST hashes the generator; changing its source requires a manifest refresh outside the named file scope. Investigating verification options before finalizing.
