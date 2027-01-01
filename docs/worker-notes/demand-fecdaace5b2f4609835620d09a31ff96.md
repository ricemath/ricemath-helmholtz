Continue the retained language coverage implementation without changing the task plan.
Inspect the repository rules and page generators to reproduce the reported Perl shared-word failures.
Repair the source documentation, preserve the shared wording, and check generated outputs.
Run focused page, language coverage, and relevant language tests; leave the whole gate to the factory.
Reproduced all five shared-word errors; copied the canonical plain-language paragraphs into the Perl function sections, leaving language details intact.
The page check and its self-test now pass; the language inventory and every generated-output check tried are current. mw-test failed because it passed pytest's --collect-only to cargo; running the focused Rust documentation test directly next.
Focused Rust documentation suite passed: five tests, one HTTPS-only test ignored; shared-page and language checks pass. The first gap comparison assumed the specified base already held the implementation; corrected it to verify that the retained implementation only removes gaps from that base.
Completed the five Perl shared-summary repairs and changelog entry. Verified pages, page self-test, language inventory and self-test, nine removed gaps with no additions, parts, C API/keep/MEX/number forms/Kotlin/PHP/Swift/COBOL generators, and focused Rust documentation tests. Full gate deliberately reserved for factory validation under the session rule.
