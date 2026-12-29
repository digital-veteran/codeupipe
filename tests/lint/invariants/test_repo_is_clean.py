# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""This repo's own Python keeps the invariants it lints for."""

import os
import pathlib

from codeupipe_lint.invariants.lint_pipeline import lint_paths

from ._support import REPO

# The places with a `cup: allow-plain` comment. It was 87 before the step contracts were removed:
# nine of them were in the contract code and the wiring linter, which are gone.
# Two more find the languages that have files of their own.
PLAIN_BY_DESIGN = 80
# A language with files of its own has its number in plain_by_design/<language>.txt, so that a new language
# does not change a line that another one changes.
PLAIN_BY_LANGUAGE = pathlib.Path(__file__).parent / "plain_by_design"

CHECKED = ["packages/codeupipe/codeupipe", "conformance", "scorecard", "packages/codeupipe-lint/codeupipe_lint",
           "packages/codeupipe-add/codeupipe_add", "tests", "examples"]


def test_repo_python_has_no_invariant_violations():
    out = lint_paths([os.path.join(REPO, p) for p in CHECKED], exclude=["*/tests/lint/fixtures/*"])
    assert out.get("errors") == []
    # No finding and no warning: the repository passes its own linter in strict mode.
    assert [f.format() for f in out.get("findings")] == []
    # The only comments that allow a finding are for CUP-I008, on code that is plain for a reason that
    # the comment gives: a primitive itself, a visitor of a syntax tree, the entry of a program, a test
    # harness. The number is here so that a new one is a change that someone sees.
    allowed = out.get("suppressed")
    plain = [f for f in allowed if f.rule == "CUP-I008"]
    expected = PLAIN_BY_DESIGN + sum(int(path.read_text()) for path in PLAIN_BY_LANGUAGE.glob("*.txt"))
    assert len(plain) == expected, sorted({f.path for f in plain})
    # One more comment, for another rule: the conformance runner reads the State of the pipeline of a
    # case, because that State is what it reports.
    other = [(f.rule, pathlib.Path(f.path).name) for f in allowed if f.rule != "CUP-I008"]
    assert other == [("CUP-I003", "run_dynamic_filter.py")]
