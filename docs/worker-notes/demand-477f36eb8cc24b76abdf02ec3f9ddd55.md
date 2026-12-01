Implement PH/PS flashes using pressure coexistence before single-phase temperature search.
Read the plan and permitted sources; keep changes within the named row files.
Start with failing Rust tests, generate reference data, then validate focused tests and the gate.
Record numerical or environment limitations as they arise.
The first Rust test failed on missing PH/PS imports; implementing coexistence discovery and stable-temperature bisection next.
The initial single-phase round trip passes; generating independent O/X values and float-mirror bounds, then extending quality and invalid-input coverage.
Added reference replay, coexistence endpoint/interior tests, and the PH/PS spec. The oracle generator is running; lint checks are next.
Library clippy and the new Python generator lint pass. Independent density scans dominate oracle runtime; waiting for generated rows before the full focused replay.
Replaced repeated dense oracle scans with high-precision pressure refinement from float starts; references still use independent defining equations and never call Rust.
The focused test and gate currently stop because generation has not written the new TSV files yet; source and generator lint are green.
Added generator progress messages for future runs; no fixture values were hand-written. Continuing validation once both precision files exist.
Both generated precision replays pass (18 seconds). Corrected the endpoint test to use existing oracle saturation starting inputs rather than an unsuccessful guessed start.
Endpoint and interior quality tests now pass for both fluids; the selected saturation temperature must lie in the caller bracket. Running the final gate after cleanup.
Fixed a strict float comparison in test selection; the gate is rerunning with fixture replay, lint, no_std, documentation, and report checks.
All default-feature Rust tests pass, including the PH/PS replay in 16 seconds. The gate is completing its no_std and documentation checks.
Default and no_std PH/PS tests pass. Final review checks the row file set and generated data before hand-in.
Consolidated single-phase round trips into the required PT fixture replay; behavior and coverage remain, while trimming the row size. Revalidating the final files.
Final row code, tests, spec, and generator total 400 added lines excluding generated TSV data and this required progress journal. Full validation remains green through the repeated PH/PS tests.
Finished: generated f64/f32 reference rows, input errors, single-phase round trips, and coexistence endpoint/interior tests pass; the complete project gate ends GATE GREEN. No push or publish performed.
