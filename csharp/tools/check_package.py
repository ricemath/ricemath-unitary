"""Check the metadata and the files of a RiceMath.Unitary .nupkg against Cargo.toml.

Usage: check_package.py <package.nupkg> <Cargo.toml> <runtime id>...
Standard library only.
"""
import re
import sys
import zipfile
from pathlib import Path

REPO_URL = "https://github.com/ricemath/ricemath-unitary"


def cargo_version(path: str) -> str | None:
    """Return the version in the Cargo.toml at `path`, or None."""
    text = Path(path).read_text(encoding="utf-8")
    found = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    return found.group(1) if found else None


def tag_text(nuspec: str, tag: str) -> str | None:
    """Return the text of the first `tag` element, or None."""
    found = re.search(rf"<{tag}[^>]*>([^<]*)</{tag}>", nuspec)
    return found.group(1) if found else None


def metadata_errors(nuspec: str, names: list[str], version: str | None) -> list[str]:
    """Return the metadata errors of the nuspec."""
    checks = [
        (tag_text(nuspec, "id") == "RiceMath.Unitary", "id is wrong"),
        (tag_text(nuspec, "version") == version, "version differs from Cargo.toml"),
        (tag_text(nuspec, "license") == "MIT OR Apache-2.0", "licence missing or wrong"),
        (tag_text(nuspec, "readme") == "README.md" and "README.md" in names, "readme missing"),
        (f'url="{REPO_URL}"' in nuspec, "repository url missing"),
        (
            (tag_text(nuspec, "projectUrl") or "").rstrip("/") == "https://ricemath.com",
            "project url missing",
        ),
        ("<dependency " not in nuspec, "package has a dependency"),
        ("lib/net10.0/RiceMath.Unitary.xml" in names, "XML documentation missing"),
    ]
    return [message for ok, message in checks if not ok]


def native_errors(names: list[str], rids: list[str]) -> list[str]:
    """Return an error for each runtime id with no native library."""
    return [
        f"no native library for {rid}"
        for rid in rids
        if not any(n.startswith(f"runtimes/{rid}/native/") and not n.endswith("/") for n in names)
    ]


def main(argv: list[str]) -> int:
    """Check the package and return the exit code."""
    pkg, cargo, rids = argv[1], argv[2], argv[3:]
    version = cargo_version(cargo)
    with zipfile.ZipFile(pkg) as z:
        names = z.namelist()
        spec = next(n for n in names if n.endswith(".nuspec"))
        nuspec = z.read(spec).decode("utf-8")
    errors = metadata_errors(nuspec, names, version) + native_errors(names, rids)
    if errors:
        print("PACKAGE CHECK FAILED: " + "; ".join(errors))
        return 1
    print(f"package ok: RiceMath.Unitary {version}")
    return 0


sys.exit(main(sys.argv))
