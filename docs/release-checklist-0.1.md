# Release 0.1 owner checklist

Version 0.1.0 is prepared and has not been published. Only the owner performs the first publish.
The preparation run leaves `publish = false` in place and creates no tag.

1. Remove `publish = false` from `Cargo.toml` after reviewing the release contents.
2. Run `nice -n 10 tools/gate.sh`; require exit status 0 and the last line `GATE GREEN`.
3. Run `nice -n 10 cargo package --offline --locked --list` and review the package file list.
4. Run `nice -n 10 cargo publish --dry-run -j 2` and require success before publishing.
5. Run `nice -n 10 cargo publish -j 2` for the first publish.
6. Tag the published revision `v0.1.0` with `git tag v0.1.0`.

## Package contents from the preparation run

Command: `nice -n 10 cargo package --offline --locked --list`.
The list below records its output with publishing still disabled. Cargo generates `Cargo.toml.orig`
and normalizes `Cargo.toml` for the package. Review the list again at step 3 before publishing.

`tests/fixtures/` and `tools/` are both included in the package, as listed below.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-1bfad578ad9742f7a62552bc95c23b29.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/ancillary.yaml`
- `spec/density.yaml`
- `spec/flash.yaml`
- `spec/ideal.yaml`
- `spec/residual.yaml`
- `spec/saturation.yaml`
- `spec/saturation_p.yaml`
- `spec/state.yaml`
- `spec/virial.yaml`
- `src/ancillary.rs`
- `src/density.rs`
- `src/error.rs`
- `src/flash.rs`
- `src/float.rs`
- `src/fluid.rs`
- `src/ideal.rs`
- `src/lib.rs`
- `src/residual.rs`
- `src/saturation.rs`
- `src/saturation_p.rs`
- `src/state.rs`
- `src/virial.rs`
- `tests/ancillary.rs`
- `tests/common/mod.rs`
- `tests/density.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/flash.rs`
- `tests/ideal.rs`
- `tests/replay_guard.rs`
- `tests/residual.rs`
- `tests/saturation.rs`
- `tests/saturation_p.rs`
- `tests/state.rs`
- `tests/virial.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`
- `tools/oracle/routex.py`

## crates.io package

The `include` list of `Cargo.toml` now limits the package; the list above is from before that change.
Output line of the gate step `crates.io package: file list and size`:
`crates.io package: 126 files, archive 445012 bytes`.

Extra paths (the gate holds them in `EXTRA`), each read by `tests/doc_examples.rs`:

- `docs/metadata.toml`: read by `package_metadata_is_search_ready`.
- `docs/guide/**`: read by `guide_pages_have_sections_and_tested_blocks`,
  `readme_and_guide_links_resolve` and `guide_index_covers_readme_tasks_and_questions`.
- `PLAN.md`, `spec/**`, `docs/validation-report.json`, `docs/c-api.md`, `docs/excel.md`,
  `docs/excel-xll.md`, `docs/go.md`, `docs/matlab.md`, `docs/perl.md`, `docs/python.md`,
  `docs/wasm.md`: link targets that `readme_and_guide_links_resolve` checks in `README.md` and the guide.

Not packed: `tests/fn_docs_check.rs`, `tests/gen_fixtures.rs` and `tests/lint_gate.rs` (negated
`include` patterns). They test the repository tools and read `tools/`, `.cargo/`, `capi/` and
`excel-xll/`, which the package does not hold. The gate still runs them in the repository.

Trusted publishing, owner steps after the first publish by hand:

1. crates.io: open the crate settings of `ricemath-helmholtz`, section Trusted Publishing, and add
   repository `ricemath/ricemath-helmholtz-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: create the environment `crates-io` in the repository settings and set required reviewers.
3. For a later version: set the version in `Cargo.toml` and push the tag `v<version>`. The workflow
   `release.yml` runs the gate, checks the tag against the version and publishes with a short-lived token.
   It publishes nothing for a version that is on crates.io.

Proof run once (2026-12-07), not a gate step:

- `cargo package --allow-dirty --offline`, last line:
  `Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.09s`.
- `cargo test --offline` in a copy of `package/ricemath-helmholtz-0.1.0/` of the cargo target folder,
  in a temporary folder outside the repository (removed after the run), exit 0, last line:
  `all doctests ran in 1.21s; merged doctests compilation took 1.10s`.
