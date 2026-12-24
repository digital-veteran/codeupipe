# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""BuildPipelineFilter: the pipeline of a case, made from its steps."""

import cup_ops as ops
from codeupipe import KeyPredicate, Payload, Pipeline

from .unsupported import Unsupported

# The reference vocabulary (conformance/README.md): for each op, how its step is made from the case.
_FILTERS = {
    "set": lambda spec: ops.SetFilter(spec["key"], spec["value"]),
    "copy": lambda spec: ops.CopyFilter(spec["from"], spec["to"]),
    "add": lambda spec: ops.AddFilter(spec["key"], spec["by"]),
    "append": lambda spec: ops.AppendFilter(spec["key"], spec["value"]),
    "remove": lambda spec: ops.RemoveFilter(spec["key"]),
    "merge": lambda spec: ops.MergeFilter(spec["value"]),
    "has": lambda spec: ops.HasFilter(spec["key"], spec["to"]),
    "mutate": lambda spec: ops.MutateFilter(spec["key"], spec["value"]),
    "fail": lambda spec: ops.FailFilter(spec["message"]),
    "run_again": lambda spec: ops.RunAgainFilter(spec["input"]),
    "to_dict": lambda spec: ops.ToDictFilter(spec["to"]),
    "fork": lambda spec: ops.ForkFilter(spec["key"], spec["value"], spec["to"]),
}
_ASYNC_FILTERS = {**_FILTERS, "run_again": lambda spec: ops.AsyncRunAgainFilter(spec["input"])}
# An "async": true step whose op has a native async form: a coroutine with literal settings, so that
# compiled code can await it. Any other op is wrapped (AwaitedFilter), as before.
_NATIVE_ASYNC_FILTERS = {
    "set": lambda spec: ops.AsyncSetFilter(spec["key"], spec["value"]),
    "add": lambda spec: ops.AsyncAddFilter(spec["key"], spec["by"]),
    "fail": lambda spec: ops.AsyncFailFilter(spec["message"]),
}
_NATIVE_ASYNC_TAPS = {
    "record": lambda spec: ops.AsyncRecordTap(spec["key"]),
    "fail": lambda spec: ops.AsyncFailTap(spec["message"]),
}
_TAPS = {
    "record": lambda spec: ops.RecordTap(spec["key"]),
    "fail": lambda spec: ops.FailTap(spec["message"]),
    "noop": lambda spec: ops.NoopTap(),
}

_CONDITIONS = {
    "key": lambda spec: KeyPredicate(spec["key"], spec.get("type")),
    "equals": lambda spec: ops.EqualsPredicate(spec["key"], spec["value"]),
    "fail": lambda spec: ops.FailPredicate(spec["message"]),
}


class BuildPipelineFilter:
    """Filter (sync).

    Input keys: ``case``, ``predicates`` (from WritePredicatesFilter),
    ``run_async``.
    Output keys: ``pipeline``, and ``label``: for each step label that the
    pipeline reports, the name that the case gives that step. Steps are
    reported by label (conformance/API.md) and the cases name them, and this
    Filter built each step, so it knows which is which. A label that is not
    in the map stays as it is, and fails the comparison.
    """

    def call(self, payload: Payload) -> Payload:
        names = {}
        pipeline = self.build(payload.get("case")["steps"], Pipeline, payload.get("predicates"),
                              names, payload.get("run_async"))
        self.contract(pipeline, payload.get("case"))
        label = {step_label: names[id(step)] for step_label, step, _type in pipeline._steps}
        return payload.insert("pipeline", pipeline).insert("label", label)

    def build(self, steps, cls, predicates, names, run_async=False):
        pipeline = cls()
        for step in steps:
            kind, name = step["kind"], step["name"]
            if kind == "filter":
                made = self.filter(step, run_async)
                pipeline.add_filter(made)
            elif kind == "tap":
                made = self.tap(step)
                pipeline.add_tap(made)
            elif kind == "valve":
                pipeline.add_valve(getattr(predicates, f"when_{name}"), self.filter(step["filter"]))
                made = pipeline._steps[-1][1]  # the Valve that the pipeline made: the step that the label names
            elif kind == "pipeline":
                made = self.build(step["steps"], ops.NestedPipeline, predicates, names)
                self.contract(made, step)
                pipeline.add_pipeline(made)
            else:
                raise Unsupported(f"unknown step kind {kind!r}")
            names[id(made)] = name
        return pipeline

    def filter(self, spec, run_async=False):
        if spec.get("async") and spec["op"] in _NATIVE_ASYNC_FILTERS:
            return self.contract(_NATIVE_ASYNC_FILTERS[spec["op"]](spec), spec)
        make = (_ASYNC_FILTERS if run_async else _FILTERS).get(spec["op"])
        if make is None:
            raise Unsupported(f"unknown filter op {spec['op']!r}")
        made = make(spec)
        return self.contract(ops.AwaitedFilter(made) if spec.get("async") else made, spec)

    def tap(self, spec):
        if spec.get("async") and spec["op"] in _NATIVE_ASYNC_TAPS:
            return self.contract(_NATIVE_ASYNC_TAPS[spec["op"]](spec), spec)
        make = _TAPS.get(spec["op"])
        if make is None:
            raise Unsupported(f"unknown tap op {spec['op']!r}")
        return self.contract(make(spec), spec)

    def contract(self, made, spec):
        """The step, with the conditions that the case gives it (a step reads its contract from itself)."""
        for side in ("requires", "ensures"):
            if side in spec:
                setattr(made, side, tuple(_CONDITIONS[one["op"]](one) for one in spec[side]))
        return made
