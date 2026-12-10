# Contributing to unitary (Go)

## The Go code is a port

The behaviour comes from the Rust crate and from `spec/` in the repository. A change starts there. Then change the Go code to match.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for all checks. A good run ends with `GATE GREEN`.

## Format and lint

The gate runs these tools: `gofumpt -l`, `goimports -l`, `staticcheck` and `golangci-lint`. The file [.golangci.yml](.golangci.yml) holds the lint settings. The format tools must print nothing.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Dependencies

The Go code uses the standard library only. Do not add a `require` line or a `go.sum` file.

## Problems

Report problems at https://github.com/ricemath/ricemath-unitary/issues.
