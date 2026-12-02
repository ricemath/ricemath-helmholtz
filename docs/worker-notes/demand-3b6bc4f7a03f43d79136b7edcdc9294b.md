Will add only the requested error-detail checks to the C smoke test, preserving all existing checks.
Will verify the header layout, both precision paths, numeric details, null detail, and clearing.
Will temporarily swap expected and found to prove the smoke test rejects the wrong values, then restore.
Will run the declared gate and record its result and the final check count here for the launcher commit.
Added 51-line check_detail covering layout, both alpha0 precisions, length details, null pointers, and byte clearing; next build and run focused smoke checks.
Focused C99 smoke passed: 181 checks (33 new). Temporary swapped expected/found check failed with exit 1 and exactly two diagnostics; tracked source retains correct checks. Starting full gate.
First gate stopped at clang-tidy: raw struct memcmp triggers suspicious-memory-comparison for floating members. Added explicit unsigned-char pointer casts to express the required byte comparison; rerunning gate.
Second gate passed C lint v1, including ASan/UBSan, clang-tidy, and cppcheck; Rust suite now running. Base diff confirms 52 added C lines and no changed existing checks; only other file is the required worker note.
Workspace tests and deterministic validation-report comparison passed. Gate is compiling no_std host tests; no further source change needed.
Completed: tools/gate.sh exited 0, last line GATE GREEN; C99 smoke reports 181 checks; C lint v1 and ASan/UBSan passed. No existing checks changed; C change is 52 added lines.
Launcher commit message evidence: add 33 error-detail checks (181 total); swapped expected/found mutation failed with two diagnostics and exit 1; correct checks restored and full gate green. No git writes performed; launcher owns committing.
