# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Harness: the C++ program that runs the compiled modules and prints what happened, one JSON line for each case."""

import re

from .cpp_literal import CppLiteral
from .unsupported import Unsupported

SINK = r"""// Where the steps of the cases record what they see.
#pragma once

#include <concepts>
#include <exception>
#include <functional>
#include <iostream>
#include <sstream>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace sink {

inline std::vector<std::string> taps;
inline std::vector<std::string> events;
inline std::function<void()> again;

// As JSON text. A Value writes itself so.
template <class T>
std::string json(const T& value) {
    std::ostringstream out;
    out.precision(17);
    if constexpr (std::same_as<T, bool>) {
        out << (value ? "true" : "false");
    } else if constexpr (std::same_as<T, std::string>) {
        out << '"';
        for (const char c : value) {
            constexpr std::string_view digits = "0123456789abcdef";
            const auto byte = static_cast<unsigned char>(c);
            if (byte < 32 || c == '"' || c == '\\') {
                out << "\\u00" << digits[byte >> 4] << digits[byte & 15];
            } else {
                out << c;
            }
        }
        out << '"';
    } else {
        out << value;
    }
    return out.str();
}

inline std::string joined(const std::vector<std::string>& items) {
    std::string out;
    for (const std::string& item : items) out += (out.empty() ? "" : ", ") + item;
    return "[" + out + "]";
}

inline std::string names(const std::vector<std::string>& items) {
    std::vector<std::string> out;
    for (const std::string& item : items) out.push_back(json(item));
    return joined(out);
}

template <class T>
void record(const T& value) {
    taps.push_back(json(value));
}
inline void event(std::string_view kind, std::string_view step) {
    events.push_back(std::string(kind) + ":" + std::string(step));
}

// Runs the pipeline of the case again, once: the inner run does not run it a third time.
inline void run_again() {
    if (const auto run = std::exchange(again, nullptr)) run();
}

template <class State>
std::string state(const State& state) {
    std::vector<std::string> labels;
    for (const auto& failure : state.errors) labels.push_back(failure.label);
    return "\"executed\": " + names(state.executed) + ", \"skipped\": " + names(state.skipped) + ", \"errors\": " + names(labels);
}

}  // namespace sink
"""

CMAKE = """cmake_minimum_required(VERSION 3.20)
project(cases LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 20)
file(GLOB sources *.cpp)
add_executable(cases ${sources})
if(MSVC)
    target_compile_options(cases PRIVATE /utf-8 /bigobj)
endif()
"""

_CASE = """
static std::string plain{index}(const case{index}::CaseData& data) {{
    std::string out;
{prints}
    return "{{" + out + "}}";
}}

void play{index}() {{
    case{index}::CaseData input;
{values}
    const std::string before = plain{index}(input);
    std::vector<std::string> inner;
    sink::taps.clear();
    sink::events.clear();
    sink::again = [&] {{
        case{index}::CaseData again;
{again}
        case{index}::State state;
        case{index}::run_observed(again, state);
        inner.push_back("{{" + sink::state(state) + "}}");
    }};
    case{index}::State state;
    state.executed = {{"of another run"}};
    std::string failed = "null", fields = "{{}}";
    try {{
        fields = plain{index}(case{index}::run_observed(input, state));
    }} catch (const std::exception& error) {{
        failed = sink::json(std::string(error.what()));
    }}
    sink::again = nullptr;
    std::cout << "{{\\"index\\": {index}, \\"error\\": " << failed << ", \\"fields\\": " << fields << ", " << sink::state(state)
              << ", \\"hooks\\": " << sink::names(sink::events) << ", \\"taps\\": " << sink::joined(sink::taps)
              << ", \\"same\\": " << (plain{index}(input) == before ? "true" : "false") << ", \\"inner\\": " << sink::joined(inner)
              << "}}\\n";
}}
"""

_PARTS = 4


# cup: allow-plain text of the C++ program; BuildAndRunFilter is the step that uses it
class Harness:
    def case(self, index, case, module) -> tuple:
        """The code that runs one module, and the keys that its struct has."""
        fields = re.findall(r'std::optional<([\w:]+)> (\w+);  // The key "(.*?)"\.', module)
        literal = CppLiteral(f"case{index}::Value")
        prints = "\n".join(
            f'    if (data.{field}) out += std::string(out.empty() ? "" : ", ") + {literal.text(literal.text(key) + ": ")}'
            f" + sink::json(*data.{field});" for _kind, field, key in fields)
        again = next((step["input"] for step in case["steps"] if step.get("op") == "run_again"), {})
        others = "Value::Map cup_other" in module
        code = _CASE.format(index=index, prints=prints, values=self.values("input", fields, case["input"], literal, others),
                            again=self.values("again", fields, again, literal, others))
        return code, [key for _kind, _field, key in fields]

    def values(self, target, fields, given, literal, others) -> str:
        lines, named = [], set()
        for kind, field, key in fields:
            named.add(key)
            if key not in given:
                continue
            value = given[key]
            expected = {bool: "bool", int: "double", float: "double", str: "std::string"}.get(type(value))
            if kind != "Value" and expected != kind:
                raise Unsupported(f"the compiler types the key {key!r} as {kind}, and the input gives another type")
            lines.append(f"    {target}.{field} = {literal.value(value) if kind == 'Value' else literal.of(value)};")
        rest = {key: value for key, value in given.items() if key not in named}
        if others and rest:
            # The compiled to_dict gives the keys that no step names, so the input has them here.
            lines.append(f"    {target}.cup_other = {literal.of(rest)};")
        return "\n".join(lines)

    def files(self, codes) -> dict:
        """The program. The cases are in a few files, so that they build side by side."""
        files = {}
        for part in range(_PARTS):
            here = [index for place, index in enumerate(codes) if place % _PARTS == part]
            includes = "".join(f'#include "case{index}.hpp"\n' for index in here)
            files[f"part{part}.cpp"] = '#include "sink.hpp"\n' + includes + "".join(codes[index] for index in here)
        declared = "".join(f"void play{index}();\n" for index in codes)
        calls = "".join(f"    play{index}();\n" for index in codes)
        files["main.cpp"] = f"{declared}\nint main() {{\n{calls}}}\n"
        return files
