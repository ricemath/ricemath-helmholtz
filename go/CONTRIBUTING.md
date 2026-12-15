# Contribute to helmholtz

The Go code is a port of the Rust crate in this repository.
Its behaviour comes from that crate and the repository's `spec/` files.
Start a behaviour change there. Then update the Go port to match.

## Tests

Run `go test ./...` from `go/`.
Run `tools/gate.sh` from the repository root for all checks.
The gate sets `GOPROXY=off` and ends with `GATE GREEN` on success.

Files in `testdata/fixtures/` are copies of the repository's `tests/fixtures/`.
The gate checks that each copy matches its source.
The repository's `tools/oracle/` generators make these test coefficients.
Do not edit fixture values by hand.

## Format and lint

Run `gofumpt -w .` and `goimports -w .` from `go/`.
The gate checks their output and runs `go vet`, `staticcheck`, and `golangci-lint`.
See [.golangci.yml](.golangci.yml) for the enabled linters.
The gate runs race tests, cross builds, and C wrapper tests with `ricemath_capi`.

## Report a problem

Use the [issue tracker](https://github.com/ricemath/ricemath-helmholtz/issues).
Give the library version, inputs, error, and expected result.
See [README.md](README.md) for the API and [INSTALL.md](INSTALL.md) for setup.
