# Release of the Python package pyrmathhelmholtz

The package is published to PyPI by `.github/workflows/wheels.yml`, job `publish`, with PyPI trusted
publishing. No token and no secret are used. The workflow runs only when a tag `py-v*` is pushed.

## Version

The version of the Python package follows the version of the crate: `version` in `python/pyproject.toml`
equals `version` in the root `Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI
release is 0.1.1 and its tag is `py-v0.1.1`.

## Release steps

1. Bump `version` in the root `Cargo.toml` and in `python/pyproject.toml` (the tag must carry the same
   version).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The workflow builds the wheels on each platform, checks that the version of `python/pyproject.toml`
   equals the tag, and publishes the wheels to PyPI.

The Rust tag `v*` (for example `v0.1.0`) does not start this workflow.

## Trusted publisher (set up once, before the first tag)

Add a trusted publisher on PyPI for the project `pyrmathhelmholtz` with these fields:

- PyPI project: `pyrmathhelmholtz`
- Owner: `ricemath`
- Repository: `ricemath-helmholtz`
- Workflow: `wheels.yml`
- Environment: `pypi`
