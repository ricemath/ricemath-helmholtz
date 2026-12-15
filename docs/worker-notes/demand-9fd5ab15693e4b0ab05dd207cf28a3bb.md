# HELM-README-SUMMARY-TABLES-AS-LISTS-3
Plan: find every reader of README.md, adapt to list layout/broken lines without dropping checks, run gate, diff README vs base, commit naming long lines.
Readers of README.md: tests/readme_layout.rs, readme_for_users.rs, doc_examples.rs, tools/check_pages.py, gate package list. No 4+ column table remains at base; added a width test. Next: diff check, gate.
