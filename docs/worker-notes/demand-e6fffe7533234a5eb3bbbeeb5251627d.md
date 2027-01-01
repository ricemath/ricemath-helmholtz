Implement HELM-NUMBER-FORMS-C from the existing number-form index and C binding generator.
Read repository rules, preserve existing ABI and fixture data, and generate numeric wrappers.
Use focused Rust/C tests and generator/lint checks; the full gate is reserved for the factory.
Confirmed 47 rounded ratio entries; existing native f32 exports remain the implementation. Added a coverage test before the generator.
