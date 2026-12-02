Implement optional cgo bindings for the existing C ABI without changing pure Go or core code.
Write fixture agreement, error isolation, and benchmark tests before the implementation.
Validate the static-library integration, cgo-disabled builds, and the declared project gate.
- 2026-12-02T23:54:47Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0ed9618ac5ad4682ae30d6ae4ed679de.md.
Read the ABI, pure Go signatures, fixtures, and gate; CodeGraph has no indexed symbols. Wrote both-precision fixture tests and concurrent error tests first.
