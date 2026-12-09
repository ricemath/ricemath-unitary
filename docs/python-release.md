# Releasing pyrmathunitary to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them on a `py-v*` tag,
with PyPI trusted publishing (no token and no secret). Nothing is uploaded by a branch push or by a
manual run (`workflow_dispatch`): the publish job runs only for a `py-v*` tag.

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version` in
the root `Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI release is `0.1.1`,
and its tag is `py-v0.1.1`.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first tag. It needs these fields:

| Field | Value |
| --- | --- |
| PyPI project | `pyrmathunitary` |
| Owner | `ricemath` |
| Repository | `ricemath-unitary` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |

## Release steps

1. For a release after `0.1.1`, bump the crate version in every package of the repository, also
   `version` in `python/pyproject.toml`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The `wheels` jobs build the wheels for each platform. The `publish` job then checks that the
   `version` in `python/pyproject.toml` equals the tag without `py-v`, checks that every file in `dist`
   starts with `pyrmathunitary-`, and uploads them to PyPI.

If the version check fails, nothing is uploaded. Fix the version on `main`, then tag again with the
matching version.

The Rust tag `v*` does not start this workflow.
