Implement the part 3 Perl bindings for state, saturation, flash, and virial.
Read the plan, provenance, existing binding patterns, and C exports first.
Write focused Perl tests before implementation, then run the declared gate.
Keep changes within the task paths and the owner's explicit export exceptions.
All requested C exports already exist; the new test fails on the base export count. Added Perl table entries, ABI layouts, POD, and replay tests using the existing Rust core stream.
The C release build succeeded. Perl lint found an overly long open-file scope in the new test; changed it to close before replay, and updated the distribution test's permitted fixed export count.
Focused replay is running and new code passes perlcritic. It found the reference stream omits the C position for rho_v0/vapor_start; adjust expected detail for that documented alias, then rerun.
The full Rust stream completed. Bounded each function to eight valid inputs plus every error row to keep the new test fast; added a stream-completeness assertion and explicit C alias positions. Full gate is running.
Replay now exercises all requested functions; remaining initial failures were missing virial error rows in the reference stream. Added explicit invalid-temperature tests for those exports and extracted error assertions to keep subroutine complexity within 20.
All 27,304 Perl assertions passed in about 10 seconds. Extracted bit comparison and C-status helpers; checking lint again while the full gate proceeds through core validation.
