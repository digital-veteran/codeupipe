# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CaseSource: the Rust source of one case, as a developer who knows the type of each key would write it."""

from .rust_literal import RustLiteral
from .unsupported import Unsupported

_AS = {"bool": "as_bool", "number": "as_f64", "text": "as_str"}
_TRUTHY = {"bool": "{read}.unwrap_or(false)", "number": "{read}.unwrap_or(0.0) != 0.0",
           "text": '!{read}.unwrap_or("").is_empty()',
           "any": ("match {read} {{ None | Some(Value::Null) => false, Some(Value::Bool(b)) => b, "
                   "Some(Value::Number(n)) => n != 0.0, Some(Value::String(s)) => !s.is_empty(), "
                   "Some(Value::List(l)) => !l.is_empty(), Some(Value::Map(m)) => !m.is_empty() }}")}

_EQUALS = """pub struct EqualsPredicate {
    pub key: String,
    pub value: f64,
}
impl Predicate for EqualsPredicate {
    fn test(&self, payload: &Payload) -> bool {
        payload.get(&self.key).and_then(Value::as_f64) == Some(self.value)
    }
}
"""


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
        if "pipeline_state" in self.case.get("expect", {}) and not self.case.get("given_state"):
            raise Unsupported("compiled code has no Pipeline object to ask for the State of its last run")
        self.learn_types(self.case["steps"])
        for key, value in self.case["input"].items():
            self.learn(key, self.literal.kind(value))
        self.pipeline("CasePipeline", self.case["steps"], self.case)
        return "use codeupipe::*;\n\n" + "\n".join(self.items)

    def learn(self, key, kind):
        """A key that the case gives two types is any value."""
        self.types[key] = kind if self.types.get(key, kind) == kind else "any"

    def learn_types(self, steps):
        for step in steps:
            if step["kind"] == "pipeline":
                self.learn_types(step["steps"])
                continue
            if step["kind"] == "valve":
                when = step["when"]
                if when["op"] == "equals":
                    self.learn(when["key"], self.literal.kind(when["value"]))
                step = {**step["filter"], "kind": "filter"}
            op = step["op"]
            if op in ("set", "mutate"):
                self.learn(step["key"], self.literal.kind(step["value"]))
            elif op == "add":
                self.learn(step["key"], "number")
            elif op == "append":
                self.learn(step["key"], "any")
            elif op == "has":
                self.learn(step["to"], "bool")
            elif op in ("to_dict", "fork"):
                if op == "fork":
                    self.learn(step["key"], self.literal.kind(step["value"]))
                self.learn(step["to"], "any")
            elif op == "merge":
                for key, value in step["value"].items():
                    self.learn(key, self.literal.kind(value))

    def read(self, key) -> str:
        """The typed read of a key; any value, or a key that the case never gives a value, is read whole."""
        kind = self.types.get(key, "any")
        if kind == "any":
            return f"payload.get({self.literal.text(key)}).cloned()"
        return f"payload.get({self.literal.text(key)}).and_then(Value::{_AS[kind]})"

    def number(self, key) -> str:
        return f"payload.get({self.literal.text(key)}).and_then(Value::as_f64)"

    def declare(self, name) -> str:
        made = f"Step{len(self.names)}"
        self.names[made] = name
        self.items.append(f"pub struct {made};")
        return made

    def contract(self, spec) -> str:
        """The methods ``requires`` and ``ensures`` of a step or a pipeline, when the case gives it conditions."""
        methods = ""
        for side in ("requires", "ensures"):
            if side in spec:
                conditions = ", ".join(f"Box::new({self.condition(one)})" for one in spec[side])
                methods += f"    fn {side}(&self) -> Conditions {{\n        vec![{conditions}]\n    }}\n"
        return methods

    def condition(self, spec) -> str:
        key = self.literal.text(spec.get("key", ""))
        if spec["op"] == "key":
            kind = f"KeyType::{spec['type'].capitalize()}" if "type" in spec else "None"
            return f"KeyPredicate::new({key}, {kind})"
        if spec["op"] == "fail":
            raise Unsupported("a Predicate in Rust gives a bool, and cannot fail")
        if spec["op"] != "equals" or self.literal.kind(spec["value"]) != "number":
            raise Unsupported("a condition is a key, or equals a number, here")
        if _EQUALS not in self.items:
            self.items.append(_EQUALS)
        return f"EqualsPredicate {{ key: {key}.to_string(), value: {self.literal.of(spec['value'])} }}"

    def filter(self, spec, name) -> str:
        made, op, text = self.declare(name), spec["op"], self.literal.text
        result = "Ok(())"
        if op in ("set", "mutate"):
            body = f"payload.insert({text(spec['key'])}, {self.literal.of(spec['value'])});"
        elif op == "add":
            read = self.number(spec["key"])
            body = (f"let sum = {read}.unwrap_or(0.0) + {self.literal.of(spec['by'])};\n"
                    f"        payload.insert({text(spec['key'])}, sum);")
        elif op == "fail":
            body, result = "", f"Err({text(spec['message'])}.into())"
        elif op == "append":
            body = (f"let mut list = payload.get({text(spec['key'])}).and_then(Value::as_list)"
                    f".map(<[Value]>::to_vec).unwrap_or_default();\n"
                    f"        list.push({self.literal.any(spec['value'])});\n"
                    f"        payload.insert({text(spec['key'])}, Value::List(list));")
        elif op == "run_again":
            body = "crate::sink::run_again();"
        elif op == "remove":
            body = f"payload.remove({text(spec['key'])});"
        elif op == "has":
            body = f"payload.insert({text(spec['to'])}, payload.has({text(spec['key'])}));"
        elif op == "merge":
            body = self.merge(spec["value"])
        elif op == "to_dict":
            body = (f"let snapshot = payload.to_dict();\n"
                    f"        payload.insert({text(spec['to'])}, snapshot);")
        elif op == "fork":
            body = (f"let mut forked = payload.copy();\n"
                    f"        forked.insert({text(spec['key'])}, {self.literal.of(spec['value'])});\n"
                    f"        payload.insert({text(spec['to'])}, forked.to_dict());")
        elif op == "copy":
            body = self.copy(spec["from"], spec["to"])
        else:
            raise Unsupported(f"the compiled form has no step for the filter op {op!r}")
        self.items.append(self.impl_of(spec, made, "Filter", body, result))
        return made

    def impl_of(self, spec, made, role, body, result) -> str:
        """The impl of a Filter or a Tap, or of an AsyncFilter or an AsyncTap when the case says ``"async": true``.
        An async step waits first, as a real one does, and its result has a type."""
        contract = self.contract(spec)
        if spec.get("async"):
            if role == "Filter":
                head = f"impl AsyncFilter for {made} {{\n    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {{"
            else:
                head = f"impl AsyncTap for {made} {{\n    fn observe<'a>(&'a self, payload: &'a Payload) -> StepFuture<'a> {{"
            return (head + f"\n        Box::pin(async move {{\n            crate::exec::pause().await;\n            {body}\n"
                    f"            let outcome: Result<(), StepError> = {result};\n            outcome\n        }})\n    }}\n"
                    f"{contract}}}\n")
        if role == "Filter":
            return (f"impl Filter for {made} {{\n    fn call(&self, payload: &mut Payload) -> "
                    f"Result<(), StepError> {{\n        {body}\n        {result}\n    }}\n{contract}}}\n")
        return (f"impl Tap for {made} {{\n    fn observe(&self, payload: &Payload) -> "
                f"Result<(), StepError> {{\n        {body}\n        {result}\n    }}\n{contract}}}\n")

    def merge(self, values) -> str:
        """One merge of a map. The values of a Map are of one type, so two types are written as ``Value``."""
        kinds = {self.literal.kind(value) for value in values.values()}
        write = self.literal.of if len(kinds) == 1 and "any" not in kinds else self.literal.any
        pairs = ", ".join(f"({self.literal.text(key)}, {write(value)})" for key, value in values.items())
        return f"payload.merge(&Payload::from_map(Map::from([{pairs}])));"

    def copy(self, source, target) -> str:
        """A copy of any value, null for a key that is not there, whatever type the case shows for the key."""
        return (f"let copied = payload.get({self.literal.text(source)}).cloned().unwrap_or(Value::Null);\n"
                f"        payload.insert({self.literal.text(target)}, copied);")

    def predicate(self, when, name) -> str:
        made = f"When{len(self.names)}"
        key = when["key"]
        if when["op"] == "truthy":
            test = _TRUTHY[self.types.get(key, "any")].format(read=self.read(key))
        elif when["op"] == "equals":
            kind = self.types.get(key, "any")
            value = self.literal.any(when["value"]) if kind == "any" else self.literal.of(when["value"])
            test = f"{self.read(key)} == Some({value})"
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
            kind = _AS.get(self.types.get(spec["key"], "any"), "value")
            body = f"crate::sink::{kind}({read});"
        elif spec["op"] == "fail":
            body, result = "", f"Err({self.literal.text(spec['message'])}.into())"
        elif spec["op"] == "noop":
            body = ""
        else:
            raise Unsupported(f"unknown tap op {spec['op']!r}")
        self.items.append(self.impl_of(spec, made, "Tap", body, result))
        return made

    def pipeline(self, type_name, steps, spec):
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
                self.pipeline(inner, step["steps"], step)
                calls.append(f"pipeline.add_pipeline(Pipeline::named({inner}));")
            else:
                raise Unsupported(f"unknown step kind {kind!r}")
        if type_name == "CasePipeline" and self.case.get("hooks"):
            # The compiler reads the name only; the harness gives the Observer.
            calls.insert(0, "pipeline.use_hook(CaseHook);")
            if self.case["hooks"] == "async":
                self.items.append("pub struct CaseHook;\nimpl AsyncHook for CaseHook {}\n")
        body = "\n        ".join(calls)
        self.items.append(f"pub struct {type_name};\nimpl NamedPipeline for {type_name} {{\n    fn add_steps(&self, "
                          f"pipeline: &mut Pipeline) {{\n        {body}\n    }}\n{self.contract(spec)}}}\n")
