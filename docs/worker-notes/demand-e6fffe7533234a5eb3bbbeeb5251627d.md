Task: repair the reported C number-form generator post-check findings.
Read repository rules and inspect the existing generator before editing.
Keep behavior and generated output stable; run focused lint and generator checks.
Added explicit regex failure checks and simplified tuple iteration and argument copying. Pyright and generation checks passed; corrected Ruff message formatting. mw-test sent pytest options to Cargo, so focused Rust tests will run directly.
All 138 generated C examples passed. Applied Ruff formatting in the touched generator; no generated output changes. Running the C package regression tests, Clippy, and lint-standard self-test.
Pyright, Refurb, Ruff, generation drift checks, and six number-form coverage/edge tests pass. Fixture replay and C package regression/Clippy are in progress; the full gate remains reserved for factory merge checks.
Complete: fixed all four post-check findings without changing generated output. C package tests, fixture replay, Clippy -D warnings, cargo fmt, Pyright, Refurb, Ruff, and lint-standard checks/self-test passed. Full gate was not run as instructed; factory validation remains.
