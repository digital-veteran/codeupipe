# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""This repo's own Python has no anonymous steps, except where a test
exercises the runtime's refusal (suppressed with ``cup: allow-anonymous``)."""

import os
import pathlib

from codeupipe_lint.anonymous_steps.lint_pipeline import lint_paths

from ._support import REPO

CHECKED = ["packages/codeupipe/codeupipe", "conformance/runners/python", "scorecard", "tests/core", "tests/compile",
           "tests/scorecard", "tests/conformance"]
INTENTIONAL = {"tests/compile/test_export_refusals.py",
               "tests/core/test_add_valve.py", "tests/core/test_step_labels.py"}


def test_repo_python_has_no_anonymous_steps():
    out = lint_paths([os.path.join(REPO, p) for p in CHECKED])
    assert out.get("errors") == []
    assert [f.format() for f in out.get("findings")] == []


def test_suppressions_are_only_in_tests_that_exercise_the_refusal():
    out = lint_paths([os.path.join(REPO, p) for p in CHECKED])
    suppressed = {pathlib.Path(os.path.relpath(f.path, REPO)).as_posix() for f in out.get("suppressed")}
    assert suppressed and suppressed <= INTENTIONAL
