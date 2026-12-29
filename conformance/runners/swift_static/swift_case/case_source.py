# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CaseSource: the Swift source of one case, as a developer would write its steps."""

from .swift_literal import SwiftLiteral
from .unsupported import Unsupported

_HEAD = """import Codeupipe

struct CaseHook: %sHook {
    func before(_ step: String, _ payload: Payload) { Sink.event("before", step) }
    func after(_ step: String, _ payload: Payload) { Sink.event("after", step) }
    func onError(_ step: String, _ error: any Error, _ payload: Payload) { Sink.event("error", step) }
}
"""

_TRUTHY = """switch payload.get(%s) {
        case .none, .some(.null): return false
        case .some(.bool(let value)): return value
        case .some(.number(let value)): return value != 0
        case .some(.string(let value)): return !value.isEmpty
        case .some(.list(let value)): return !value.isEmpty
        case .some(.map(let value)): return !value.isEmpty
        }"""


# cup: allow-plain a writer that keeps the names of one case; WriteSourcesFilter is the step that uses it
class CaseSource:
    """``write()`` gives the source. ``names`` is then, for each step type, the name that the case gives the step."""

    def __init__(self, case):
        self.case = case
        self.literal = SwiftLiteral()
        self.names = {}
        self.items = []
        self.waits = case.get("hooks") == "async" or self.any_async(case["steps"])

    def any_async(self, steps) -> bool:
        return any(step.get("async") or step.get("filter", {}).get("async") or self.any_async(step.get("steps", []))
                   for step in steps)

    def write(self) -> str:
        if self.case.get("needs") == "sync_refusal":
            raise Unsupported("compiled Swift has no run that could refuse an async step")
        if "pipeline_state" in self.case.get("expect", {}) and not self.case.get("given_state"):
            raise Unsupported("compiled code has no Pipeline object to ask for the State of its last run")
        self.pipeline("CasePipeline", self.case["steps"], self.case)
        head = _HEAD % ("Async" if self.case.get("hooks") == "async" else "")
        return head + "\n" + "\n".join(self.items)

    def declare(self, prefix, name) -> str:
        made = f"{prefix}{len(self.names)}"
        self.names[made] = name
        return made

    def step(self, made, role, method, body, waits):
        if waits:
            body = f"await Task.yield()\n        {body}"
        effects = "async throws" if waits else "throws"
        result = " -> Bool" if role == "Predicate" else ""
        self.items.append(f"struct {made}: {'Async' if waits else ''}{role} {{\n"
                          f"    func {method} {effects}{result} {{\n        {body}\n    }}\n}}\n")

    def filter(self, spec, name) -> str:
        made = self.declare("Step", name)
        # A pipeline that waits is run again by a step that waits.
        waits = spec.get("async") or (spec["op"] == "run_again" and self.waits)
        self.step(made, "Filter", "call(_ payload: inout Payload)", self.body(spec), waits)
        return made + "()"

    def body(self, spec) -> str:
        op, of, text = spec["op"], self.literal.of, self.literal.text
        if op == "fail":
            return f"throw CaseError(description: {text(spec['message'])})"
        if op in ("set", "mutate"):
            return f"payload.insert({text(spec['key'])}, {of(spec['value'])})"
        if op == "add":
            return f"payload.insert({text(spec['key'])}, payload.get({text(spec['key'])}, 0).number! + {of(spec['by'])})"
        if op == "append":
            return f"payload.insert({text(spec['key'])}, (payload.get({text(spec['key'])})?.list ?? []) + [{of(spec['value'])}])"
        if op == "run_again":
            return "try await Sink.runAgainAsync()" if self.waits else "try Sink.runAgain()"
        if op == "remove":
            return f"payload.remove({text(spec['key'])})"
        if op == "has":
            return f"payload.insert({text(spec['to'])}, payload.has({text(spec['key'])}))"
        if op == "copy":
            return f"payload.insert({text(spec['to'])}, payload.get({text(spec['from'])}, nil))"
        if op == "merge":
            return f"payload.merge({of(spec['value'])})"
        if op == "to_dict":
            return f"payload.insert({text(spec['to'])}, payload.toDict())"
        if op == "fork":
            return (f"var forked = payload.copy()\n"
                    f"        forked.insert({text(spec['key'])}, {of(spec['value'])})\n"
                    f"        payload.insert({text(spec['to'])}, forked.toDict())")
        raise Unsupported(f"the compiled form has no step for the filter op {op!r}")

    def predicate(self, when) -> str:
        key = self.literal.text(when["key"])
        if when["op"] == "key":
            kind = when.get("type")
            return f"KeyPredicate({key}{f', .{kind}' if kind else ''})"
        made = f"When{len(self.items)}"
        if when["op"] == "truthy":
            body = _TRUTHY % key
        elif when["op"] == "equals":
            body = f"return payload.get({key}, nil) == {self.literal.of(when['value'])}"
        else:
            raise Unsupported(f"unknown valve op {when['op']!r}")
        self.step(made, "Predicate", "test(_ payload: Payload)", body, False)
        return made + "()"

    def tap(self, spec, name) -> str:
        made = self.declare("Step", name)
        if spec["op"] == "record":
            body = f"Sink.record(payload.get({self.literal.text(spec['key'])}))"
        elif spec["op"] == "fail":
            body = f"throw CaseError(description: {self.literal.text(spec['message'])})"
        elif spec["op"] == "noop":
            body = "// Nothing to see."
        else:
            raise Unsupported(f"unknown tap op {spec['op']!r}")
        self.step(made, "Tap", "observe(_ payload: Payload)", body, spec.get("async"))
        return made + "()"

    def pipeline(self, class_name, steps, spec):
        calls = ["useHook(CaseHook())"] if class_name == "CasePipeline" and self.case.get("hooks") else []
        for step in steps:
            kind, name = step["kind"], step["name"]
            if kind in ("filter", "tap"):
                calls.append(f"add{kind.capitalize()}({getattr(self, kind)(step, name)})")
            elif kind == "valve":
                calls.append(f"addValve({self.predicate(step['when'])}, {self.filter(step['filter'], name)})")
            elif kind == "pipeline":
                inner = self.declare("Nested", name)
                self.pipeline(inner, step["steps"], step)
                calls.append(f"addPipeline({inner}())")
            else:
                raise Unsupported(f"unknown step kind {kind!r}")
        body = "\n        ".join(["super.init()", *calls])
        self.items.append(f"final class {class_name}: Pipeline, @unchecked Sendable {{\n"
                          f"    override init() {{\n        {body}\n    }}\n}}\n")
