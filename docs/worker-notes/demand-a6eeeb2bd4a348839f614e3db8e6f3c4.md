I will inspect the repository plan and the remaining listed Go lint findings.
I will fix only the listed sites while preserving arithmetic order and public signatures.
I will run focused Go tests and the declared gate, and record any environment limits.

Inspection: the Rust exception baseline already has no listed Go entries; I will skip already-cleared sites and use the Go linter to identify remaining findings.

Simplified the two double-negated equality assertions in fluid_test.go; no arithmetic changed. The initial Go lint run is still running.

Go lint completed with zero issues. Only the two redundant negations needed edits; the other listed sites have no current findings or suppressions. Focused Go tests and the full gate are running.
