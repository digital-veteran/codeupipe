# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CUP-I010: a step contract that no run checks."""

from codeupipe import KeyPredicate, Payload, Pipeline
from codeupipe_lint.invariants.lint_pipeline import lint_paths

from ._support import by_line, expectations, fixture

POSITIVE = fixture("contract_names_positive.py")
NEGATIVE = fixture("contract_names_negative.py")


def contract_findings(path, key="findings"):
    return [one for one in lint_paths([path]).get(key) if one.rule == "CUP-I010"]


def test_flags_exactly_the_marked_lines():
    assert by_line(contract_findings(POSITIVE)) == expectations(POSITIVE)
    assert len(expectations(POSITIVE)) == 10


def test_flags_only_the_line_that_a_comment_allows_in_the_negative_fixture():
    assert contract_findings(NEGATIVE) == []
    assert len(contract_findings(NEGATIVE, "suppressed")) == 1


def test_the_comment_that_allows_one_is_not_stale():
    assert [one for one in lint_paths([NEGATIVE]).get("findings") if one.rule == "CUP-I009"] == []


def test_the_message_gives_the_right_name():
    assert "The name is `requires`" in contract_findings(POSITIVE)[0].message


def test_it_is_a_finding_and_not_a_warning():
    assert lint_paths([POSITIVE]).get("exit_code") == 1


class AnyFilter:
    def call(self, payload):
        return payload


def test_the_runtime_says_nothing_so_the_linter_must():
    step = AnyFilter()
    setattr(step, "require", (KeyPredicate("n"),))
    pipeline = Pipeline()
    pipeline.add_filter(step)
    assert pipeline.run(Payload({})).to_dict() == {}
