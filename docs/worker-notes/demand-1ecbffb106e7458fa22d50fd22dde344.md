Implement the authorized sinh/cosh ideal contribution in the named file set.
Read the plan, provenance rules, and nearby implementations before writing code.
Generate reference data, demonstrate a failing Rust test, then implement and run the gate.
Keep existing ideal behavior unchanged and record progress here.
Generated O/X tables; direct sinh overflow at x=800 required the half-argument identity in route X. Added Rust replays and properties; focused test fails because the new API is absent, as expected.
