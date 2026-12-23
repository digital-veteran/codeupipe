# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Harness: the Go program that runs the compiled packages and prints what happened, one JSON line for each case."""

import re

from .go_literal import GoLiteral
from .unsupported import Unsupported

SINK = """// Package sink is where the steps of the cases record what they see.
package sink

var (
    Taps  []any
    Again func()
)

func Record(value any) { Taps = append(Taps, value) }

// RunAgain runs the pipeline of the case again, once: the inner run does not
// run it a third time.
func RunAgain() {
    if run := Again; run != nil {
        Again = nil
        run()
    }
}
"""

_PRELUDE = """package main

import (
    "context"
    "encoding/json"
    "os"
    "reflect"

    "cupstatic/sink"
{imports}
)

type events []string

type hook[D any] struct{{ seen *events }}

func (h hook[D]) Before(_ context.Context, step string, _ *D) {{ *h.seen = append(*h.seen, "before:"+step) }}
func (h hook[D]) After(_ context.Context, step string, _ *D)  {{ *h.seen = append(*h.seen, "after:"+step) }}
func (h hook[D]) OnError(_ context.Context, step string, _ error, _ *D) {{
    *h.seen = append(*h.seen, "error:"+step)
}}

func set(data any, field string, value any) {{
    opt := reflect.ValueOf(data).Elem().FieldByName(field)
    if value != nil {{
        opt.FieldByName("Value").Set(reflect.ValueOf(value))
    }}
    opt.FieldByName("Set").SetBool(true)
}}

// plain gives the fields that are set, as JSON text.
func plain(data any, keys map[string]string) string {{
    out := map[string]any{{}}
    value := reflect.ValueOf(data)
    for field, key := range keys {{
        opt := value.FieldByName(field)
        if opt.FieldByName("Set").Bool() {{
            out[key] = opt.FieldByName("Value").Interface()
        }}
    }}
    text, err := json.Marshal(out)
    if err != nil {{
        panic(err)
    }}
    return string(text)
}}

func list[T any](items []T) []T {{ return append([]T{{}}, items...) }}

func report(value map[string]any) {{
    if err := json.NewEncoder(os.Stdout).Encode(value); err != nil {{
        panic(err)
    }}
}}
"""

_CASE = """
func play{index}() {{
    ctx := context.Background()
    keys := map[string]string{{{keys}}}
    var input case{index}.CaseData
{values}
    before := plain(input, keys)
    inner := []any{{}}
    sink.Taps = nil
    sink.Again = func() {{
        var again case{index}.CaseData
{again}
        var state case{index}.State
        _, _ = case{index}.RunObserved(ctx, again, &state)
        labels := []string{{}}
        for _, failure := range state.Errors {{
            labels = append(labels, failure.Label)
        }}
        inner = append(inner, map[string]any{{"executed": list(state.Executed), "skipped": list(state.Skipped),
            "errors": labels}})
    }}
    var state case{index}.State
    seen := events{{}}
    out, err := case{index}.RunObserved(ctx, input, &state, hook[case{index}.CaseData]{{&seen}})
    sink.Again = nil
    var failed any
    fields := json.RawMessage("{{}}")
    if err != nil {{
        failed = err.Error()
    }} else {{
        fields = json.RawMessage(plain(out, keys))
    }}
    labels := []string{{}}
    for _, failure := range state.Errors {{
        labels = append(labels, failure.Label)
    }}
    report(map[string]any{{"index": {index}, "error": failed, "fields": fields, "executed": list(state.Executed),
        "skipped": list(state.Skipped), "errors": labels, "hooks": seen, "taps": list(sink.Taps),
        "same": plain(input, keys) == before, "inner": inner}})
}}
"""


# cup: allow-plain text of the Go program; BuildAndRunFilter is the step that uses it
class Harness:
    def __init__(self):
        self.literal = GoLiteral()

    def case(self, index, case, module) -> tuple:
        """The code that runs one package, and the keys that its struct has."""
        fields = re.findall(r'// The key "(.*?)"\.\s+(\w+)\s+Opt\[(\w+)\]', module)
        keys = ", ".join(f'"{field}": {self.literal.text(key)}' for key, field, _kind in fields)
        again = next((step["input"] for step in case["steps"] if step.get("op") == "run_again"), {})
        values, inner = self.values("input", fields, case["input"]), self.values("again", fields, again)
        if "CupOther map[string]any" in module:
            # The compiled ToDict gives the keys that no step names, so the input has them here.
            values += self.others("input", fields, case["input"])
            inner += self.others("again", fields, again)
        code = _CASE.format(index=index, keys=keys, values=values, again=inner)
        return code, [key for key, _field, _kind in fields]

    def others(self, target, fields, given) -> str:
        """The keys of the input that no step names."""
        named = {key for key, _field, _kind in fields}
        pairs = ", ".join(f"{self.literal.text(key)}: {self.literal.of(value)}"
                          for key, value in given.items() if key not in named)
        return f"\n    {target}.CupOther = map[string]any{{{pairs}}}" if pairs else ""

    def values(self, target, fields, given) -> str:
        lines = []
        for key, field, kind in fields:
            if key not in given:
                continue
            value = given[key]
            expected = {bool: "bool", int: "float64", float: "float64", str: "string"}.get(type(value))
            if kind != "any" and expected != kind:
                raise Unsupported(f"the compiler types the key {key!r} as {kind}, and the input gives another type")
            lines.append(f'    set(&{target}, "{field}", {self.literal.of(value)})')
        return "\n".join(lines)

    def program(self, codes) -> str:
        imports = "\n".join(f'    "cupstatic/case{index}"' for index in codes)
        calls = "".join(f"    play{index}()\n" for index in codes)
        return _PRELUDE.format(imports=imports) + "".join(codes.values()) + f"\nfunc main() {{\n{calls}}}\n"
