Reduce the existing optional cgo implementation to the requested 400-line budget.
Preserve the public API, fixture agreement coverage, concurrency checks, and four benchmarks.
Run focused Go tests and the configured project gate; record results here.
Inspected the existing bridge and tests; duplication is in fixture construction and precision dispatch.
Replaced repeated error-position switches with a lookup table; public signatures remain unchanged.
Shared fixture decoding now exercises both precisions through the same table; focused race test started.
