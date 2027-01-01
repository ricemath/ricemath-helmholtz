Continue the retained verification work by checking the package-test failure.
Read the project plan, verification documents, and affected test before editing.
Repair the package boundary without weakening verification, then run focused checks.
The full project gate is reserved for factory merge tests by the task instructions.
Identified the package failure: the numerical sverif target embeds repository-only reports. Move its document disposition test to the already-excluded doc_examples target, preserving all assertions.
Packaged the retained code. Extraction under target was rejected as an undeclared workspace member; reproducing with the gate's temporary-directory approach instead. Moved the unchanged disposition test to doc_examples and added the change-log entry.
Confirmed the exact baseline failure: unpacked sverif cannot compile either report include. The relocated follow-up test passes; doc_examples found an absent generated bibliography page, so ran the gate's bibliography generation prerequisite and restarted focused checks. Running unpacked sverif with python3/node/git disabled.
Focused checks pass: doc_examples 20/20, sverif 9/9, and unpacked sverif 9/9 with python3/node/git disabled. Package target-list check passes. Documented the reproduced failure, unchanged relocated assertions and current test counts; checking formatting and clippy before handoff.
Final: moved only the repository-document test, preserved numerical package coverage and all assertions, and recorded proof. Formatting, focused clippy, parts, bibliography, package-file checks and both focused test targets pass. Full gate deferred to factory as instructed; implementation is complete.
