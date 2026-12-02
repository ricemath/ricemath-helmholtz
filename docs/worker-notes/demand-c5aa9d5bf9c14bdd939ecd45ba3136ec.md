Implement caller-owned C error details in the existing C API and document its rules.
Read the plan and permitted sources, then add failing Rust tests before implementation.
Preserve error codes and output behavior, and verify focused tests, no_std check, and project gate.
Added layout, mapping, text, failure/output, success reset, panic, and concurrency tests; the first focused run fails because the new struct and Fault do not exist. Implementing the shared boundary helpers next.
