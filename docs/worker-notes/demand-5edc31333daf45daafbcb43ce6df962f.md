Implement the C library document and small C99 example within the six named task paths.
Capture example output from the built library and compare static and shared builds in the gate.
Document current error details and caller-owned fluid data; preserve existing gate steps.
Run the failure probe and full project gate, and record validation and timing here for the launcher.
Added comparison step first; strict harness fails on absent example as expected. Generated example constants directly from cases.tsv; README licence heading is Citations and licence, so inserted immediately before it. Next build and capture output.
- 2026-12-02T14:48:01Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, capi/examples/example.c, docs/worker-notes/demand-5edc31333daf45daafbcb43ce6df962f.md, tools/gate.sh.
Documented structs, functions, status codes and detail layout; added scoped README, CHANGELOG and PLAN updates. Release build underway; next capture output and run strict C checks.
Strict C99 analyzer build and static/shared comparison passed. New step measured 0.311 s. Changed pressure digit in docs: step exited 1 with diff; restored captured text. Simulated no-cc PATH: expected SKIPPED and GATE GREEN. Full gate next.
Full gate found clang-tidy readability errors in the example (combined declarations and missing braces). Split declarations and added braces, keeping the example below 80 lines; rerunning the gate.
C lint v1 now passes, including clang-tidy and cppcheck; workspace Rust tests and C API replay/thread tests pass. Full gate continues through report and no_std checks; diff against dependency head is confined to six task paths plus required notes, below 400 added lines.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including C lint, static/shared example comparison, 148 C smoke checks, host no_std tests and thumbv7em-none-eabihf static library. Commit-message validation: changed one expected pressure digit, observed diff failure, restored captured output; added gate step measured 0.311 seconds. No git writes performed; launcher handles commits.
