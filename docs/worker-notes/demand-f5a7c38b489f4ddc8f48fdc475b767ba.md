I will inspect the retained MATLAB slice and buffer implementation and reproduce the reported gate failure.
I will preserve the existing task scope and acceptance criteria, and use the declared project gate.
I will change only authorized implementation files if a correction is needed; protected-path blockers will be reported.
Inspection found 14 of 15 requested families bound; saturation_p_from_ancillary and other fluid-struct APIs are still skipped. The full gate is running to reproduce the retained finding.
The reported metadata regression passes in a focused Rust run. Added the missing no-skipped-exports regression first; next extend header-driven struct marshalling to bind the remaining requested wrapper.
