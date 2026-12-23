# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CaseSource: the Rust source of one case, as a developer who knows the type of each key would write it."""

from .rust_literal import RustLiteral
from .unsupported import Unsupported

_AS = {"bool": "as_bool", "number": "as_f64", "text": "as_str"}
_TRUTHY = {"bool": "{read}.unwrap_or(false)", "number": "{read}.unwrap_or(0.0) != 0.0",
           "text": '!{read}.unwrap_or("").is_empty()'}


# cup: allow-plain a writer that keeps the types and names of one case; WriteSourcesFilter is the step that uses it
class CaseSource:
    """``write()`` gives the source. ``names`` is then, for each step type, the name that the case gives the step."""

    def __init__(self, case):
        self.case = case
        self.literal = RustLiteral()
        self.types = {}  # key -> kind, where the case shows one
        self.names = {}
        self.items = []

    def write(self) -> str:
        self.learn_types(self.case["steps"])
        for key, value in self.case["input"].items():
            if key in self.types and self.literal.kind(value) != self.types[key]:
                raise Unsupported(f"the key {key!r} has two types")
            self.types.setdefault(key, self.kind_or_none(value))
        self.pipeline("CasePipeline", self.case["steps"])
        return "use codeupipe::*;\n\n" + "\n".join(self.items)

    def kind_or_none(self, value):
        return None if value is None or isinstance(value, (list, dict)) else self.literal.kind(value)

    def learn_types(self, steps):
        for step in steps:
            if step["kind"] == "pipeline":
                self.learn_types(step["steps"])
                continue
            if step["kind"] == "valve":
                when = step["when"]
                if when["op"] == "equals":
                    self.types[when["key"]] = self.literal.kind(when["value"])
                step = {**step["filter"], "kind": "filter"}
            op = step["op"]
            if op in ("set", "mutate"):
                self.types[step["key"]] = self.literal.kind(step["value"])
            elif op == "add":
                self.types[step["key"]] = "number"
            elif op == "has":
                self.types[step["to"]] = "bool"
            elif op == "merge":
                for key, value in step["value"].items():
                    self.types[key] = self.literal.kind(value)

    def read(self, key) -> str:
        """The typed read of a key; a key that the case never gives a value is only tested."""
        kind = self.types.get(key) or self.kind_or_none(self.case["input"].get(key))
        if kind is None:
            if key in self.case["input"]:
                raise Unsupported("the compiled struct has number, bool and text keys only")
            return None
        return f"payload.get({self.literal.text(key)}).and_then(Value::{_AS[kind]})"

    def declare(self, name) -> str:
        made = f"Step{len(self.names)}"
        self.names[made] = name
        self.items.append(f"pub struct {made};")
        return made

    def filter(self, spec, name) -> str:
        made, op, text = self.declare(name), spec["op"], self.literal.text
        result = "Ok(())"
        if op in ("set", "mutate"):
            body = f"payload.insert({text(spec['key'])}, {self.literal.of(spec['value'])});"
        elif op == "add":
            read = self.read(spec["key"])
            body = (f"let sum = {read}.unwrap_or(0.0) + {self.literal.of(spec['by'])};\n"
                    f"        payload.insert({text(spec['key'])}, sum);")
        elif op == "fail":
            body, result = "", f"Err({text(spec['message'])}.into())"
        elif op == "remove":
            body = f"payload.remove({text(spec['key'])});"
        elif op == "has":
            body = f"payload.insert({text(spec['to'])}, payload.has({text(spec['key'])}));"
        elif op == "merge":
            body = "\n        ".join(f"payload.insert({text(key)}, {self.literal.of(value)});"
                                     for key, value in spec["value"].items())
        elif op == "copy":
            body = self.copy(spec["from"], spec["to"])
        else:
            raise Unsupported(f"the compiled form has no step for the filter op {op!r}")
        self.items.append(f"impl Filter for {made} {{\n    fn call(&self, payload: &mut Payload) -> "
                          f"Result<(), StepError> {{\n        {body}\n        {result}\n    }}\n}}\n")
        return made

    def copy(self, source, target) -> str:
        read = self.read(source)
        if read is None:
            raise Unsupported("a copy of a missing key writes null, and the compiled struct has no null")
        default = {"as_bool": "false", "as_f64": "0.0", "as_str": '""'}[read.rsplit("::", 1)[1].rstrip(")")]
        owned = ".to_string()" if "as_str" in read else ""
        return (f"let copied = {read}.unwrap_or({default}){owned};\n"
                f"        payload.insert({self.literal.text(target)}, copied);")

    def predicate(self, when, name) -> str:
        made = f"When{len(self.names)}"
        read = self.read(when["key"])
        if read is None:
            test = f"payload.has({self.literal.text(when['key'])})"
        elif when["op"] == "truthy":
            test = _TRUTHY[self.types.get(when["key"]) or self.literal.kind(self.case["input"][when["key"]])]
            test = test.format(read=read)
        elif when["op"] == "equals":
            value = self.literal.of(when["value"])
            test = f"{read} == Some({value})"
        else:
            raise Unsupported(f"unknown valve op {when['op']!r}")
        self.items.append(f"pub struct {made};\nimpl Predicate for {made} {{\n    fn test(&self, payload: &Payload) "
                          f"-> bool {{\n        {test}\n    }}\n}}\n")
        return made

    def tap(self, spec, name) -> str:
        made = self.declare(name)
        result = "Ok(())"
        if spec["op"] == "record":
            read = self.read(spec["key"])
            if read is None:
                body = "crate::sink::nothing();"
            else:
                kind = read.rsplit("::", 1)[1].rstrip(")")
                body = f"crate::sink::{kind}({read});"
        elif spec["op"] == "fail":
            body, result = "", f"Err({self.literal.text(spec['message'])}.into())"
        elif spec["op"] == "noop":
            body = ""
        else:
            raise Unsupported(f"unknown tap op {spec['op']!r}")
        self.items.append(f"impl Tap for {made} {{\n    fn observe(&self, payload: &Payload) -> "
                          f"Result<(), StepError> {{\n        {body}\n        {result}\n    }}\n}}\n")
        return made

    def pipeline(self, type_name, steps):
        calls = []
        for step in steps:
            kind, name = step["kind"], step["name"]
            if kind == "filter":
                calls.append(f"pipeline.add_filter({self.filter(step, name)});")
            elif kind == "tap":
                calls.append(f"pipeline.add_tap({self.tap(step, name)});")
            elif kind == "valve":
                predicate = self.predicate(step["when"], name)
                calls.append(f"pipeline.add_valve({predicate}, {self.filter(step['filter'], name)});")
            elif kind == "pipeline":
                inner = f"Nested{len(self.names)}"
                self.names[inner] = name
                self.pipeline(inner, step["steps"])
                calls.append(f"pipeline.add_pipeline(Pipeline::named({inner}));")
            else:
                raise Unsupported(f"unknown step kind {kind!r}")
        body = "\n        ".join(calls)
        self.items.append(f"pub struct {type_name};\nimpl NamedPipeline for {type_name} {{\n    fn add_steps(&self, "
                          f"pipeline: &mut Pipeline) {{\n        {body}\n    }}\n}}\n")
