I will inspect the retained MATLAB slice and buffer implementation and reproduce the reported gate failure.
I will preserve the existing task scope and acceptance criteria, and use the declared project gate.
I will change only authorized implementation files if a correction is needed; protected-path blockers will be reported.
Inspection found 14 of 15 requested families bound; saturation_p_from_ancillary and other fluid-struct APIs are still skipped. The full gate is running to reproduce the retained finding.
The reported metadata regression passes in a focused Rust run. Added the missing no-skipped-exports regression first; next extend header-driven struct marshalling to bind the remaining requested wrapper.
The first no-skipped test failed as expected. Implemented recursive struct inputs and flattened result columns from the C header; generated wrappers now cover all exports. Resolving lint diagnostics before the next focused Octave run.
All 11 fn_docs_check tests now pass after the generator lint fixes. A protected-path conflict remains: test_part1.m requires state to remain skipped, contradicting this task’s empty list-skipped criterion; that test file is not in the exact authorized file list.
Captured both precisions of saturation_p_from_ancillary from a Rust C-entry-point run using the C smoke model; added bitwise and malformed-length coverage. MATLAB style and lint pass; correcting redundant C casts found by clang-tidy.
Focused Octave shape suite passes 7/7 blocks, including both saturation wrapper precisions and bad lengths. Generated check and empty list-skipped pass. Running full Octave suite and full gate to confirm the protected test conflict.
