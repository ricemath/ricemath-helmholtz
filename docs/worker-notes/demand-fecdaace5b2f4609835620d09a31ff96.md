Continue the retained language coverage implementation without changing the task plan.
Inspect the repository rules and page generators to reproduce the reported Perl shared-word failures.
Repair the source documentation, preserve the shared wording, and check generated outputs.
Run focused page, language coverage, and relevant language tests; leave the whole gate to the factory.
Reproduced all five shared-word errors; copied the canonical plain-language paragraphs into the Perl function sections, leaving language details intact.
The page check and its self-test now pass; the language inventory and every generated-output check tried are current. mw-test failed because it passed pytest's --collect-only to cargo; running the focused Rust documentation test directly next.
