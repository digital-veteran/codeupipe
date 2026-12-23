# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""python -m codeupipe_lint.wiring: arguments, report, exit code, config."""

import json
import os
import re

import pytest

from codeupipe_lint.wiring import lint_pipelines
from codeupipe_lint.wiring.__main__ import main

SHOP = "tests.lint.wiring.shop"


def line_of(text):
    with open(os.path.join(os.path.dirname(__file__), "shop.py"), encoding="utf-8") as handle:
        return next(number for number, line in enumerate(handle, 1) if line.startswith(text))


def test_a_good_pipeline_is_clean(capsys):
    assert main([SHOP + ":GoodPipeline", "--strict"]) == 0
    assert capsys.readouterr().out == "No wiring errors.\n"


def test_a_warning_has_the_place_of_the_step_and_fails_only_with_strict(capsys):
    assert main([SHOP + ":broken"]) == 0
    out = capsys.readouterr().out
    path, line = re.match(r"(.*shop\.py):(\d+):1  CUP-W001 key-not-given  warning: ", out).groups()
    assert os.path.samefile(path, os.path.join(os.path.dirname(__file__), "shop.py"))
    assert int(line) == line_of("class StepFilter")
    assert SHOP + ":broken" in out and "No wiring errors. 1 warning." in out
    assert "Not read: 1 condition that is not a KeyPredicate." in out
    assert main([SHOP + ":broken", "--strict"]) == 1


def test_a_comment_on_the_class_of_the_step_allows_it():
    out = lint_pipelines([SHOP + ":allowed"], strict=True)
    assert (out.get("exit_code"), len(out.get("suppressed"))) == (0, 1)


def test_a_pipeline_with_no_requires_has_the_place_of_what_the_target_names():
    [one] = lint_pipelines([SHOP + ":plain"]).get("findings")
    assert (one.rule, one.line) == ("CUP-W003", line_of("def plain"))


def test_a_pipeline_that_is_an_object_can_be_named():
    assert [one.rule for one in lint_pipelines([SHOP + ":made"]).get("findings")] == ["CUP-W001"]


def test_a_rule_can_be_switched_off(capsys):
    assert main([SHOP + ":plain", "--strict", "--disable", "CUP-W003"]) == 0
    assert main([SHOP + ":plain", "--disable", "CUP-I005"]) == 0  # a rule of another linter
    assert main([SHOP + ":plain", "--disable", "CUP-W999"]) == 2
    assert "no such rule: CUP-W999" in capsys.readouterr().err


@pytest.mark.parametrize("target, text", [
    ("no.such.module:x", "cannot import"), (SHOP + ":nothing", "no attribute"), (SHOP + ":QTY", "not a Pipeline"),
    (SHOP + ":fails", "RuntimeError: no database"),
    (SHOP + ":bad_own", "Pipeline.requires takes Predicates"),
    (SHOP + ":bad_nested", "InnerPipeline.ensures is a tuple of Predicates"), ("shop", "module:name")])
def test_a_pipeline_that_cannot_be_loaded_is_exit_2_and_the_others_are_still_checked(target, text, capsys):
    assert main([target, SHOP + ":broken"]) == 2
    printed = capsys.readouterr()
    assert text in printed.err and "CUP-W001" in printed.out


def test_the_pipelines_come_from_the_config(tmp_path, capsys):
    config = tmp_path / "cup.config.json"
    config.write_text(json.dumps({"lint": {"pipelines": [SHOP + ":broken"], "disable": ["CUP-W001"]}}))
    assert main(["--strict", "--config", str(config)]) == 0
    config.write_text(json.dumps({"lint": {"pipelines": [SHOP + ":broken"]}}))
    assert main(["--strict", "--config", str(config)]) == 1
    config.write_text(json.dumps({"lint": {"pipelines": "shop"}}))
    assert main(["--config", str(config)]) == 2
    assert "lint.pipelines must be a list of strings" in capsys.readouterr().err


def test_no_pipelines_is_a_usage_error(tmp_path, monkeypatch):
    monkeypatch.chdir(tmp_path)
    with pytest.raises(SystemExit) as caught:
        main([])
    assert caught.value.code == 2


def test_rules_are_listed(capsys):
    assert main(["--rules"]) == 0
    assert "CUP-W001  key-not-given" in capsys.readouterr().out
