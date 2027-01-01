Continue the retained verification work by checking the package-test failure.
Read the project plan, verification documents, and affected test before editing.
Repair the package boundary without weakening verification, then run focused checks.
The full project gate is reserved for factory merge tests by the task instructions.
Identified the package failure: the numerical sverif target embeds repository-only reports. Move its document disposition test to the already-excluded doc_examples target, preserving all assertions.
Packaged the retained code. Extraction under target was rejected as an undeclared workspace member; reproducing with the gate's temporary-directory approach instead. Moved the unchanged disposition test to doc_examples and added the change-log entry.
