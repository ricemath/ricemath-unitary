# Copyright 2026 Kevin J. Rice
"""Check the PyPI readme of python/README.md, its examples and the package metadata."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pyrmathunitary
import pytest

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
PYPROJECT = ROOT / "python" / "pyproject.toml"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/", "fixture", "PLAN.md")
SECTIONS = (
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
)
FUNCTION_FIELDS = (
    "**In plain words:**",
    "**Call:**",
    "**Inputs:**",
    "**Result:**",
    "**Errors:**",
    "**Example:**",
    "**Method:**",
)


def example_pairs(text: str) -> list[tuple[str, str]]:
    """Return (python block, text block) for each python block that a text block follows."""
    body = r"((?:(?!^```).*\n)*)"
    pattern = rf"^```python\n{body}^```\n\n(?:Output:\n\n)?```text\n{body}^```$"
    return re.findall(pattern, text, re.MULTILINE)


def public_functions() -> list[str]:
    """Return the f64 function names of the package."""
    names = [n for n in dir(pyrmathunitary) if callable(getattr(pyrmathunitary, n))]
    return sorted(
        n
        for n in names
        if n[0].islower() and not n.endswith("_f32") and not n.startswith("_")
    )


def test_readme_has_examples() -> None:
    """Given the readme, when read, then it has an example for each function and the start."""
    pairs = example_pairs(README.read_text(encoding="utf-8"))
    assert len(pairs) >= len(public_functions()) + 2


def test_readme_example_output(tmp_path: Path) -> None:
    """Given the readme, when each example runs, then it prints the output block after it."""
    pairs = example_pairs(README.read_text(encoding="utf-8"))
    for index, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{index}.py"
        script.write_text(code, encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            runpy.run_path(str(script), run_name="__main__")
        assert output.getvalue() == expected, code


def test_readme_sections_and_links() -> None:
    """Given the readme, when read, then it has the sections in order and absolute links."""
    text = README.read_text(encoding="utf-8")
    assert text.splitlines()[0] == "# pyrmathunitary"
    assert "pip install pyrmathunitary\n" in text
    body = re.sub(r"^```.*?^```$", "", text, flags=re.DOTALL | re.MULTILINE)
    headings = [line[3:] for line in body.splitlines() if line.startswith("## ")]
    assert headings == list(SECTIONS)
    assert text.rstrip().endswith("<!-- user-page -->")
    assert "justanyone.com" in text
    assert "MIT" in text
    assert "Apache" in text
    links = re.findall(r"\]\(([^)]*)\)", text)
    assert links
    anchors = set()
    for link in links:
        if link.startswith("#"):
            anchors.add(link[1:])
        else:
            assert link.startswith("https://"), link
    functions = set(re.findall(r"^### `(\w+)`$", text, re.MULTILINE))
    assert anchors <= functions | {"r"}, anchors - functions
    for word in FORBIDDEN:
        assert word not in text, word


def test_each_function_has_a_section() -> None:
    """Given the package, when the readme is read, then each function has all seven parts."""
    text = README.read_text(encoding="utf-8")
    parts = re.split(r"^### `(\w+)`$", text, flags=re.MULTILINE)
    sections = {
        parts[i]: parts[i + 1].split("\n## ", 1)[0] for i in range(1, len(parts), 2)
    }
    assert sorted(sections) == public_functions()
    for name, body in sections.items():
        for field in FUNCTION_FIELDS:
            assert field in body, f"{name}: {field}"
        assert f"`{name}_f32`" in body, name


def test_pyproject_metadata() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the urls are set."""
    raw = PYPROJECT.read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', raw, re.MULTILINE)
    project = tomllib.loads(raw)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert "\n" not in project["description"]
    assert project["keywords"]
    assert not [c for c in project["classifiers"] if c.startswith("License ::")]
    urls = project["urls"]
    base = "https://github.com/ricemath/ricemath-unitary"
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        assert urls[key].startswith(base), key
    assert urls["Issues"] == base + "/issues"
    assert urls["Changelog"] == base + "/blob/main/CHANGELOG.md"


def test_python_guide_install() -> None:
    """Given docs/python.md, when read, then Install has pip and a source build only."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    install = text.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathunitary" in install
    assert "maturin build" in install
    assert "not published" not in text
    assert "not yet published" not in text


@pytest.mark.parametrize("name", ["rx", "kak_decompose"])
def test_functions_are_public(name: str) -> None:
    """Given the package, when its names are listed, then the functions are public."""
    assert name in public_functions()
