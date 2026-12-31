"""Validate the repository's GitHub Actions workflow YAML and step forms."""

from __future__ import annotations

import argparse
import importlib
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType


def load_yaml() -> ModuleType:
    """Return the YAML parser, failing clearly when the gate image lacks it."""
    try:
        return importlib.import_module("yaml")
    except ImportError as error:
        message = "workflow validation requires PyYAML; parser is unavailable"
        raise RuntimeError(message) from error


def validate_text(path: str, text: str, parser: ModuleType) -> list[str]:
    """Return validation errors for one workflow file."""
    try:
        document = parser.safe_load(text)
    except parser.YAMLError as error:
        return [f"{path}: invalid YAML: {error}"]
    if not isinstance(document, dict):
        return [f"{path}: workflow must be a YAML mapping"]
    jobs = document.get("jobs")
    if not isinstance(jobs, dict) or not jobs:
        return [f"{path}: workflow must have a non-empty jobs mapping"]

    errors = []
    for job_name, job in jobs.items():
        if not isinstance(job, dict) or "steps" not in job:
            continue
        steps = job["steps"]
        if not isinstance(steps, list):
            errors.append(f"{path}: job {job_name!r} steps must be a list")
            continue
        for index, step in enumerate(steps, start=1):
            if not isinstance(step, dict):
                errors.append(f"{path}: job {job_name!r} step {index} must be a mapping")
                continue
            has_run = "run" in step
            has_uses = "uses" in step
            if has_run == has_uses:
                errors.append(
                    f"{path}: job {job_name!r} step {index} must have exactly one of run and uses"
                )
    return errors


def validate_directory(directory: Path, parser: ModuleType) -> list[str]:
    """Validate every YAML workflow file in a directory."""
    files = sorted(
        path
        for path in directory.iterdir()
        if path.is_file() and path.suffix in {".yml", ".yaml"}
    )
    if not files:
        return [f"{directory}: no workflow YAML files found"]
    errors = []
    for path in files:
        try:
            errors.extend(validate_text(path.as_posix(), path.read_text(encoding="utf-8"), parser))
        except OSError as error:
            errors.append(f"{path}: cannot read workflow: {error}")
    return errors


def self_test(parser: ModuleType) -> None:
    """Check the validator accepts good YAML and names each broken input."""
    valid = (
        "jobs:\n  check:\n    steps:\n      - run: echo ok\n"
        "      - uses: actions/checkout@0123456789012345678901234567890123456789\n"
    )
    valid_errors = validate_text("valid.yml", valid, parser)
    assert not valid_errors
    cases = [
        ("broken.yml", "jobs:\n  check:\n    steps:\n      - run: [\n"),
        ("no-jobs.yml", "name: missing jobs\n"),
        ("missing-step.yml", "jobs:\n  check:\n    steps:\n      - name: missing command\n"),
        (
            "both-step.yml",
            (
                "jobs:\n  check:\n    steps:\n      - run: echo ok\n"
                "        uses: actions/checkout@0123456789012345678901234567890123456789\n"
            ),
        ),
    ]
    for name, text in cases:
        errors = validate_text(name, text, parser)
        has_error = bool(errors)
        names_file = has_error and name in errors[0]
        assert has_error
        assert names_file, f"{name}: {errors}"
    broken_errors = validate_text("broken.yml", cases[0][1], parser)
    assert "invalid YAML" in broken_errors[0]


def main() -> int:
    """Run workflow validation and return a process status."""
    argument_parser = argparse.ArgumentParser(description=__doc__)
    argument_parser.add_argument(
        "directory", nargs="?", type=Path, default=Path(".github/workflows")
    )
    argument_parser.add_argument("--self-test", action="store_true")
    args = argument_parser.parse_args()
    try:
        parser = load_yaml()
    except RuntimeError as error:
        print(f"workflow validation: {error}", file=sys.stderr)
        return 1
    if args.self_test:
        try:
            self_test(parser)
        except AssertionError as error:
            print(f"workflow validation self-test failed: {error}", file=sys.stderr)
            return 1
        print("workflow validation self-test passed")
        return 0
    errors = validate_directory(args.directory, parser)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"workflow YAML and steps valid: {args.directory}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
