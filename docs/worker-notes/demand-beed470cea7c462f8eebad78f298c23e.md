Plan: export critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal (the "Built" list) in capi/ and wasm/ (+ TS).
Why: task asks C ABI and wasm/JS/TS parity with Rust for functions listed built. Follow the existing saturation exports and tests.
Tests compare each export with the Rust result.
00:00:51 tests: wasm ok; capi test NoConvergence in one unwrap, inspecting
00:01:35 capi+wasm crit tests pass; lib case test limited to first 37; next docs pages + counts 40
00:02:32 docs written; running node page tests and gate
- 2026-12-16T06:05:11Z launcher: no commit for 60 s; 429 s elapsed. Files changed so far: capi/include/ricemath_helmholtz.h, capi/src/lib.rs, capi/tests/critical.rs, capi/tests/page_examples.mjs, docs/c-api.md, docs/expansion/x55-critical-point-solver-automa.md, docs/matlab.md, docs/worker-notes/demand-beed470cea7c462f8eebad78f298c23e.md, matlab/generated/+ricemath/+helmholtz/critical_point.m, matlab/generated/+ricemath/+helmholtz/critical_point_f32.m, matlab/generated/+ricemath/+helmholtz/saturation_t_from_ancillary.m, matlab/generated/+ricemath/+helmholtz/saturation_t_from_ancillary_f32.m.
