"""A language of conformance/languages/ brings its own targets."""

import pathlib
import sys

CONFORMANCE = pathlib.Path(__file__).resolve().parents[2] / "conformance"
sys.path.insert(0, str(CONFORMANCE))

import run as conformance_run  # noqa: E402
from judging.default_targets_filter import DefaultTargetsFilter  # noqa: E402


def test_a_target_with_tools_needs_each_tool():
    targets = {"new:run": {"tools": ["a", "b"]}, "new:static": {"tools": ["a"]}}

    def chosen(*there):
        return DefaultTargetsFilter(lambda: False, has_tool=lambda name: name in there).choose(targets, {})

    assert chosen("a", "b") == ["new:run", "new:static"]
    assert chosen("a") == ["new:static"]
    assert chosen() == []


def test_each_file_gives_its_targets_ready_to_start():
    spec = conformance_run.TARGETS["cpp:run"]
    assert spec["cmd"] == [sys.executable, f"{CONFORMANCE.parent}/conformance/runners/cpp/runner.py", "run"]
    assert spec["cwd"] == CONFORMANCE.parent
