Task: wrap Rust code lines in README.md fenced blocks to at most 72 characters (rustfmt style).
Why: task intent; only layout changes, no meaning, text or anchors.
How: edit long lines in quick start blocks and setup block, add a test in tests/doc_examples.rs, run tests.
- 2026-12-15T21:45:06Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-28cffddfee084c5fb7f217f1be59c59d.md, tests/doc_examples.rs.
- The new test found long comments and indented example lines; wrapped them. No unbreakable lines.
- All 265 tests pass, cargo fmt --check is clean. tools/gate.sh not run (needed approval). Done.
