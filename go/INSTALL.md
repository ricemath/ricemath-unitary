# Install unitary for Go

## Requirements

- The Go version in the `go` line of [go.mod](go.mod).
- No C compiler. The package is pure Go.

## Install

Get the latest version:

```sh
go get ricemath.com/unitary@latest
```

Get a fixed version:

```sh
go get ricemath.com/unitary@v0.1.1
```

Import the package:

```go
import "ricemath.com/unitary"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/unitary"
)

func main() {
	fmt.Println(unitary.Version)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Copy the module into your project with `go mod vendor`. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-unitary
cd ricemath-unitary/go
go test ./...
```

Some tests read files of the repository outside `go/`. They run only in a clone.

## For maintainers

The folder `cgo/` holds an optional cgo package. It builds only with the build tag `ricemath_capi`, a C compiler and the Rust static library. See `cgo/doc.go`.
