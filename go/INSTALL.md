# Install helmholtz

## Requirements

Use Go 1.24 or later. The pure Go package uses the standard library only.
It needs no C compiler, cgo, or other module.

## Add the module

Run this command in your application's module:

```sh
go get ricemath.com/helmholtz@latest
```

To select a fixed version, use:

```sh
go get ricemath.com/helmholtz@v0.1.2
```

The import line is `import "ricemath.com/helmholtz"`.
See the [user page](README.md) for complete calculation examples.

## Check the installation

Save this 10-line program as `main.go` in your application's module:

```go
package main

import (
    "fmt"
    "ricemath.com/helmholtz"
)

func main() {
    fmt.Println(helmholtz.Version)
}
```

Run `go run .`. The program prints the installed library version.

## Direct and offline builds

With `GOPROXY=direct`, use Go 1.25 or later.
The ricemath.com go-import page names the repository's `go/` folder.
Go reads this folder field from version 1.25.

For offline builds, first fetch the module on a connected machine.
Run `go mod vendor` in your application's module.
Copy the application and its `vendor/` folder to the offline machine.
Build with `go build -mod=vendor ./...` there.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-helmholtz
cd ricemath-helmholtz/go
go test ./...
```

The repository-only tests run in this clone.
They skip when the module is outside the repository.
The module's own documentation tests run in both places.
See [CONTRIBUTING.md](CONTRIBUTING.md) for all checks.

## Maintainers: optional cgo package

The `cgo/` package calls the Rust C library.
It needs a C compiler and a matching static library from this checkout.
From the repository root, run `cargo build --release -p ricemath-helmholtz-capi`.
Then run `go test -tags ricemath_capi ./...` from `go/` with cgo enabled.
The build tag `ricemath_capi` enables these wrappers.
Use the pure Go package for builds without the repository's C library.
