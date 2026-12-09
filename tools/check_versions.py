"""Fail when the version of python/pyproject.toml differs from the version of the root Cargo.toml."""

import pathlib
import sys
import tomllib


def check(cargo: str, pyproject: str) -> list[str]:
    """Return the errors for the texts of Cargo.toml and python/pyproject.toml."""
    crate = tomllib.loads(cargo).get("package", {}).get("version")
    python = tomllib.loads(pyproject).get("project", {}).get("version")
    if not isinstance(crate, str):
        return ["Cargo.toml has no package version"]
    if python != crate:
        return [f"python/pyproject.toml version {python} differs from Cargo.toml version {crate}"]
    return []


def self_test() -> list[str]:
    """Return the cases for which check gives the wrong answer."""
    cargo = '[package]\nversion = "1.2.3"\n'
    cases = (
        ("same version", cargo, '[project]\nversion = "1.2.3"\n', False),
        ("other python version", cargo, '[project]\nversion = "1.2.4"\n', True),
        ("no python version", cargo, "[project]\n", True),
        ("no crate version", "[package]\n", "[project]\n", True),
    )
    return [name for name, rust, python, fails in cases if bool(check(rust, python)) != fails]


def main() -> int:
    """Check the repository files, or the check itself with --self-test."""
    if "--self-test" in sys.argv[1:]:
        errors = [f"self-test failed: {name}" for name in self_test()]
    else:
        cargo = pathlib.Path("Cargo.toml").read_text(encoding="utf-8")
        pyproject = pathlib.Path("python/pyproject.toml").read_text(encoding="utf-8")
        errors = check(cargo, pyproject)
    for error in errors:
        print(f"check_versions: {error}", file=sys.stderr)
    if not errors:
        print("check_versions: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
