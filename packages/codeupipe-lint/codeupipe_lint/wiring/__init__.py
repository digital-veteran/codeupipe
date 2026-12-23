# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""The wiring linter: does each step get the keys that it requires?

It imports each pipeline and reads the step contracts of its steps, as the
compiler does. Rules and limits: packages/codeupipe-lint/README.md.
"""

from .lint_pipeline import lint_pipelines

__all__ = ["lint_pipelines"]
