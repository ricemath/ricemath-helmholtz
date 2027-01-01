Implement HELM-NUMBER-FORMS-C from the existing number-form index and C binding generator.
Read repository rules, preserve existing ABI and fixture data, and generate numeric wrappers.
Use focused Rust/C tests and generator/lint checks; the full gate is reserved for the factory.
Confirmed 47 rounded ratio entries; existing native f32 exports remain the implementation. Added a coverage test before the generator.
Generated 92 C exports. Index example replay found NaN sentinel comparisons in two flash results; adjusting the comparison while preserving numeric values. Updated header consumers and deferred-language explanations.
The 46 bound indexed example tests now exercise ratio and integer calls. Cross-language generation exposed the new signed 64-bit record in Swift and COBOL; their generators now handle or omit it explicitly.
All 138 generated example tests and four coverage/edge tests pass; CAPI clippy is clean. The C example prints f32 195.801 Pa and ratio/i64 195.802 Pa. Finishing documentation and focused language checks.
Java and PHP header coverage passed. Workspace clippy, fixture integrity, bibliography, function docs and basics passed. Added pre-conversion model and coefficient validation to retain C error ordering.
C# strict build, formatting and all tests passed, including header coverage and 12056 fixture rows. Pre-conversion model validation now has an edge test for error precedence.
Kotlin header coverage passed. Added the executable C Number types example to the number-form gate part. Running Swift, R and wasm coverage with local build artifacts.
Swift, Kotlin, R and wasm focused header coverage passed. Shared coverage self-test accepts 253 functions across 13 languages; MATLAB and COBOL generators remain current. Shellcheck is absent; shell syntax check is used locally.
Final source checks are clean: generated files, no_std forms, ABI pins, C static exports, JavaScript syntax and lint baselines. The full gate remains assigned to the factory as required by the session budget.
Completed: 92 generated C exports, 138 generated example tests and six edge/coverage tests; std and no_std pass. Preserved all plain API pins and fixture results. One Number types section per C page; generated/header checks and lint checks pass. Full gate is deferred to the factory.
Final verification: all 144 new C form tests also pass without default features; no whitespace, exact-number or lint-baseline findings. Work is ready for the factory full gate.
