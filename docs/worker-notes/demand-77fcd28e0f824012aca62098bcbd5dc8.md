Fix the bloat finding: branch adds 517 lines over 82a65cdc, budget 400.
Plan: rewrite src/simd/x86_64.rs with a macro (main saving), tighten mod.rs, tests and check_lints; behaviour unchanged.
Then run the focused tests and the gate.
