// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Gives the text of the two files of each component. The component does nothing, and its test fails on purpose
/// (conformance/ADD.md).
///
/// Reads components. Writes componentText and testText of each component.
struct RenderFilesFilter: FilterOf {
    func call(_ run: inout AddRun) {
        for i in run.components.indices {
            let component = run.components[i]
            run.components[i].componentText = component.kind == "pipeline" ? pipeline(component) : step(component)
            run.components[i].testText = test(component)
        }
    }

    private func header(_ name: String, _ says: String) -> String {
        let lines = "\(name): \(says)".split(omittingEmptySubsequences: false, whereSeparator: \.isNewline)
        return lines.map { line in
            let end = line.lastIndex { !$0.isWhitespace }.map { line.index(after: $0) } ?? line.startIndex
            return (end == line.startIndex ? "//" : "// \(line[..<end])") + "\n"
        }.joined()
    }

    private func top(_ component: Component) -> String {
        var says = component.description[...]
        while says.last?.isWhitespace == true { says.removeLast() }
        if says.isEmpty { says = "TODO: say what \(component.typeName) does." }
        return header(component.typeName, String(says)) + "import Codeupipe\n\n"
    }

    private func step(_ component: Component) -> String {
        let (role, says, methods) =
            switch component.kind {
            case "filter": ("Filter", "it changes nothing yet", ["call(_ payload: inout Payload) {}"])
            case "predicate": ("Predicate", "its answer is always no", ["test(_ payload: Payload) -> Bool { false }"])
            case "tap": ("Tap", "it reads nothing yet", ["observe(_ payload: Payload) {}"])
            default:
                (
                    "Hook", "it does nothing at each event",
                    [
                        "before(_ step: String, _ payload: Payload) {}", "after(_ step: String, _ payload: Payload) {}",
                        "onError(_ step: String, _ error: any Error, _ payload: Payload) {}",
                    ]
                )
            }
        return top(component) + "/// \(component.typeName) is a \(role): \(says).\nstruct \(component.typeName): \(role) {\n"
            + methods.map { "    func \($0)\n" }.joined(separator: "\n") + "}\n"
    }

    private func pipeline(_ component: Component) -> String {
        let says =
            component.calls.isEmpty ? "is a Pipeline with no steps yet" : "is a Pipeline: its steps come from the layout"
        let calls = component.calls.map { call in
            "        \(call.method)(\(call.types.map { "\($0)()" }.joined(separator: ", ")))\n"
        }
        return top(component) + "/// \(component.typeName) \(says).\n"
            + "final class \(component.typeName): Pipeline, @unchecked Sendable {\n"
            + "    override init() {\n        super.init()\n\(calls.joined())    }\n}\n"
    }

    private func test(_ component: Component) -> String {
        let type = component.typeName
        return header("\(type)Tests", "the acceptance case of \(type).") + """
            import XCTest

            @testable import \(component.module)

            final class \(type)Tests: XCTestCase {
                func testAcceptance() {
                    _ = \(type)()
                    XCTFail("Write the acceptance case for \(type).")
                }
            }

            """
    }
}
