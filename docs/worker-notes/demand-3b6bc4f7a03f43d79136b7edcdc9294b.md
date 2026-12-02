Will add only the requested error-detail checks to the C smoke test, preserving all existing checks.
Will verify the header layout, both precision paths, numeric details, null detail, and clearing.
Will temporarily swap expected and found to prove the smoke test rejects the wrong values, then restore.
Will run the declared gate and record its result and the final check count here for the launcher commit.
