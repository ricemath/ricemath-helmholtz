# worker notes demand-8b402b442cf445f9aac9e77f6c36aac0
Plan: add /benches/** to Cargo.toml include; add tools/check_package_files.py (tomllib, self-test); call it from tools/gate.sh; one CHANGELOG line.
Why: packed sdist lacks bench files, so builds fail by chance.
- moved check_package_files call into its own gate step so gate-prerequisites.mjs package harness passes
- tests pass: node --test gate-prerequisites (98/0), check_package_files.py exit 0. committing.
