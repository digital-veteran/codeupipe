# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Wiring rule ids, and the messages that name the fix (packages/codeupipe-lint/README.md)."""

from codeupipe_lint.anonymous_steps.finding import Finding

__all__ = ["RULES", "KEY_NOT_GIVEN", "KEY_OF_ANOTHER_TYPE", "PIPELINE_NOT_CHECKED", "make_finding"]

KEY_NOT_GIVEN = "CUP-W001"
KEY_OF_ANOTHER_TYPE = "CUP-W002"
PIPELINE_NOT_CHECKED = "CUP-W003"

RULES = {
    KEY_NOT_GIVEN: "key-not-given",
    KEY_OF_ANOTHER_TYPE: "key-of-another-type",
    PIPELINE_NOT_CHECKED: "pipeline-not-checked",
}

_FIX = {
    KEY_NOT_GIVEN: ("Let an earlier step ensure it, put it in the requires of the pipeline when the caller gives it, "
                    "or put the Filter in a Valve that asks for it: add_valve(KeyPredicate(key), filter)."),
    KEY_OF_ANOTHER_TYPE: "One of the two types is wrong, or a step between them must change the value.",
    PIPELINE_NOT_CHECKED: ("Any key can then come from the caller, so nothing can be said. Give the pipeline a requires "
                           "with the keys of its input."),
}


def make_finding(place, rule: str, what: str) -> Finding:
    """A warning: a step with no contract can write a key, so the linter cannot be sure."""
    path, line = place
    return Finding(path, line, 1, rule, RULES[rule], "%s. %s" % (what, _FIX[rule]), "python", severity="warning")
