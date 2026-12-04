# HELM-EXCEL-4 review fix

The gate fails on two ESLint errors in `excel/tests/addin.test.ts`: a void return from an arrow shorthand, and a number inside a template literal. I will fix those two sites, keep the existing add-in behavior, and rerun the Excel lint plus `tools/gate.sh`.

- Read AGENTS.md Excel rules and the current test. Next: locate both lint sites and match the existing eslint style.
