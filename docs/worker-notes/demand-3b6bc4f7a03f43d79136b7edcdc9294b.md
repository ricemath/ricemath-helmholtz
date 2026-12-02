Will add only the requested error-detail checks to the C smoke test, preserving all existing checks.
Will verify the header layout, both precision paths, numeric details, null detail, and clearing.
Will temporarily swap expected and found to prove the smoke test rejects the wrong values, then restore.
Will run the declared gate and record its result and the final check count here for the launcher commit.
Added 51-line check_detail covering layout, both alpha0 precisions, length details, null pointers, and byte clearing; next build and run focused smoke checks.
Focused C99 smoke passed: 181 checks (33 new). Temporary swapped expected/found check failed with exit 1 and exactly two diagnostics; tracked source retains correct checks. Starting full gate.
