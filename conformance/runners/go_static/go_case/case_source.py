# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CaseSource: the Go source of one case, as a developer would write its steps."""

from .go_literal import GoLiteral
from .unsupported import Unsupported

_HEAD = """package {package}

import (
    "context"
    "errors"
    "fmt"
    "reflect"

    "cupstatic/sink"
    "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

type CaseHook struct{{ codeupipe.HookBase }}
"""

_TRUTHY = """switch value := payload.Get({key}).(type) {{
    case nil:
        return false
    case bool:
        return value
    case float64:
        return value != 0
    case string:
        return value != ""
    case []any:
        return len(value) > 0
    case map[string]any:
        return len(value) > 0
    }}
    return true"""

_ADD = """sum := {by}
    if payload.Has({key}) {{
        value, ok := payload.Get({key}).(float64)
        if !ok {{
            return fmt.Errorf("'%s' is not a number", {key})
        }}
        sum += value
    }}
    payload.Insert({key}, sum)"""

_APPEND = """var list []any
    switch items := payload.Get({key}).(type) {{
    case nil:
    case []any:
        list = append(list, items...)
    default:
        return fmt.Errorf("'%s' is not a list: %v", {key}, items)
    }}
    payload.Insert({key}, append(list, {value}))"""

_EQUALS = """type EqualsPredicate struct {
    Key   string
    Value any
}

func (q EqualsPredicate) Test(ctx context.Context, payload *codeupipe.Payload) bool {
    return reflect.DeepEqual(payload.Get(q.Key), q.Value)
}
"""


# cup: allow-plain a writer that keeps the names of one case; WriteSourcesFilter is the step that uses it
class CaseSource:
    """``write()`` gives the source. ``names`` is then, for each step type, the name that the case gives the step."""

    def __init__(self, case):
        self.case = case
        self.literal = GoLiteral()
        self.names = {}
        self.items = []

    def write(self, package) -> str:
        if self.case.get("needs") == "sync_refusal":
            raise Unsupported("compiled Go has no run that could refuse an async step")
        if "pipeline_state" in self.case.get("expect", {}) and not self.case.get("given_state"):
            raise Unsupported("compiled code has no Pipeline object to ask for the State of its last run")
        self.pipeline("CasePipeline", self.case["steps"], self.case)
        return _HEAD.format(package=package) + "\n".join(self.items)

    def declare(self, prefix, name) -> str:
        made = f"{prefix}{len(self.names)}"
        self.names[made] = name
        return made

    def method(self, made, signature, body):
        self.items.append(f"type {made} struct{{}}\n\nfunc ({made}) {signature} {{\n    {body}\n}}\n")

    def contract(self, made, spec):
        """The methods ``Requires`` and ``Ensures`` of a step or a pipeline, when the case gives it conditions."""
        for side in ("requires", "ensures"):
            if side in spec:
                conditions = ", ".join(self.condition(one) for one in spec[side])
                self.items.append(f"func ({made}) {side.capitalize()}() []codeupipe.Predicate {{\n"
                                  f"    return []codeupipe.Predicate{{{conditions}}}\n}}\n")

    def condition(self, spec) -> str:
        key = self.literal.text(spec.get("key", ""))
        if spec["op"] == "key":
            kind = f", Type: codeupipe.Key{spec['type'].capitalize()}" if "type" in spec else ""
            return f"codeupipe.KeyPredicate{{Key: {key}{kind}}}"
        if spec["op"] == "fail":
            raise Unsupported("a Predicate in Go gives a bool, and cannot fail")
        if spec["op"] != "equals":
            raise Unsupported("a condition is a key, or equals a value, here")
        if _EQUALS not in self.items:
            self.items.append(_EQUALS)
        return f"EqualsPredicate{{Key: {key}, Value: {self.literal.of(spec['value'])}}}"

    def filter(self, spec, name) -> str:
        made = self.declare("Step", name)
        self.contract(made, spec)
        self.method(made, "Call(ctx context.Context, payload *codeupipe.Payload) error", self.body(spec))
        return made

    def body(self, spec) -> str:
        op, of, text = spec["op"], self.literal.of, self.literal.text
        if op == "fail":
            return f"return errors.New({text(spec['message'])})"
        if op in ("set", "mutate"):
            body = f"payload.Insert({text(spec['key'])}, {of(spec['value'])})"
        elif op == "add":
            body = _ADD.format(key=text(spec["key"]), by=of(spec["by"]))
        elif op == "append":
            body = _APPEND.format(key=text(spec["key"]), value=of(spec["value"]))
        elif op == "run_again":
            body = "sink.RunAgain()"
        elif op == "remove":
            body = f"payload.Remove({text(spec['key'])})"
        elif op == "has":
            body = f"payload.Insert({text(spec['to'])}, payload.Has({text(spec['key'])}))"
        elif op == "copy":
            body = f"payload.Insert({text(spec['to'])}, payload.Get({text(spec['from'])}))"
        elif op == "merge":
            pairs = ", ".join(f"{text(key)}: {of(value)}" for key, value in spec["value"].items())
            body = f"payload.Merge(codeupipe.NewPayload(map[string]any{{{pairs}}}))"
        elif op == "to_dict":
            body = f"payload.Insert({text(spec['to'])}, payload.ToDict())"
        elif op == "fork":
            body = (f"forked := payload.Copy()\n    forked.Insert({text(spec['key'])}, {of(spec['value'])})\n"
                    f"    payload.Insert({text(spec['to'])}, forked.ToDict())")
        else:
            raise Unsupported(f"the compiled form has no step for the filter op {op!r}")
        return body + "\n    return nil"

    def predicate(self, when) -> str:
        made = f"When{len(self.items)}"
        key = self.literal.text(when["key"])
        if when["op"] == "truthy":
            body = _TRUTHY.format(key=key)
        elif when["op"] == "equals":
            body = f"return reflect.DeepEqual(payload.Get({key}), any({self.literal.of(when['value'])}))"
        else:
            raise Unsupported(f"unknown valve op {when['op']!r}")
        self.method(made, "Test(ctx context.Context, payload *codeupipe.Payload) bool", body)
        return made

    def tap(self, spec, name) -> str:
        made = self.declare("Step", name)
        if spec["op"] == "record":
            body = f"sink.Record(payload.Get({self.literal.text(spec['key'])}))\n    return nil"
        elif spec["op"] == "fail":
            body = f"return errors.New({self.literal.text(spec['message'])})"
        elif spec["op"] == "noop":
            body = "return nil"
        else:
            raise Unsupported(f"unknown tap op {spec['op']!r}")
        self.contract(made, spec)
        self.method(made, "Observe(ctx context.Context, payload *codeupipe.Payload) error", body)
        return made

    def pipeline(self, type_name, steps, spec):
        calls = []
        for step in steps:
            kind, name = step["kind"], step["name"]
            if kind == "filter":
                calls.append(f"pipeline.AddFilter({self.filter(step, name)}{{}})")
            elif kind == "tap":
                calls.append(f"pipeline.AddTap({self.tap(step, name)}{{}})")
            elif kind == "valve":
                predicate = self.predicate(step["when"])
                calls.append(f"pipeline.AddValve({predicate}{{}}, {self.filter(step['filter'], name)}{{}})")
            elif kind == "pipeline":
                inner = self.declare("Nested", name)
                self.pipeline(inner, step["steps"], step)
                calls.append(f"pipeline.AddPipeline(codeupipe.NewNamedPipeline({inner}{{}}))")
            else:
                raise Unsupported(f"unknown step kind {kind!r}")
        if type_name == "CasePipeline" and self.case.get("hooks"):
            # The compiler reads the name only; the harness gives the Observer.
            calls.insert(0, "pipeline.UseHook(CaseHook{})")
        body = "\n    ".join(calls)
        self.contract(type_name, spec)
        self.method(type_name, "AddSteps(pipeline *codeupipe.Pipeline)", body)
