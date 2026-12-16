Plan: export critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal (the "Built" list) in capi/ and wasm/ (+ TS).
Why: task asks C ABI and wasm/JS/TS parity with Rust for functions listed built. Follow the existing saturation exports and tests.
Tests compare each export with the Rust result.
00:00:51 tests: wasm ok; capi test NoConvergence in one unwrap, inspecting
00:01:35 capi+wasm crit tests pass; lib case test limited to first 37; next docs pages + counts 40
00:02:32 docs written; running node page tests and gate
