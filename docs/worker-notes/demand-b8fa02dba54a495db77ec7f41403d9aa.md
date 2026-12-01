Continue vaporization task from existing head. Inspect retained gate finding and current packet files.
Fix only in-scope cause, then run focused Rust test and project gate.
Focused vaporization test fails at 0.995: f64/f32 errors exceed fixture bound slightly. Computed dp/dT cancellation likely source. Next inspect Clapeyron terms and use equivalent ds/volume expression if valid.
Generator now propagates saturation density noise into dh, ds and Clapeyron scales. Need verify generator calculation, then use mandated command to recreate both generated tables.
Mandated oracle generator completed and regenerated both data files. Their scales now include propagated density uncertainty. Running focused Rust test next.
