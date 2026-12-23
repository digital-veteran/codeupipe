# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""StaticRunnerPipeline: compile the cases, run the compiled code, and report."""

from codeupipe import Pipeline

from .build_and_run_filter import BuildAndRunFilter
from .compile_cases_filter import CompileCasesFilter
from .report_results_filter import ReportResultsFilter
from .write_sources_filter import WriteSourcesFilter


class StaticRunnerPipeline(Pipeline):
    """Input keys: ``cases``, ``workdir``. Output keys: ``results``."""

    def __init__(self):
        super().__init__()
        self.add_filter(WriteSourcesFilter())
        self.add_filter(CompileCasesFilter())
        self.add_filter(BuildAndRunFilter())
        self.add_filter(ReportResultsFilter())
