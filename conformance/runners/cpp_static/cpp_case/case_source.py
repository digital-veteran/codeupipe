# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CaseSource: the C++ source of one case, as a developer would write its steps."""

from .cpp_literal import CppLiteral
from .unsupported import Unsupported

_HEAD = """#pragma once

#include <stdexcept>
#include <string>

#include "codeupipe/codeupipe.hpp"
#include "sink.hpp"

struct CaseHook : codeupipe::Hook {
    void before(std::string_view step, const codeupipe::Payload& payload) const override { sink::event("before", step); }
    void after(std::string_view step, const codeupipe::Payload& payload) const override { sink::event("after", step); }
    void on_error(std::string_view step, std::exception_ptr error, const codeupipe::Payload& payload) const override {
        sink::event("error", step);
    }
};
"""

_TRUTHY = """const codeupipe::Value& value = payload.get(%(key)s);
        if (value.is_bool()) return value.as_bool();
        if (value.is_number()) return value.as_number() != 0;
        if (value.is_string()) return !value.as_string().empty();
        if (value.is_list()) return !value.as_list().empty();
        return value.is_map() && !value.as_map().empty();"""

_ADD = """double sum = %(by)s;
        if (payload.has(%(key)s)) {
            const codeupipe::Value& value = payload.get(%(key)s);
            if (!value.is_number()) throw std::runtime_error("'" + std::string(%(key)s) + "' is not a number");
            sum += value.as_number();
        }
        payload.insert(%(key)s, sum);"""

_APPEND = """codeupipe::Value::List list;
        const codeupipe::Value& items = payload.get(%(key)s);
        if (items.is_list()) {
            list = items.as_list();
        } else if (!items.is_null()) {
            throw std::runtime_error("'" + std::string(%(key)s) + "' is not a list");
        }
        list.push_back(%(value)s);
        payload.insert(%(key)s, list);"""

_KEY_TYPES = {"bool": "boolean"}


# cup: allow-plain a writer that keeps the names of one case; WriteSourcesFilter is the step that uses it
class CaseSource:
    """``write()`` gives the source. ``names`` is then, for each step class, the name that the case gives the step."""

    def __init__(self, case):
        self.case = case
        self.literal = CppLiteral()
        self.names = {}
        self.items = []

    def write(self) -> str:
        if self.case.get("needs") == "sync_refusal":
            raise Unsupported("compiled C++ has no run that could refuse an async step")
        if "pipeline_state" in self.case.get("expect", {}) and not self.case.get("given_state"):
            raise Unsupported("compiled code has no Pipeline object to ask for the State of its last run")
        self.pipeline("CasePipeline", self.case["steps"], self.case)
        return _HEAD + "\n" + "\n".join(self.items)

    def declare(self, prefix, name) -> str:
        made = f"{prefix}{len(self.names)}"
        self.names[made] = name
        return made

    def method(self, made, base, signature, body):
        self.items.append(f"struct {made} : codeupipe::{base} {{\n    {signature} const override {{\n"
                          f"        {body}\n    }}\n}};\n")

    def filter(self, spec, name) -> str:
        made = self.declare("Step", name)
        self.method(made, "Filter", "void call(codeupipe::Payload& payload)", self.body(spec))
        return made + "()"

    def body(self, spec) -> str:
        op, of, text = spec["op"], self.literal.of, self.literal.text
        if op == "fail":
            return f"throw std::runtime_error({text(spec['message'])});"
        if op in ("set", "mutate"):
            return f"payload.insert({text(spec['key'])}, {of(spec['value'])});"
        if op == "add":
            return _ADD % {"key": text(spec["key"]), "by": of(spec["by"])}
        if op == "append":
            return _APPEND % {"key": text(spec["key"]), "value": of(spec["value"])}
        if op == "run_again":
            return "sink::run_again();"
        if op == "remove":
            return f"payload.remove({text(spec['key'])});"
        if op == "has":
            return f"payload.insert({text(spec['to'])}, payload.has({text(spec['key'])}));"
        if op == "copy":
            return f"payload.insert({text(spec['to'])}, payload.get({text(spec['from'])}));"
        if op == "merge":
            pairs = ", ".join(f"{{{text(key)}, {of(value)}}}" for key, value in spec["value"].items())
            return f"payload.merge(codeupipe::Payload({{{pairs}}}));"
        if op == "to_dict":
            return f"payload.insert({text(spec['to'])}, payload.to_dict());"
        if op == "fork":
            return (f"codeupipe::Payload forked = payload.copy();\n"
                    f"        forked.insert({text(spec['key'])}, {of(spec['value'])});\n"
                    f"        payload.insert({text(spec['to'])}, forked.to_dict());")
        raise Unsupported(f"the compiled form has no step for the filter op {op!r}")

    def key_predicate(self, when) -> str:
        kind = when.get("type")
        asked = f", codeupipe::KeyType::{_KEY_TYPES.get(kind, kind)}" if kind else ""
        return f"codeupipe::KeyPredicate({self.literal.text(when['key'])}{asked})"

    def predicate(self, when) -> str:
        if when["op"] == "key":
            return self.key_predicate(when)
        made = f"When{len(self.items)}"
        key = self.literal.text(when["key"])
        if when["op"] == "truthy":
            body = _TRUTHY % {"key": key}
        elif when["op"] == "equals":
            body = f"return payload.get({key}) == {self.literal.value(when['value'])};"
        else:
            raise Unsupported(f"unknown valve op {when['op']!r}")
        self.method(made, "Predicate", "bool test(const codeupipe::Payload& payload)", body)
        return made + "()"

    def tap(self, spec, name) -> str:
        made = self.declare("Step", name)
        if spec["op"] == "record":
            body = f"sink::record(payload.get({self.literal.text(spec['key'])}));"
        elif spec["op"] == "fail":
            body = f"throw std::runtime_error({self.literal.text(spec['message'])});"
        elif spec["op"] == "noop":
            body = ""
        else:
            raise Unsupported(f"unknown tap op {spec['op']!r}")
        self.method(made, "Tap", "void observe(const codeupipe::Payload& payload)", body)
        return made + "()"

    def pipeline(self, class_name, steps, spec):
        calls = ["use_hook(CaseHook());"] if class_name == "CasePipeline" and self.case.get("hooks") else []
        for step in steps:
            kind, name = step["kind"], step["name"]
            if kind in ("filter", "tap"):
                calls.append(f"add_{kind}({getattr(self, kind)(step, name)});")
            elif kind == "valve":
                calls.append(f"add_valve({self.predicate(step['when'])}, {self.filter(step['filter'], name)});")
            elif kind == "pipeline":
                inner = self.declare("Nested", name)
                self.pipeline(inner, step["steps"], step)
                calls.append(f"add_pipeline({inner}());")
            else:
                raise Unsupported(f"unknown step kind {kind!r}")
        body = "\n        ".join(calls)
        self.items.append(f"struct {class_name} : codeupipe::Pipeline {{\n    {class_name}() {{\n"
                          f"        {body}\n    }}\n}};\n")
