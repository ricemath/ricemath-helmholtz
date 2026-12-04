# HELM-EXCEL-4 review fix

The gate fails on two ESLint errors in `excel/tests/addin.test.ts`: a void return from an arrow shorthand, and a number inside a template literal. I will fix those two sites, keep the existing add-in behavior, and rerun the Excel lint plus `tools/gate.sh`.

- Read AGENTS.md Excel rules and the current test. Next: locate both lint sites and match the existing eslint style.
- The number template is `register.ts` `response.status`; the void arrow is `addin.test.ts` `rmSync`. Wrapped the status with `String` and gave the cleanup callback a block body. Next: eslint, then the add-in Node tests.
- System eslint is the legacy binary and cannot load the flat config. `typescript-eslint` is not installed here, so the gate skips that step. Next: `tsc` and `excel/tests/addin.test.ts`.
- `tsc -p excel/tsconfig.json --noEmit` exited 0. `node --experimental-strip-types --test excel/tests/addin.test.ts` passed 5/5. Next: full `tools/gate.sh`.
- 2026-12-04T16:29:59Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/mutants/3-saturation-virial.md, docs/mutants/4-saturation-p-flash.md, docs/worker-notes/demand-75f5ec3408dd44e8ae40ceee3995e6c6.md, src/density.rs, src/fluid.rs, src/saturation_p.rs, tests/mutants_3_saturation_virial.rs, tests/mutants_4_saturation_p_flash.rs.
- 2026-12-04T16:32:00Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/mutants/3-saturation-virial.md, docs/mutants/4-saturation-p-flash.md, docs/worker-notes/demand-75f5ec3408dd44e8ae40ceee3995e6c6.md, excel/src/register.ts, excel/tests/addin.test.ts, src/density.rs, src/fluid.rs, src/saturation_p.rs, tests/mutants_3_saturation_virial.rs, tests/mutants_4_saturation_p_flash.rs.
- 2026-12-04T16:33:00Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/mutants/3-saturation-virial.md, docs/mutants/4-saturation-p-flash.md, docs/worker-notes/demand-75f5ec3408dd44e8ae40ceee3995e6c6.md, excel/src/register.ts, excel/tests/addin.test.ts, src/density.rs, src/fluid.rs, src/saturation_p.rs, tests/mutants_3_saturation_virial.rs, tests/mutants_4_saturation_p_flash.rs.
