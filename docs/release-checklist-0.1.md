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

