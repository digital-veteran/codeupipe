# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""
LowerContractsFilter — the conditions of step contracts -> plain Python.

Direction: export (CUP -> standard Python).

A ``KeyPredicate`` becomes an expression on the dict. A Predicate of your own
is compiled as a Valve's is, into a module of its own (``condition_01_...``),
so the names of one condition cannot meet those of another.
"""

from __future__ import annotations

import ast
import re
from dataclasses import replace
from types import SimpleNamespace

from codeupipe.core import KeyPredicate, Payload

from ..errors import UnsupportedFilterShape
from ..ir import ConditionIR
from .parse_filter_source_filter import ParseFilterSourceFilter
from .rewrite_payload_ops_filter import RewritePayloadOpsFilter, _PayloadToDictTransformer


__all__ = ["LowerContractsFilter"]

_SIDES = ("requires", "ensures")

# ``{key}`` is the literal of the key. As KeyPredicate.test: a key that is absent has no type.
_KEY_TESTS = {
    None: "{key} in data",
    "null": "{key} in data and data[{key}] is None",
    "bool": "isinstance(data.get({key}), bool)",
    "number": "isinstance(data.get({key}), (int, float)) and not isinstance(data.get({key}), bool)",
    "string": "isinstance(data.get({key}), str)",
    "list": "isinstance(data.get({key}), list)",
    "map": "isinstance(data.get({key}), dict)",
}


class LowerContractsFilter:
    """Filter (sync).

    Input keys: ``pipeline_ir``, ``step_contracts`` (from LoadPipelineFilter:
    for each step ``(label, StepContract)``, or None).
    Output keys: ``pipeline_ir``, with ``requires`` and ``ensures`` on each
    step that has them.
    """

    def call(self, payload: Payload) -> Payload:
        pipeline_ir = payload.get("pipeline_ir")
        contracts = payload.get("step_contracts") or [None] * len(pipeline_ir.steps)
        steps, count = [], 0
        for step, found in zip(pipeline_ir.steps, contracts):
            if found is not None:
                label, contract = found
                sides = {}
                for side in _SIDES:
                    lowered = []
                    for name, predicate in contract.named(side):
                        count += 1
                        lowered.append(self.lower(label, side, name, predicate, count))
                    sides[side] = tuple(lowered)
                step = replace(step, **sides)
            steps.append(step)
        return payload.insert("pipeline_ir", replace(pipeline_ir, steps=steps))

    def lower(self, label, side, name, predicate, number) -> ConditionIR:
        # A subclass can have a test of its own, so only the class itself has a known test.
        if type(predicate) is KeyPredicate:
            if not isinstance(predicate.key, str):
                raise UnsupportedFilterShape(filter_name=label, method_name=side, line=0, col=0, node_kind="KeyPredicate",
                                             suggestion="The key of a KeyPredicate is text.")
            return ConditionIR(label, side, name, _KEY_TESTS[predicate.type].format(key=repr(predicate.key)))

        place = SimpleNamespace(name=f"{label} {side} {name}")  # for the message of a refusal
        words = re.sub(r"(?<!^)(?=[A-Z])", "_", type(predicate).__name__).lower()
        ident = f"condition_{number:02d}_{words}"
        test, settings = ParseFilterSourceFilter._parse_predicate(place, predicate)
        if isinstance(test, ast.AsyncFunctionDef):
            raise UnsupportedFilterShape(filter_name=label, method_name=side, line=0, col=0,
                                         node_kind="AsyncFunctionDef",
                                         suggestion="A condition of a step contract is checked in sync code: "
                                                    "make its test sync to export it.")
        imports, definitions = ParseFilterSourceFilter._detect_dependencies(test, predicate.test, place.name)
        parameter = RewritePayloadOpsFilter.payload_parameter(test, after_self=False)
        test = _PayloadToDictTransformer(place.name, "test", ident, parameter).visit(test)
        imports = RewritePayloadOpsFilter._drop_unused_framework_imports(imports, test)
        source = "\n\n".join([*imports, *settings, *definitions, ast.unparse(ast.fix_missing_locations(test))]) + "\n"
        return ConditionIR(label, side, name, f"{ident}(data)", ident, source)
