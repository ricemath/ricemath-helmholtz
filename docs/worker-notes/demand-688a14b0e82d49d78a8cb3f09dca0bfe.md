Implement the Perl fixture replay test and helper within the three named Perl paths.
Read the repository rules and compare the existing Rust, Node, and Python replay contracts.
Start with a failing replay test, then verify status, bits, detail fields, counts, and coverage.
Run focused Perl tests and the configured project gate; record timings and limitations here.
The first replay test fails because Replay.pm does not exist; existing replay contracts require logical-to-C status position translation.
Implemented the strict stream reader, public function table, nested input decoder, output order and C-status translation; building native references for the focused replay.
Native reference generation completed; focused replay is running. Fixed three Perl lint findings without exceptions and kept the implementation below 400 lines.
Focused replay passes: 12,056 rows, zero differences, 74 function variants, 7.570 seconds. Added negative cases for missing input, malformed terminal counts, and independently changed bits/status/field.
