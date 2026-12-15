# Contribute to helmholtz

The Go code ports this repository's Rust crate and its `spec/` behaviour.
Start a behaviour change there. Then update the Go port to match.

## Tests

Run `go test ./...` from `go/`.
Run `tools/gate.sh` from the repository root for all checks.

The gate checks copies of `tests/fixtures/` in `testdata/fixtures/`.
The repository's `tools/oracle/` generators make these test coefficients.
Do not edit fixture values by hand.

## Format and lint

Run `gofumpt -w .` and `goimports -w .` from `go/`.
The gate checks their output and runs `go vet`, `staticcheck`, and `golangci-lint`.
See [.golangci.yml](.golangci.yml) for the enabled linters.

## Report a problem

Use the [issue tracker](https://github.com/ricemath/ricemath-helmholtz/issues).
Give the library version, inputs, error, and expected result.
