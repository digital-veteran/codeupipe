# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Swift must pass the same conformance cases as Python, with run and with runAsync.

The test needs Swift. On a machine without it, it is skipped.
"""

import json
import pathlib
import sys

import pytest

CONFORMANCE = pathlib.Path(__file__).resolve().parents[2] / "conformance"
sys.path.insert(0, str(CONFORMANCE))

import run as conformance_run  # noqa: E402


@pytest.mark.skipif("swift:run" not in conformance_run.default_targets(), reason="needs swift")
@pytest.mark.parametrize("target", ["swift:run", "swift:run_async"])
def test_swift_passes_every_case(target):
    spec = conformance_run.TARGETS[target]
    cases = [case for case in conformance_run.load_cases() if case.get("needs") in (None, *spec["plays"])]
    results, error = conformance_run.run_target(target, spec, cases)
    assert error is None, error
    verdicts = {case["id"]: conformance_run.judge(case, results.get(case["id"])) for case in cases}
    not_passed = {case_id: verdict for case_id, verdict in verdicts.items() if verdict[0] != "pass"}
    assert not_passed == {}, json.dumps(not_passed, indent=2)
