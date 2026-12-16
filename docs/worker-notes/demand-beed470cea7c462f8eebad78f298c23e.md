Plan: export critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal (the "Built" list) in capi/ and wasm/ (+ TS).
Why: task asks C ABI and wasm/JS/TS parity with Rust for functions listed built. Follow the existing saturation exports and tests.
Tests compare each export with the Rust result.
00:00:51 tests: wasm ok; capi test NoConvergence in one unwrap, inspecting
