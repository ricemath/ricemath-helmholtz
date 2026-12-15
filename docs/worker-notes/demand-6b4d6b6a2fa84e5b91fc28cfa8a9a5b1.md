Plan: fix gate failure (gnatformat --check on test_runner.adb, solver_replay.ads) by hand.
The Ada toolchain and AUnit are missing here, so gnatformat and the gate cannot run.
Wrapped three lines over 79 chars in test_runner.adb (St32 instance, Vap assert, saturation_t call).
solver_replay.ads already had the wrapped form; no change needed there.
Not verified: gate not run. Next run with the toolchain must run gnatformat.
