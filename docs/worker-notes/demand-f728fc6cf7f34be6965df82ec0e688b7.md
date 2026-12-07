# Worker notes demand-f728fc6c

Plan: read src/flash.rs, float.rs, density.rs at the 19 MISSED sites; write killing tests in tests/mutants_6_flash_float.rs (public API) or cfg(test) modules; list equivalent mutants in docs/mutants/6-flash-float.md; run cargo mutants if present and tools/gate.sh.
- start: reading code
- mutants run started in background; analysis: float(6), spinodal(4), flash_px(4), 167 look equivalent; test 71, 164, 183
- density:71 is the !finite||<=0 guard: equivalent (press gives None on next pass)
- killed flash:183 '-' via f32 trivial saturation_p pair (p=f32(0.2+26*0.00066), t0=f32(0.94)); 183 '>=' needs exact equality, not found
- wrote final test + docs/mutants/6-flash-float.md (1 killed, 17 equivalent, 1 open); running gate
