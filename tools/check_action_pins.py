"""Gate check of the action pins, standard library only and offline.

Every `uses: owner/repo@<ref>` line in a workflow file must pin <ref> to a 40-character lowercase
hex commit. This check also refuses the pin pypa/gh-action-pypi-publish@aef6c9b6..., which names a
commit that does not exist in pypa/gh-action-pypi-publish. The real v1.14.3 tag is 7245906f.
The gate has no network, so the check never asks GitHub whether a commit exists.

Usage: python3 -I tools/check_action_pins.py [WORKFLOW_DIR]
       python3 -I tools/check_action_pins.py --self-test
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT_DIR = ROOT / ".github" / "workflows"
BAD_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_SHA = "7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA = re.compile(r"[0-9a-f]{40}")


def check_text(name: str, text: str) -> list[str]:
    """Return one error per bad pin, naming the file and the line number."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        match = USES.match(line)
        if not match:
            continue
        ref = match.group(1)
        if ref.startswith(("./", "docker://")) or "@" not in ref:
            continue
        if ref == BAD_PIN:
            errors.append(
                f"{name}:{number}: pins {BAD_PIN}, a commit that does not exist; "
                f"use {GOOD_SHA} (v1.14.3)"
            )
        elif not SHA.fullmatch(ref.rsplit("@", 1)[1]):
            errors.append(
                f"{name}:{number}: action ref is not a 40-character lowercase hex commit: {ref}"
            )
    return errors


def check_dir(directory: pathlib.Path) -> list[str]:
    """Check every workflow file in the directory and return all the errors."""
    errors = []
    for path in sorted(directory.glob("*.yml")):
        shown = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
        errors.extend(check_text(str(shown), path.read_text(encoding="utf-8")))
    return errors


def self_test() -> None:
    """Check the bad pin, a short sha and a correct file."""
    good = (
        "jobs:\n  p:\n    steps:\n"
        f"      - uses: pypa/gh-action-pypi-publish@{GOOD_SHA} # v1.14.3\n"
        "      - uses: ./local-action\n"
    )
    bad_pin = good.replace(GOOD_SHA, BAD_PIN.split("@", 1)[1])
    short = good.replace(GOOD_SHA, "7245906f")
    errors = check_text("bad-pin.yml", bad_pin)
    assert len(errors) == 1, errors
    assert errors[0].startswith("bad-pin.yml:4:"), errors
    errors = check_text("short.yml", short)
    assert len(errors) == 1, errors
    assert errors[0].startswith("short.yml:4:"), errors
    assert check_text("good.yml", good) == [], check_text("good.yml", good)
    print("check_action_pins self-test ok: bad pin, short sha, correct file")


def main() -> None:
    """Run the self-test, or check the workflow directory and exit non-zero on errors."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return
    directory = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_DIR
    errors = check_dir(directory)
    if errors:
        raise SystemExit("\n".join(errors))
    print("action pins ok")


if __name__ == "__main__":
    main()
