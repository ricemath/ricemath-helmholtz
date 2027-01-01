Task: repair the reported C number-form generator post-check findings.
Read repository rules and inspect the existing generator before editing.
Keep behavior and generated output stable; run focused lint and generator checks.
Added explicit regex failure checks and simplified tuple iteration and argument copying. Pyright and generation checks passed; corrected Ruff message formatting. mw-test sent pytest options to Cargo, so focused Rust tests will run directly.
