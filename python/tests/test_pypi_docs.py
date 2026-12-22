# Copyright 2026 Kevin J. Rice
"""Check the PyPI sidebar documents: install guide, wheel notes and Python notes."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
DOCS = {
    "Install": ROOT / "docs" / "python-install.md",
    "Wheels": ROOT / "docs" / "python-wheels.md",
    "Python notes": ROOT / "docs" / "python-notes.md",
}
BASE = "https://github.com/ricemath/ricemath-unitary/blob/main/"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
RUN_DOCS = ("python-install.md", "python-notes.md")


def python_blocks(path: Path) -> list[str]:
    """Return the code of each python block of a document."""
    text = path.read_text(encoding="utf-8")
    return re.findall(r"^```python\n(.*?)^```$", text, re.DOTALL | re.MULTILINE)


BLOCKS = [
    pytest.param(code, id=f"{name}-{index}")
    for name in RUN_DOCS
    for index, code in enumerate(python_blocks(ROOT / "docs" / name))
]


@pytest.mark.parametrize("path", DOCS.values(), ids=DOCS.keys())
def test_document_exists_with_title_and_clean_words(path: Path) -> None:
    """Given a document, when read, then it starts with a title and has no forbidden word."""
    text = path.read_text(encoding="utf-8")
    assert text.startswith("# "), path
    for word in FORBIDDEN:
        assert word not in text, (path.name, word)


@pytest.mark.parametrize("path", DOCS.values(), ids=DOCS.keys())
def test_relative_links_point_to_files(path: Path) -> None:
    """Given a document, when its relative links are read, then each names an existing file."""
    links = re.findall(r"\]\(([^)]+)\)", path.read_text(encoding="utf-8"))
    for link in links:
        if re.match(r"[a-z]+:", link) or link.startswith("#"):
            continue
        target = (path.parent / link.split("#", 1)[0]).resolve()
        assert target.is_file(), (path.name, link)


def test_install_guide_content() -> None:
    """Given the install guide, when read, then it has pip, versions, venv, build and library."""
    text = DOCS["Install"].read_text(encoding="utf-8")
    for part in (
        "pip install pyrmathunitary",
        "3.11",
        "cp311-abi3",
        ".venv/bin/activate",
        ".venv\\Scripts\\Activate.ps1",
        "maturin build --release --locked",
        "RICEMATH_UNITARY_LIB",
        "LibraryNotFoundError",
        "pip uninstall pyrmathunitary",
    ):
        assert part in text, part


def test_wheel_notes_list_each_workflow_platform() -> None:
    """Given wheels.yml, when the wheel notes are read, then each platform has a table row."""
    workflow = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(
        encoding="utf-8"
    )
    platforms = re.findall(r"- \{ name: (\S+), os: ([^,]+),", workflow)
    assert platforms
    rows = [
        r
        for r in DOCS["Wheels"].read_text(encoding="utf-8").splitlines()
        if r.startswith("|")
    ]
    for name, runner in platforms:
        assert [
            r
            for r in rows
            if f"`{runner}`" in r and f"`{name}`" in r and "cp311-abi3" in r
        ], name
    text = DOCS["Wheels"].read_text(encoding="utf-8")
    for part in ("pyrmathunitary._native_pyo3", "py.typed", "_native.py"):
        assert part in text, part


def test_python_notes_cover_the_topics() -> None:
    """Given the Python notes, when read, then the required topics have headings."""
    text = DOCS["Python notes"].read_text(encoding="utf-8")
    headings = [line[3:] for line in text.splitlines() if line.startswith("## ")]
    for heading in (
        "Number types",
        "Errors",
        "Threads and the GIL",
        "Differences from the Rust API",
    ):
        assert heading in headings, heading
    assert "BACKEND" in text


def test_pyproject_urls_and_readme_links() -> None:
    """Given pyproject.toml and the readme, when read, then both name the three documents."""
    project = tomllib.loads(
        (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    )
    urls = project["project"]["urls"]
    readme = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
    install = readme.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    for key, path in DOCS.items():
        url = BASE + path.relative_to(ROOT).as_posix()
        assert urls[key] == url, key
        assert f"]({url})" in install, key
    if (ROOT / "CHANGELOG.md").is_file():
        assert urls["Changelog"] == BASE + "CHANGELOG.md"
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert urls[key].startswith("https://"), key


@pytest.mark.parametrize("code", BLOCKS)
def test_python_block_runs(code: str, tmp_path: Path) -> None:
    """Given a python block of the install guide or the notes, when it runs, then it succeeds."""
    if code.startswith("# not run"):
        pytest.skip("block marked # not run")
    script = tmp_path / "block.py"
    script.write_text(code, encoding="utf-8")
    with contextlib.redirect_stdout(io.StringIO()):
        runpy.run_path(str(script), run_name="__main__")
