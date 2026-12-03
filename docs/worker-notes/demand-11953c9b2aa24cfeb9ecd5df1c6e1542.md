Tests will target the 33 listed density and virial mutations using exact boundary cases.
Production code and generated fixtures will remain unchanged.
I will verify mutation kills, document equivalent changes, and run the project gate.
- 2026-12-03T13:24:32Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/worker-notes/demand-11953c9b2aa24cfeb9ecd5df1c6e1542.md.
Focused tests are written; checking boundary assertions while the full baseline mutation run proceeds.
Seven boundary tests pass in under 0.01 seconds; adding a cubic with two stable roots to test Gibbs selection.
Clippy passes. Full mutation run is slow (nine completed); prioritizing the named 33 mutations and preserving honest counts.
Corrected the cubic case to an exact stable vapor root at 1/4; four integration tests pass. Focused mutation sweep now uses unit tests and the new integration file.
Unique-root grid included roots above rho_max; enlarged its caller-supplied range. Gate started and lint checks passed.
All nine new tests pass. Limited the mutation sweep to exactly the 33 named operator changes; full sweep compile costs exceed session budget.
