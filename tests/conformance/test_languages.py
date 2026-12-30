# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""A language of conformance/languages/ brings its own targets, and the files that its `add` makes."""

import json
import pathlib
import sys

import pytest

CONFORMANCE = pathlib.Path(__file__).resolve().parents[2] / "conformance"
sys.path.insert(0, str(CONFORMANCE))

import run as conformance_run  # noqa: E402
from judging.default_targets_filter import DefaultTargetsFilter  # noqa: E402
from judging.load_cases_filter import LoadCasesFilter  # noqa: E402
from judging.run_targets_filter import RunTargetsFilter  # noqa: E402


def test_a_target_with_tools_needs_each_tool():
    targets = {"new:run": {"tools": ["a", "b"]}, "new:static": {"tools": ["a"]}}

    def chosen(*there):
        return DefaultTargetsFilter(lambda: False, has_tool=lambda name: name in there).choose(targets, {})

    assert chosen("a", "b") == ["new:run", "new:static"]
    assert chosen("a") == ["new:static"]
    assert chosen() == []


def test_a_target_says_which_cases_it_plays():
    can_play = RunTargetsFilter(None).can_play
    targets = {"new:run": {"plays": ["sync_refusal"]}, "rust:run": {}}
    assert can_play("new:run", {"needs": "sync_refusal"}, targets)
    assert not can_play("new:run", {"needs": "async_steps"}, targets)
    assert can_play("rust:run", {"needs": "sync_refusal"}, targets)
    assert can_play("new:run", {}, targets)


def test_each_file_gives_its_targets_ready_to_start():
    spec = conformance_run.TARGETS["cpp:run"]
    assert spec["cmd"] == [sys.executable, f"{CONFORMANCE.parent}/conformance/runners/cpp/runner.py", "run"]
    assert spec["cwd"] == CONFORMANCE.parent


def write(folder, made, table):
    case = {"id": "a", "expect": {"files": {"go": made}}}
    (folder / "languages").mkdir()
    (folder / "cases.json").write_text(json.dumps([case]))
    (folder / "languages/new.json").write_text(json.dumps(table))


def test_a_language_gives_its_files_and_what_is_there_before(tmp_path):
    write(tmp_path, ["a.go"], {"files": {"a": ["a.new"]}, "given": {"a": {"b.new": "text"}}})
    [case] = LoadCasesFilter().load(tmp_path)
    assert case["expect"]["files"] == {"go": ["a.go"], "new": ["a.new"]}
    assert case["given"] == {"new": {"b.new": "text"}}


def test_a_language_that_lacks_a_case_that_makes_files_stops_the_run(tmp_path):
    write(tmp_path, ["a.go"], {"files": {}})
    with pytest.raises(SystemExit, match="new has no files"):
        LoadCasesFilter().load(tmp_path)


def test_a_case_that_makes_no_file_needs_no_entry(tmp_path):
    write(tmp_path, [], {"files": {}})
    assert LoadCasesFilter().load(tmp_path)[0]["expect"]["files"]["new"] == []
