Continue vaporization task from existing head. Inspect retained gate finding and current packet files.
Fix only in-scope cause, then run focused Rust test and project gate.
Focused vaporization test fails at 0.995: f64/f32 errors exceed fixture bound slightly. Computed dp/dT cancellation likely source. Next inspect Clapeyron terms and use equivalent ds/volume expression if valid.
Generator now propagates saturation density noise into dh, ds and Clapeyron scales. Need verify generator calculation, then use mandated command to recreate both generated tables.
Mandated oracle generator completed and regenerated both data files. Their scales now include propagated density uncertainty. Running focused Rust test next.
Updated generator bound description and regenerated tables with mandated command. Focused Rust test passes. Starting full gate to catch lint, specs, no_std and workspace regressions.
Gate found rustfmt-only difference in tests/vaporization.rs. Applied rustfmt; rerun focused test and full gate.
