# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""
EmitContractsFilter — the files that the checks of a step contract need.

Direction: export (CUP -> standard Python). Nothing is written for a pipeline
with no step contract.
"""

from __future__ import annotations

import inspect
import os
from typing import List

from codeupipe.core import Payload, StepContractError


__all__ = ["EmitContractsFilter", "contract_imports", "contract_lines", "package_init"]

ERROR = "_StepContractError"  # an alias, so that no name of a step can take its place


def _conditions(steps) -> list:
    return [condition for step in steps for condition in (*step.requires, *step.ensures)]


# cup: allow-plain shared by the emitters: the imports that the checks need in the module of run()
def contract_imports(steps) -> List[str]:
    found = _conditions(steps)
    if not found:
        return []
    return [f"from .contract_error import StepContractError as {ERROR}",
            *(f"from .{one.ident} import {one.ident}" for one in found if one.ident)]


# cup: allow-plain shared by the emitters: what the package exports
def package_init(steps) -> str:
    if not _conditions(steps):
        return "from .pipeline import run\n\n__all__ = [\"run\"]\n"
    return ("from .contract_error import StepContractError\nfrom .pipeline import run\n\n"
            "__all__ = [\"StepContractError\", \"run\"]\n")


# cup: allow-plain shared by the emitters: one side of a contract, as statements
def contract_lines(conditions, pad: str = "", var: str = "data") -> List[str]:
    lines = []
    for one in conditions:
        lines.append(f"{pad}if not ({one.on(var)}):")
        lines.append(f"{pad}    raise {ERROR}({one.label!r}, {one.side!r}, {one.name!r})")
    return lines


class EmitContractsFilter:
    """Filter (sync).

    Input keys: ``pipeline_ir``, optional ``config`` and ``files``.
    Output keys: ``files``, with ``contract_error.py`` and one module for each
    condition that is a Predicate of your own.
    """

    def call(self, payload: Payload) -> Payload:
        found = _conditions(payload.get("pipeline_ir").steps)
        files = list(payload.get("files") or [])
        if found:
            output = (payload.get("config") or {}).get("output", {})
            package = os.path.join(output.get("base", "src/"), output.get("step", "steps/"))
            # The source of the error itself, so that it cannot differ from the one of the live run.
            files.append({"path": os.path.join(package, "contract_error.py"),
                          "content": inspect.getsource(StepContractError)})
            files.extend({"path": os.path.join(package, f"{one.ident}.py"), "content": one.source}
                         for one in found if one.ident)
        return payload.insert("files", files)
