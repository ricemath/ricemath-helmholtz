Implement the MATLAB error forms and complete fixture replay within the three named MATLAB files.
Read the repository plan and provenance before consulting existing binding and replay code.
Write error tests first, verify they fail, then implement and run focused tests and the project gate.
Record replay counts, timing, and any environment limitations here for the launcher commit.
Confirmed generated wrappers expose one output and generated MEX calls pass NULL for detail; wrote public-wrapper regression tests before implementation.
Focused Octave regression confirms the public wrapper rejects two outputs before calling the gateway; building the C library to confirm the one-output message failure with the real MEX.
