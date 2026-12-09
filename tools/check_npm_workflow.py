"""Check .github/workflows/npm.yml with plain text rules (standard library only).

The workflow cannot publish in the factory, so the gate checks its structure offline:
the tag pattern npm-v*, a publish that runs only for an npm-v tag and only from the
environment npm, a manual run that runs npm publish --dry-run, the tag/version check,
and a 40-hex commit pin with a version comment on every uses: line.

Usage: check_npm_workflow.py [FILE]   (default .github/workflows/npm.yml)
       check_npm_workflow.py --self-test
Each error names the file and the line.
"""

import pathlib
import re
import sys

DEFAULT = ".github/workflows/npm.yml"
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # (?:v\d+(?:\.\d+)*|stable)\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP = re.compile(r"^      - ")
KEY = re.compile(r"^ {0,5}\S")
TAGS = re.compile(r"^    tags:\s*\[(.*)\]\s*$")
PUBLISH = re.compile(r"(?:run:\s*|^\s+)npm publish\b")
DRY_RUN = "--dry-run"
ENVIRONMENT = re.compile(r"^    environment:\s*(?:name:\s*)?npm\s*$", re.MULTILINE)
ENVIRONMENT_NAME = re.compile(r"^    environment:\n      name: npm\s*$", re.MULTILINE)
DISPATCH = "github.event_name == 'workflow_dispatch'"
TAG_RUN = "github.ref_type == 'tag'"
Error = tuple[int, str]


def jobs_block(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Map each job name to the index range [start, end) of its lines under jobs:."""
    starts: list[tuple[str, int]] = []
    in_jobs = False
    for index, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
        elif re.match(r"^\S", line):
            in_jobs = False
        match = JOB.match(line) if in_jobs else None
        if match:
            starts.append((match.group(1), index))
    ends = [start for _, start in starts[1:]] + [len(lines)]
    return {name: (start, end) for (name, start), end in zip(starts, ends, strict=True)}


def job_at(blocks: dict[str, tuple[int, int]], index: int) -> str | None:
    """Return the name of the job that holds the line at index."""
    for name, (start, end) in blocks.items():
        if start <= index < end:
            return name
    return None


def step_at(lines: list[str], index: int, end: int) -> tuple[int, int]:
    """Return the index range of the step that holds the line at index, within a job.

    A step starts at a line '      - ' and ends before the next step or the next job key.
    """
    start = index
    while start > 0 and not STEP.match(lines[start]) and not KEY.match(lines[start]):
        start -= 1
    if not STEP.match(lines[start]):
        return start, start + 1
    stop = start + 1
    while stop < end and not STEP.match(lines[stop]) and not KEY.match(lines[stop]):
        stop += 1
    return start, stop


def job_if(lines: list[str], start: int, end: int) -> str:
    """Return the job-level if: line of a job, or an empty string."""
    for line in lines[start:end]:
        if line.startswith("    if:"):
            return line
    return ""


def check_tags(lines: list[str]) -> list[Error]:
    """Find the push trigger and require exactly the tag pattern npm-v*."""
    tags = [
        (number, [v.strip().strip("\"'") for v in m.group(1).split(",") if v.strip()])
        for number, line in enumerate(lines, 1)
        if (m := TAGS.match(line))
    ]
    if len(tags) == 1 and tags[0][1] == ["npm-v*"]:
        return []
    found = tags[0][1] if tags else "no tags line"
    number = tags[0][0] if tags else 1
    return [(number, f"on.push.tags must be exactly npm-v*, found {found}")]


def publish_errors(
    lines: list[str], blocks: dict[str, tuple[int, int]], number: int
) -> list[Error]:
    """Return the errors of one npm publish line that has no --dry-run."""
    index = number - 1
    job = job_at(blocks, index)
    if job is None:
        return [(number, "npm publish without --dry-run is outside any job")]
    start, end = blocks[job]
    s_start, s_end = step_at(lines, index, end)
    step_ifs = [x for x in lines[s_start:s_end] if x.lstrip().startswith("if:")]
    cond = " ".join([job_if(lines, start, end), *step_ifs])
    errors: list[Error] = []
    if DISPATCH in cond or not (TAG_RUN in cond and "npm-v" in cond):
        message = (
            "npm publish without --dry-run can run on workflow_dispatch or outside an npm-v tag"
        )
        errors.append((number, message))
    job_text = "\n".join(lines[start:end])
    if not (ENVIRONMENT.search(job_text) or ENVIRONMENT_NAME.search(job_text)):
        errors.append((number, f"the publish in job {job} has no environment: npm"))
    return errors


def check_publish(lines: list[str], blocks: dict[str, tuple[int, int]]) -> list[Error]:
    """Report each real publish line that lacks a tag, environment npm, or no dispatch."""
    errors: list[Error] = []
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("#") or not PUBLISH.search(line) or DRY_RUN in line:
            continue
        errors.extend(publish_errors(lines, blocks, number))
    return errors


def check_manual_dry_run(lines: list[str], blocks: dict[str, tuple[int, int]]) -> list[Error]:
    """Require a dry-run publish step that runs on workflow_dispatch."""
    for number, line in enumerate(lines, 1):
        if not (PUBLISH.search(line) and DRY_RUN in line):
            continue
        job = job_at(blocks, number - 1)
        if job is None:
            continue
        s_start, s_end = step_at(lines, number - 1, blocks[job][1])
        if any(DISPATCH in x for x in lines[s_start:s_end]):
            return []
    return [(1, "a manual run (workflow_dispatch) must run npm publish --dry-run")]


def check_version(lines: list[str]) -> list[Error]:
    """Require a step that compares the tag with npm-v plus the package.json version."""
    for i, line in enumerate(lines):
        if "package.json" not in line:
            continue
        s, e = step_at(lines, i, len(lines))
        text = "\n".join(lines[s:e])
        if "npm-v" in text and "exit 1" in text:
            return []
    return [(1, "the tag/version check against wasm/js/package.json is missing")]


def check_pins(lines: list[str]) -> list[Error]:
    """Report each uses: line that does not pin a 40-hex commit with a version comment."""
    return [
        (number, "uses: must pin a 40-hex commit with a version comment")
        for number, line in enumerate(lines, 1)
        if not re.match(r"^\s*#", line) and USES.match(line) and not PIN.match(line)
    ]


def check(text: str) -> list[Error]:
    """Return (line, message) errors of the workflow text; an empty list when correct."""
    lines = text.splitlines()
    blocks = jobs_block(lines)
    return (
        check_tags(lines)
        + check_publish(lines, blocks)
        + check_manual_dry_run(lines, blocks)
        + check_version(lines)
        + check_pins(lines)
    )


DISPATCH_DRY = (
    "        if: github.event_name == 'workflow_dispatch'\n"
    "        run: npm publish --dry-run --access public"
)
DISPATCH_LIVE = (
    "        if: github.event_name == 'workflow_dispatch'\n        run: npm publish --access public"
)
TAG_CHECK_FAIL = (
    'if [ "$GITHUB_REF_NAME" != "$want" ]; then echo "tag $GITHUB_REF_NAME does not '
    'match $want" >&2; exit 1; fi'
)
TAG_CHECK_NOFAIL = (
    'if [ "$GITHUB_REF_NAME" != "$want" ]; then echo "tag $GITHUB_REF_NAME does not '
    'match $want" >&2; fi'
)
CHECKOUT_PIN = "uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2"

MUTATIONS = (
    ("tags: ['npm-v*']", "tags: ['v*']"),
    (
        "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
        "    if: always()\n",
    ),
    ("    environment: npm\n", ""),
    (
        DISPATCH_DRY,
        DISPATCH_LIVE,
    ),
    (
        TAG_CHECK_FAIL,
        TAG_CHECK_NOFAIL,
    ),
    (
        CHECKOUT_PIN,
        "uses: actions/checkout@v4",
    ),
)


def self_test(text: str) -> list[str]:
    """Return the failures: the real file must pass and each mutation must be rejected."""
    failures = []
    real = check(text)
    if real:
        failures.append(f"the real workflow does not pass: {real}")
    for old, new in MUTATIONS:
        if old not in text:
            failures.append(f"mutation source not found: {old!r}")
        elif not check(text.replace(old, new, 1)):
            failures.append(f"mutation not rejected: {old!r} -> {new!r}")
    return failures


def main(argv: list[str]) -> int:
    """Check the workflow file, or run the self-test with --self-test."""
    if "--self-test" in argv:
        path = pathlib.Path(DEFAULT)
        text = path.read_text(encoding="utf-8") if path.exists() else ""
        failures = self_test(text)
        for failure in failures:
            print(f"check_npm_workflow self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print(
            f"check_npm_workflow self-test: {len(MUTATIONS)} mutations rejected, good file accepted"
        )
        return 0
    paths = [a for a in argv if not a.startswith("-")] or [DEFAULT]
    status = 0
    for path in paths:
        text = pathlib.Path(path).read_text(encoding="utf-8")
        errors = check(text)
        for number, message in errors:
            print(f"gate: ERROR: {path}:{number}: {message}", file=sys.stderr)
        if errors:
            status = 1
        else:
            print(f"{path}: tag pattern, dry run, environment npm, version check and pins ok")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
