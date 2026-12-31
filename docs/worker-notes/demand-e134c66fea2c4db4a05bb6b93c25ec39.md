I will add a worked examples page and link it after Install in README.
I will follow existing page and executable example conventions in tests/doc_examples.rs.
Examples will use synthetic caller data and existing public APIs from different function groups.
I will run the focused Rust example test and page checks, not the long full gate.
Checked the existing test: README Rust blocks run against the local crate and compare text output.
Next I will add a compact page block reader and runnable examples for the new page.
The focused worked-example test now passes, along with the page checker and rustfmt.
The ancillary result is 722390.140 Pa; test compares all Rust examples against their text outputs.
I am checking tracked-file status and then will report the verified scope and gate limitation.
The full doc_examples suite exposed a missing pre-existing docs/pages/bibliography.md link target.
I will see if the repository parts joiner owns that target, then isolate final checks from unrelated failure.
The whole doc_examples suite passed after running the gate's documented generators; the full gate remains for factory verification.
Final state: page, README link and output test are ready; no unrelated source files were changed.
