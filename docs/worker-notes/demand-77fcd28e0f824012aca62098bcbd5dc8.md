Fix the bloat finding: branch adds 517 lines over 82a65cdc, budget 400.
Plan: rewrite src/simd/x86_64.rs with a macro (main saving), tighten mod.rs, tests and check_lints; behaviour unchanged.
Then run the focused tests and the gate.
Done: 398 added lines without this note; cargo tests (default and simd), clippy, doc and lint checks pass.
Not run: tools/gate.sh as a whole, the sandbox refused it (needs approval).
- 2026-12-15T22:52:35Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-77fcd28e0f824012aca62098bcbd5dc8.md, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/mod.rs, src/simd/x86_64.rs, tests/batch.rs, tools/gate.sh, tools/lint/baseline.txt.
- 2026-12-15T22:53:36Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, docs/worker-notes/demand-77fcd28e0f824012aca62098bcbd5dc8.md, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/mod.rs, src/simd/x86_64.rs, tests/batch.rs, tools/gate.sh, tools/lint/baseline.txt.
