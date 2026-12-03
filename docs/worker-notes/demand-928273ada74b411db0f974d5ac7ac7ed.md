Implement the part 3 Perl bindings for state, saturation, flash, and virial.
Read the plan, provenance, existing binding patterns, and C exports first.
Write focused Perl tests before implementation, then run the declared gate.
Keep changes within the task paths and the owner's explicit export exceptions.
All requested C exports already exist; the new test fails on the base export count. Added Perl table entries, ABI layouts, POD, and replay tests using the existing Rust core stream.
The C release build succeeded. Perl lint found an overly long open-file scope in the new test; changed it to close before replay, and updated the distribution test's permitted fixed export count.
