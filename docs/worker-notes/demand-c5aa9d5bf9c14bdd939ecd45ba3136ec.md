Implement caller-owned C error details in the existing C API and document its rules.
Read the plan and permitted sources, then add failing Rust tests before implementation.
Preserve error codes and output behavior, and verify focused tests, no_std check, and project gate.
Added layout, mapping, text, failure/output, success reset, panic, and concurrency tests; the first focused run fails because the new struct and Fault do not exist. Implementing the shared boundary helpers next.
All 16 C API tests passed. Split the test helper for clippy and supplied the host panic runtime for no-default-features C artifact checks; clippy and that check now pass. Gate found unstable nested-macro formatting; correcting its layout before rerunning.
Moved the nested test-call macro out of the precision macro to make rustfmt stable. Full gate is progressing; additionally checking the C API tests without default features and asserting success against an explicit zero struct.
The C API no-default-features run passed all 14 applicable tests; the full gate passed workspace tests and the validation-report comparison and is running the core no_std suite. Final source review confirms only the two authorized source/documentation files plus this required note changed.
Completed caller-owned details and documentation; focused default tests (16), C API no-default tests (14), the required no-default check, and the project gate all passed, ending GATE GREEN. No git writes, publication, or service operations were performed.
