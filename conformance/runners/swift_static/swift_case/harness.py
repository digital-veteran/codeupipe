# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Harness: the Swift program that runs the compiled modules and prints what happened, one JSON line for each case."""

import json
import re

from .swift_literal import SwiftLiteral
from .unsupported import Unsupported

SINK = r"""// Where the steps of the cases record what they see. One case runs at a time.
struct CaseError: Error, CustomStringConvertible {
    let description: String
}

enum Sink {
    nonisolated(unsafe) static var taps: [String] = []
    nonisolated(unsafe) static var events: [String] = []
    nonisolated(unsafe) static var inner: [String] = []
    nonisolated(unsafe) static var again: (() throws -> Void)?
    nonisolated(unsafe) static var againAsync: (() async throws -> Void)?

    static func record(_ value: (some CustomStringConvertible)?) { taps.append(value.map { "\($0)" } ?? "null") }

    static func event(_ kind: String, _ step: String) { events.append(json("\(kind):\(step)")) }

    /// Runs the pipeline of the case again, once: the inner run does not run it a third time.
    static func runAgain() throws {
        let run = again
        again = nil
        try run?()
    }

    static func runAgainAsync() async throws {
        let run = againAsync
        againAsync = nil
        try await run?()
    }

    static func start() {
        taps = []
        events = []
        inner = []
    }

    static func json(_ text: String) -> String {
        "\"" + text.unicodeScalars.map { char in
            let hex = String(char.value, radix: 16)
            return " "..."~" ~= char && char != "\"" && char != "\\"
                ? String(char)
                : char.value < 0x10000 ? "\\u" + String(repeating: "0", count: 4 - hex.count) + hex : String(char)
        }.joined() + "\""
    }

    static func json(_ items: [String]) -> String { "[" + items.joined(separator: ", ") + "]" }

    static func state(_ executed: [String], _ skipped: [String], _ errors: [String]) -> String {
        "\"executed\": \(json(executed.map(json))), \"skipped\": \(json(skipped.map(json))), \"errors\": \(json(errors.map(json)))"
    }
}
"""

PACKAGE = """// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "cases", platforms: [.macOS(.v13)], targets: [.executableTarget(name: "cases", path: "Sources")])
"""

_CASE = """
private func plain{index}(_ data: Case{index}Data) -> String {{
    var out: [String] = []
{prints}
    return "{{" + out.joined(separator: ", ") + "}}"
}}

private func state{index}(_ state: Case{index}.State) -> String {{
    Sink.state(state.executed, state.skipped, state.errors.map(\\.label))
}}

func play{index}() async {{
    var input = Case{index}Data()
{values}
    let before = input
    Sink.start()
    Sink.{closure} = {{
        var again = Case{index}Data()
{again}
        var state = Case{index}.State()
        _ = {start}Case{index}.runObserved(again, state: &state)
        Sink.inner.append("{{" + state{index}(state) + "}}")
    }}
    var state = Case{index}.State()
    var failed = "null"
    var fields = "{{}}"
    do {{
        fields = plain{index}({start}Case{index}.runObserved(input, state: &state))
    }} catch {{
        failed = Sink.json("\\(error)")
    }}
    Sink.{closure} = nil
    print(
        "{{\\"index\\": {index}, \\"error\\": \\(failed), \\"fields\\": \\(fields), \\"hooks\\": \\(Sink.json(Sink.events)), "
            + "\\"taps\\": \\(Sink.json(Sink.taps)), \\"same\\": \\(input == before), \\"inner\\": \\(Sink.json(Sink.inner)), "
            + state{index}(state) + "}}")
}}
"""


# cup: allow-plain text of the Swift program; BuildAndRunFilter is the step that uses it
class Harness:
    def case(self, index, case, module) -> tuple:
        """The code that runs one module, and the keys that its data has."""
        found = re.findall(r'/// The key ("(?:[^"\\]|\\.)*")\.\n    public var (\w+): ([\w.]+)\?', module)
        fields = [(kind, field, json.loads(re.sub(r"\\u\{(\w+)\}", self.escape, key))) for key, field, kind in found]
        text = SwiftLiteral().text
        prints = "\n".join(
            f"    if let value = data.{field} {{ out.append(Sink.json({text(key)}) + \": \" + "
            f"{'Sink.json(value)' if kind == 'String' else 'String(describing: value)'}) }}" for kind, field, key in fields)
        again = next((step["input"] for step in case["steps"] if step.get("op") == "run_again"), {})
        others = "public var cupOther" in module
        waits = "func runAsync" in module
        code = _CASE.format(index=index, prints=prints, values=self.values("input", fields, case["input"], others, index),
                            again=self.values("again", fields, again, others, index),
                            start="try await " if waits else "try ", closure="againAsync" if waits else "again")
        return code, [key for _kind, _field, key in fields]

    def escape(self, found) -> str:
        return json.dumps(chr(int(found[1], 16)))[1:-1]

    def values(self, target, fields, given, others, index) -> str:
        lines, named = [], set()
        for kind, field, key in fields:
            named.add(key)
            if key not in given:
                continue
            value = given[key]
            expected = {bool: "Bool", int: "Double", float: "Double", str: "String"}.get(type(value))
            if not kind.endswith(".Value") and expected != kind:
                raise Unsupported(f"the compiler types the key {key!r} as {kind}, and the input gives another type")
            # "= nil" takes the key away.
            code = f"Case{index}.Value.null" if value is None else SwiftLiteral().of(value)
            lines.append(f"    {target}.{field} = {code}")
        rest = {key: value for key, value in given.items() if key not in named}
        if others and rest:
            # The compiled toDict gives the keys that no step names, so the input has them here.
            lines.append(f"    {target}.cupOther = {SwiftLiteral().of(rest)}")
        return "\n".join(lines)

    def files(self, codes) -> dict:
        """The program: a file for each case, and main."""
        files = {f"Play{index}.swift": code for index, code in codes.items()}
        files["main.swift"] = "".join(f"await play{index}()\n" for index in codes)
        return files
