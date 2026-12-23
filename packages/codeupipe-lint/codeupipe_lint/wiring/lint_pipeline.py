# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""The wiring linter, built as a CUP pipeline. Python only.

Steps:
    1. LoadPipelinesFilter      module:name -> live pipelines
    2. CheckWiringFilter        CUP-W001, CUP-W002, CUP-W003
    3. ApplySuppressionsFilter  ``cup: allow-wiring``
    4. DropDisabledFilter       rules switched off for the project
    5. FormatReportFilter       report lines + exit code
"""

import re
from typing import Iterable, Optional

from codeupipe import Payload, Pipeline
from codeupipe_lint.anonymous_steps.apply_suppressions_filter import ApplySuppressionsFilter
from codeupipe_lint.anonymous_steps.drop_disabled_filter import DropDisabledFilter
from codeupipe_lint.anonymous_steps.format_report_filter import FormatReportFilter

from .check_wiring_filter import CheckWiringFilter
from .load_pipelines_filter import LoadPipelinesFilter

MARKER = re.compile(r"cup:\s*allow-wiring\b")


def build_lint_pipeline() -> Pipeline:
    pipeline = Pipeline()
    pipeline.add_filter(LoadPipelinesFilter())
    pipeline.add_filter(CheckWiringFilter())
    pipeline.add_filter(ApplySuppressionsFilter(MARKER))
    pipeline.add_filter(DropDisabledFilter())
    pipeline.add_filter(FormatReportFilter("wiring error", "wiring errors"))
    return pipeline


def lint_pipelines(targets: Iterable[str], disable: Optional[Iterable[str]] = None, strict: bool = False) -> Payload:
    """Check each ``module:name``; the result Payload holds ``findings``, ``suppressed``, ``errors``,
    ``unread``, ``report``, ``error_report`` and ``exit_code``."""
    return build_lint_pipeline().run(Payload({"targets": list(targets), "findings": [], "errors": [],
                                              "disable": list(disable or ()), "strict": bool(strict)}))
