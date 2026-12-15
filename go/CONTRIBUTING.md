# Contribute to helmholtz

The Go code is a port of the Rust crate in this repository.
Its behaviour comes from that crate and the repository's `spec/` files.
Start a behaviour change there. Then update the Go port to match.
The library uses the Go standard library only.

## Tests

Run `go test ./...` from `go/`.
Run `tools/gate.sh` from the repository root for all checks.
The last line of a successful gate is `GATE GREEN`.
The gate sets `GOPROXY=off` and does not fetch Go modules.

Files in `testdata/fixtures/` are copies of the repository's `tests/fixtures/`.
The gate checks that each copy matches its source.
Do not edit fixture values by hand.
The repository's `tools/oracle/` generators make them.
The tests use made-up coefficients, not real-fluid data.

## Format and lint

Run `gofumpt -w .` and `goimports -w .` from `go/`.
The gate checks that `gofumpt -l go` and `goimports -l go` print nothing.
It also runs `go vet`, `staticcheck`, and `golangci-lint`.
See [.golangci.yml](.golangci.yml) for the enabled linters.
The gate checks the optional C wrappers with the `ricemath_capi` tag.
It runs race tests and cross builds too.

## Report a problem

Use the [issue tracker](https://github.com/ricemath/ricemath-helmholtz/issues).
Give the library version, inputs, error, and expected result.
See [README.md](README.md) for the API and [INSTALL.md](INSTALL.md) for setup.
