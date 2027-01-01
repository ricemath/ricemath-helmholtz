I will verify the existing C number forms and reproduce the retained review failure with focused checks.
I will preserve the packet scope, existing API behavior, generated-file rules, and fixtures.
I will correct the failing check and name concrete evidence for each acceptance criterion.
The full gate is reserved for the factory; this run uses the relevant focused gate steps.
The retained MATLAB documentation assertions pass; the review tail does not identify the failing test. Started focused C coverage/example/replay tests and will build the MATLAB gateway to reproduce its complete focused test output.
The initial mw-test invocation failed in the worker wrapper (--collect-only was passed to Cargo); retried with --full and an explicit C package. Header generation and the shared 13-language coverage check pass. Investigating MATLAB test_part1's empty-skipped assertion against the newly excluded ratio/integer names.
Found a concrete stale assertion: test_part1 required no skipped C exports even though ratio/i64 exports are deliberately deferred for MATLAB. Replaced it with exact header-name coverage, supported-plain-name checks, and documented-reason checks; added a final runner summary naming failing files so review tails retain evidence.
Focused C tests pass: 138 generated form examples, six coverage/boundary/error tests, and four plain fixture replay tests. The shared number-form index and 13-language coverage checks pass. Building the MATLAB gateway and fixture stream; checking formatting, Clippy and project lints.
