// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeCompile
import Foundation
import XCTest

final class CompileTests: XCTestCase {
    private let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()

    private func compile(_ path: String, _ pipeline: String) throws -> String {
        try CompilePipeline().run(CompileRun(paths: [path], pipeline: pipeline)).module
    }

    /// Set UPDATE_EXPECTED=1 to write the expected modules again, and read the difference.
    func testTheCompilerWritesTheExpectedModules() throws {
        let examples = root.appendingPathComponent("../../codeupipe-swift/Examples/Pricing").standardized
        let fixtures = root.appendingPathComponent("Fixtures")
        let all = [
            ("Pricing", examples), ("Everything", fixtures.appendingPathComponent("Shop")),
            ("Ledger", fixtures.appendingPathComponent("Ledger")), ("Signup", fixtures.appendingPathComponent("Signup")),
            ("Names", fixtures.appendingPathComponent("Names")),
        ]
        for (name, folder) in all {
            let got = try compile(folder.path, name + "Pipeline")
            let file = root.appendingPathComponent("Expected/\(name).swift")
            if ProcessInfo.processInfo.environment["UPDATE_EXPECTED"] != nil {
                try got.write(to: file, atomically: true, encoding: .utf8)
            }
            XCTAssertEqual(try String(contentsOf: file, encoding: .utf8).replacingOccurrences(of: "\r\n", with: "\n"), got)
        }
    }

    /// The message of the refusal of P, or "".
    private func refusal(_ source: String) throws -> String {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent("cup-compile-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        try ("import Codeupipe\n" + source).write(
            to: folder.appendingPathComponent("P.swift"), atomically: true, encoding: .utf8)
        do {
            _ = try compile(folder.path, "P")
            return ""
        } catch let found as Refusal { return found.description }
    }

    private func pipeline(_ body: String) -> String {
        "final class P: Pipeline, @unchecked Sendable { override init() { super.init(); \(body) } }\n"
    }

    private func steps(_ body: String) -> String {
        "struct S: Filter { func call(_ payload: inout Payload) {} }\n" + pipeline(body)
    }

    private func filter(_ body: String, _ more: String = "", _ setting: String = "\"a\"") -> String {
        "\(more)\nstruct S: Filter {\n    let key: String\n    func call(_ payload: inout Payload) { \(body) }\n}\n"
            + pipeline("addFilter(S(key: \(setting)))")
    }

    private func one(_ step: String) -> String { step + "\n" + pipeline("addFilter(S())") }

    private func refused(_ shapes: [(name: String, source: String, want: String)], line: UInt = #line) throws {
        for shape in shapes {
            let got = try refusal(shape.source)
            XCTAssert(got.contains(shape.want), "\(shape.name): want \"\(shape.want)\", got \"\(got)\"", line: line)
        }
    }

    func testAUseOfThePayloadThatPlainDataDoesNotHaveIsRefused() throws {
        try refused([
            ("another method", filter("payload.withTrace(\"a\")"), "is not in plain data"),
            ("a property", filter("print(payload.lineage)"), "given to other code"),
            ("a copy that is not kept", filter("print(payload.copy().toDict())"), "is kept in a name"),
            ("a merge from elsewhere", filter("payload.merge(other())", "func other() -> Payload { [:] }"), "did not make"),
            ("given to a function", filter("keep(payload)", "func keep(_ given: Any) {}"), "given to other code"),
            ("in a text", filter("print(\"\\(payload)\")"), "given to other code"),
            ("in a list", filter("let all = [payload]"), "given to other code"),
            ("a key path", filter("print(payload[keyPath: \\.traceId])"), "given to other code"),
            ("a write in an expression", filter("let done: Void = payload.insert(\"a\", 1)"), "not in an expression"),
            (
                "a key from a function", filter("print(payload.has(name()))", "func name() -> String { \"a\" }"),
                "not text in the code"
            ),
            ("a key from the data", filter("for k in [\"a\"] { payload.remove(k) }"), "not text in the code"),
            ("a key with a value in it", filter("payload.remove(\"a\\(1)\")"), "not text in the code"),
            (
                "a key that a parameter hides",
                filter("[\"b\"].forEach { NAME in payload.remove(NAME) }", "let NAME = \"a\""),
                "not text in the code"
            ),
            ("a key two times", filter("payload.merge([\"a\": 1, \"a\": 2])"), "two times in one merge"),
            ("the name again", filter("[1].forEach { payload in print(payload) }"), "a name of its own"),
            ("a new Payload", filter("let one = Payload()"), "given to other code"),
            ("another part", filter("let state = State()"), "is not in plain code"),
            (
                "an extension", filter("payload.fix()", "extension Payload { mutating func fix() {} }"),
                "is not in plain data"
            ),
        ])
    }

    func testAStepThatIsNotPlainCodeIsRefused() throws {
        let call = "func call(_ payload: inout Payload) {}"
        try refused([
            (
                "a variable", filter("payload.insert(\"a\", count)", "nonisolated(unsafe) var count = 1"),
                "variable of the program"
            ),
            ("a lock", filter("seen.lock()", "import Foundation\nlet seen = NSLock()"), "variable of the program"),
            (
                "a member that changes", one("final class S: Filter, @unchecked Sendable {\n  var n = 0\n  \(call)\n}"),
                "does not change its settings"
            ),
            (
                "a static variable", one("struct S: Filter {\n  nonisolated(unsafe) static var n = 0\n  \(call)\n}"),
                "does not change its settings"
            ),
            (
                "a lock of its own", one("import Foundation\nstruct S: Filter {\n  let lock = NSLock()\n  \(call)\n}"),
                "does not change its settings"
            ),
            ("another supertype", one("protocol B {}\nstruct S: Filter, B { \(call) }"), "another supertype"),
            ("type parameters", one("struct S<T>: Filter { \(call) }"), "type parameters"),
            ("two inits", one("struct S: Filter {\n  init() {}\n  init(_ n: Int) {}\n  \(call)\n}"), "two inits"),
            ("an extension of it", one("struct S: Filter { \(call) }\nextension S { func more() {} }"), "with an extension"),
            ("a role in an extension", one("struct S {}\nextension S: Filter { \(call) }"), "with an extension"),
            ("another step", filter("T().call(&payload)", "struct T: Filter { \(call) }"), "a step that uses another step"),
            ("a step in a step", filter("print(T.self)", "struct T: Filter { \(call) }"), "a step that uses another step"),
            (
                "a name of the module", filter("payload.insert(\"a\", run())", "func run() -> Int { 1 }"),
                "a name of the module"
            ),
            (
                "the name of the data", filter("payload.insert(\"a\", PData().a)", "struct PData { let a = 1 }"),
                "a name of the module"
            ),
            ("unread code", filter("payload.has(\"a\""), "P.swift:"),
        ])
    }

    func testAKeyThatAnotherNameHidesIsRefused() throws {
        let bodies = [
            "let (NAME, n) = (\"b\", 1); payload.insert(NAME, n)",
            "for (n, NAME) in [\"b\"].enumerated() { payload.insert(NAME, n) }",
            "[\"b\"].forEach { (NAME: String) -> Void in payload.insert(NAME, 1) }",
            "[\"b\": 1].forEach { NAME, n in payload.insert(NAME, n) }",
            "if case let .some(NAME) = Optional(\"b\") { payload.insert(NAME, 1) }",
            "switch (1, \"b\") { case let (n, NAME): payload.insert(NAME, n) }",
        ]
        try refused(bodies.map { ($0, filter($0, "let NAME = \"a\""), "not text in the code") })
    }

    func testAKeyThatTheInitChangesIsRefused() throws {
        let inits = [
            "let key: String; init(_ a: String) { if a == \"b\" { key = \"1\" } else if a == \"c\" { key = \"2\" } else { key = \"3\" } }",
            "var key = \"a\"; init(_ a: String) { if a == \"x\" { key = \"b\" } }",
            "var key: String; init(_ a: String) { key = a; key += \"x\" }",
            "var key: String; init(_ a: String) { key = a; key.append(\"x\") }",
            "let key: String; init(_ a: String) { let a = \"q\"; key = a }",
        ]
        try refused(
            inits.map {
                (
                    $0,
                    "struct S: Filter { \($0)\n func call(_ payload: inout Payload) { payload.insert(key, 1) } }\n"
                        + pipeline("addFilter(S(\"b\"))"), "not text in the code"
                )
            })
    }

    func testStateThatIsNotInTheStepIsRefused() throws {
        let box = "final class Box: @unchecked Sendable { var n = 0 }\nfunc make() -> Box { Box() }\n"
        let call = "func call(_ payload: inout Payload) { payload.insert(\"a\", 1) }"
        try refused([
            (
                "made by a function", box + one("struct S: Filter { let b = make()\n \(call) }"),
                "does not change its settings"
            ),
            (
                "in another type",
                box + "struct Holder: Sendable { let b = Box() }\n"
                    + one("struct S: Filter { let h = Holder()\n \(call) }"), "does not change its settings"
            ),
            (
                "of an enum", filter("payload.insert(\"a\", C.n)", "enum C { nonisolated(unsafe) static var n = 0 }"),
                "variable of the program"
            ),
            (
                "of an extension",
                filter("payload.insert(\"a\", Int.n)", "extension Int { nonisolated(unsafe) static var n = 0 }"),
                "variable of the program"
            ),
            (
                "of a function",
                filter("payload.insert(\"a\", kept().n)", box + "let one = make()\nfunc kept() -> Box { one }"),
                "variable of the program"
            ),
        ])
    }

    func testCodeThatTheModuleCannotHaveIsRefused() throws {
        try refused([
            ("a branch", filter("#if os(Linux)\npayload.remove(\"a\")\n#else\npayload.remove(\"b\")\n#endif\n"), "#else"),
            ("a constant in a branch", "#if DEBUG\nlet N = 1\n#endif\n" + filter("payload.insert(\"a\", N)"), "#if"),
            ("steps in a branch", steps("\n#if DEBUG\naddFilter(S())\n#endif\n"), "with an #if"),
            (
                "an operator",
                filter("payload.insert(\"a\", 2 ** 3)", "infix operator **\nfunc ** (a: Int, b: Int) -> Int { a }"),
                "an operator of the files"
            ),
            (
                "a type of Swift", filter("payload.insert(\"a\", Duration().n)", "struct Duration { let n = 1 }"),
                "a name of the module"
            ),
        ])
    }

    func testANameThatTheModuleCannotHaveIsRefused() throws {
        let example = root.appendingPathComponent("../../codeupipe-swift/Examples/Pricing").standardized.path
        for name in ["my mod", "class", "Value", "String", "9a", ""] {
            XCTAssertThrowsError(
                try CompilePipeline().run(CompileRun(paths: [example], pipeline: "PricingPipeline", name: name))
            ) { XCTAssert("\($0)".contains("cannot be the name of the module"), "\($0)") }
        }
    }

    /// The type of the last value would take an exponential time.
    func testValuesThatAreMadeFromEachOtherAreRead() throws {
        let lines = (1...60).map { "let a\($0) = max(a\($0 - 1), a\($0 - 1))" }
        XCTAssertEqual(
            try refusal(filter((["let a0 = 1"] + lines + ["payload.insert(\"a\", a60)"]).joined(separator: "\n"))), "")
    }

    func testTheFilesOfADirectory() throws {
        let manager = FileManager.default
        let folder = manager.temporaryDirectory.appendingPathComponent("cup-files-\(UUID().uuidString)")
        defer { try? manager.removeItem(at: folder) }
        let text = "import Codeupipe\n" + steps("addFilter(S())")
        for name in ["Sources", ".build/copy", "vendor/copy"] {
            let inside = folder.appendingPathComponent(name)
            try manager.createDirectory(at: inside, withIntermediateDirectories: true)
            try text.write(to: inside.appendingPathComponent("P.swift"), atomically: true, encoding: .utf8)
        }
        try manager.createSymbolicLink(at: folder.appendingPathComponent("Sources/again"), withDestinationURL: folder)
        XCTAssertNoThrow(try compile(folder.path, "P"))
        // The same file, given two times.
        let paths = [folder.path, folder.path + "/./Sources/P.swift"]
        XCTAssertNoThrow(try CompilePipeline().run(CompileRun(paths: paths, pipeline: "P")))
    }

    func testAPipelineThatDoesMoreThanAddStepsIsRefused() throws {
        try refused([
            ("a loop", steps("for _ in 0...1 { addFilter(S()) }"), "only adds steps"),
            ("a condition", steps("if true { addFilter(S()) }"), "only adds steps"),
            ("another call", steps("print(1)"), "only adds steps"),
            ("lineage", steps("observe(lineage: true)"), "lineage is not compiled"),
            ("a computed setting", filter("", "func name() -> String { \"a\" }", "name()"), "as a literal"),
            ("a function that makes a step", "func make() -> S { S() }\n" + steps("addFilter(make())"), "make each step as"),
            ("no source", steps("addFilter(Missing())"), "Give the file of each step"),
            ("a wrong role", steps("addTap(S())"), "is not a codeupipe Tap"),
            ("settings that it does not take", steps("addFilter(S(1))"), "does not take these settings"),
            ("nested in itself", steps("addPipeline(P())"), "nested in itself"),
            ("a plain pipeline", steps("addPipeline(Pipeline())"), "Nest a named pipeline"),
            (
                "a hook inside",
                "struct H: Hook {}\nfinal class N: Pipeline, @unchecked Sendable { override init() { super.init(); useHook(H()) } }\n"
                    + steps("addPipeline(N())"), "a Hook on a nested pipeline"
            ),
            (
                "a setting of the pipeline", "final class P: Pipeline { init(n: Int) { super.init() } }",
                "with settings is not compiled"
            ),
            ("a member", "final class P: Pipeline { let n = 1 }", "with members is not compiled"),
            ("another method", "final class P: Pipeline { func more() {} }", "only adds steps"),
            ("an extension", steps("") + "extension P { func more() {} }", "an extension of a pipeline"),
            ("data of its own", "struct D {}\nfinal class P: PipelineOf<D> {}", "carries a Payload"),
            ("not a pipeline", "struct P {}", "is not a codeupipe Pipeline"),
            ("two of one name", steps("addFilter(S())") + "struct S {}", "declared two times"),
            ("a missing pipeline", "struct Q {}", "`P` has no source"),
        ])
    }

    func testARefusalNamesThePlace() throws {
        let got = try refusal(steps("addFilter(Missing())"))
        XCTAssert(got.contains("P.swift:3:90: "), got)
    }
}
