# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CaseSource: the Kotlin source of one case, as a developer would write its steps."""

from .kotlin_literal import KotlinLiteral
from .unsupported import Unsupported

_HEAD = """package cases

import codeupipe.*
import sink.Sink

class CaseHook : %(async)sHook {
    override %(suspend)sfun before(step: String, payload: Payload) = Sink.event("before", step)
    override %(suspend)sfun after(step: String, payload: Payload) = Sink.event("after", step)
    override %(suspend)sfun onError(step: String, error: Exception, payload: Payload) = Sink.event("error", step)
}
"""

_TRUTHY = """return when (val value = payload.get(%(key)s)) {
            null -> false
            is Boolean -> value
            is Double -> value != 0.0
            is String -> value.isNotEmpty()
            is List<*> -> value.isNotEmpty()
            else -> (value as Map<*, *>).isNotEmpty()
        }"""

_KEY_TYPES = {"bool": "BOOLEAN"}


# cup: allow-plain a writer that keeps the names of one case; WriteSourcesFilter is the step that uses it
class CaseSource:
    """``write()`` gives the source. ``names`` is then, for each step class, the name that the case gives the step."""

    def __init__(self, case):
        self.case = case
        self.literal = KotlinLiteral()
        self.names = {}
        self.items = []

    def write(self) -> str:
        if self.case.get("needs") == "sync_refusal":
            raise Unsupported("compiled Kotlin has no run that could refuse an async step")
        if "pipeline_state" in self.case.get("expect", {}) and not self.case.get("given_state"):
            raise Unsupported("compiled code has no Pipeline object to ask for the State of its last run")
        self.pipeline("CasePipeline", self.case["steps"], self.case)
        waits = self.case.get("hooks") == "async"
        head = _HEAD % {"async": "Async" if waits else "", "suspend": "suspend " if waits else ""}
        return head + "\n" + "\n".join(self.items)

    def declare(self, prefix, name) -> str:
        made = f"{prefix}{len(self.names)}"
        self.names[made] = name
        return made

    def step(self, made, role, method, body, spec):
        waits = spec.get("async")
        if waits:
            body = f"Sink.pause()\n        {body}"
        self.items.append(f"class {made} : {'Async' if waits else ''}{role} {{\n"
                          f"    override {'suspend ' if waits else ''}fun {method} {{\n        {body}\n    }}\n}}\n")

    def filter(self, spec, name) -> str:
        made = self.declare("Step", name)
        self.step(made, "Filter", "call(payload: Payload)", self.body(spec), spec)
        return made + "()"

    def body(self, spec) -> str:
        op, of, text = spec["op"], self.literal.of, self.literal.text
        if op == "fail":
            return f"throw IllegalStateException({text(spec['message'])})"
        if op in ("set", "mutate"):
            return f"payload.insert({text(spec['key'])}, {of(spec['value'])})"
        if op == "add":
            return f"payload.insert({text(spec['key'])}, payload.get({text(spec['key'])}, 0.0) as Double + {of(spec['by'])})"
        if op == "append":
            return (f"val items = payload.get({text(spec['key'])}) as List<*>?\n"
                    f"        payload.insert({text(spec['key'])}, items.orEmpty() + listOf({of(spec['value'])}))")
        if op == "run_again":
            return "Sink.runAgain()"
        if op == "remove":
            return f"payload.remove({text(spec['key'])})"
        if op == "has":
            return f"payload.insert({text(spec['to'])}, payload.has({text(spec['key'])}))"
        if op == "copy":
            return f"payload.insert({text(spec['to'])}, payload.get({text(spec['from'])}))"
        if op == "merge":
            pairs = ", ".join(f"{text(key)} to {of(value)}" for key, value in spec["value"].items())
            return f"payload.merge(Payload({pairs}))"
        if op == "to_dict":
            return f"payload.insert({text(spec['to'])}, payload.toDict())"
        if op == "fork":
            return (f"val forked = payload.copy()\n"
                    f"        forked.insert({text(spec['key'])}, {of(spec['value'])})\n"
                    f"        payload.insert({text(spec['to'])}, forked.toDict())")
        raise Unsupported(f"the compiled form has no step for the filter op {op!r}")

    def predicate(self, when) -> str:
        key = self.literal.text(when["key"])
        if when["op"] == "key":
            kind = when.get("type")
            return f"KeyPredicate({key}{f', KeyType.{_KEY_TYPES.get(kind, kind.upper())}' if kind else ''})"
        made = f"When{len(self.items)}"
        if when["op"] == "truthy":
            body = _TRUTHY % {"key": key}
        elif when["op"] == "equals":
            value = when["value"]
            number = isinstance(value, (int, float)) and not isinstance(value, bool)
            body = f"return payload.get({key}) == {float(value) if number else self.literal.of(value)}"
        else:
            raise Unsupported(f"unknown valve op {when['op']!r}")
        self.step(made, "Predicate", "test(payload: Payload): Boolean", body, {})
        return made + "()"

    def tap(self, spec, name) -> str:
        made = self.declare("Step", name)
        if spec["op"] == "record":
            body = f"Sink.record(payload.get({self.literal.text(spec['key'])}))"
        elif spec["op"] == "fail":
            body = f"throw IllegalStateException({self.literal.text(spec['message'])})"
        elif spec["op"] == "noop":
            body = "// Nothing to see."
        else:
            raise Unsupported(f"unknown tap op {spec['op']!r}")
        self.step(made, "Tap", "observe(payload: Payload)", body, spec)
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
        body = "\n        ".join(calls)
        self.items.append(f"class {class_name} : Pipeline() {{\n    init {{\n        {body}\n    }}\n}}\n")
