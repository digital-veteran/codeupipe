# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Compiled Rust must give what the shared cases expect, for each case that it can express.

The test needs cargo and a built compiler (``cargo build --release`` in
packages/codeupipe-compile-rs). Without them it is skipped.
"""

import json
import pathlib
import sys

import pytest

CONFORMANCE = pathlib.Path(__file__).resolve().parents[2] / "conformance"
sys.path.insert(0, str(CONFORMANCE))

import run as conformance_run  # noqa: E402


@pytest.mark.skipif("rust:static" not in conformance_run.default_targets(),
                    reason="needs cargo and the built compiler")
def test_compiled_rust_fails_no_case():
    cases = [case for case in conformance_run.load_cases() if case.get("needs") in (None, "async_steps")]
    results, error = conformance_run.run_target("rust:static", conformance_run.TARGETS["rust:static"], cases)
    assert error is None, error
    verdicts = {case["id"]: conformance_run.judge(case, results.get(case["id"])) for case in cases}
    failed = {case_id: verdict for case_id, verdict in verdicts.items() if verdict[0] == "FAIL"}
    assert failed == {}, json.dumps(failed, indent=2)
    # The number that the compiler can express. It goes up as the compiler grows, and must not go down.
    expressed = [verdict for verdict in verdicts.values() if verdict[0] in ("pass", "partial")]
    assert len(expressed) >= 47, json.dumps(verdicts, indent=2)
