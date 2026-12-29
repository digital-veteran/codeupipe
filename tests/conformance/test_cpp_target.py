# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""C++ must pass the same conformance cases as Python, without those that need async steps.

The test needs cmake and a C++20 compiler. On a machine with no cmake it is skipped.
"""

import json
import pathlib
import shutil
import sys

import pytest

CONFORMANCE = pathlib.Path(__file__).resolve().parents[2] / "conformance"
sys.path.insert(0, str(CONFORMANCE))

import run as conformance_run  # noqa: E402


@pytest.mark.skipif(shutil.which("cmake") is None, reason="needs cmake")
def test_cpp_passes_every_case():
    cases = [case for case in conformance_run.load_cases() if "needs" not in case]
    results, error = conformance_run.run_target("cpp:run", conformance_run.TARGETS["cpp:run"], cases)
    assert error is None, error
    verdicts = {case["id"]: conformance_run.judge(case, results.get(case["id"])) for case in cases}
    not_passed = {case_id: verdict for case_id, verdict in verdicts.items() if verdict[0] != "pass"}
    assert not_passed == {}, json.dumps(not_passed, indent=2)
