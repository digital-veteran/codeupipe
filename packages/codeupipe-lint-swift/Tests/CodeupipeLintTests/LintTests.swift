// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Foundation
import XCTest

@testable import CodeupipeLint

final class LintTests: XCTestCase {
    private var folder = ""

    override func setUpWithError() throws {
        folder = NSTemporaryDirectory() + "cup-lint-" + UUID().uuidString
        try FileManager.default.createDirectory(atPath: folder, withIntermediateDirectories: true)
    }

    override func tearDownWithError() throws {
        try FileManager.default.removeItem(atPath: folder)
    }

    private func write(_ name: String, _ text: String) throws -> String {
        let path = folder + "/" + name
        try FileManager.default.createDirectory(
            atPath: (path as NSString).deletingLastPathComponent, withIntermediateDirectories: true)
        try text.write(toFile: path, atomically: true, encoding: .utf8)
        return path
    }

    private func lint(_ files: [String: String], _ given: LintRun = LintRun()) throws -> LintRun {
        try tearDownWithError()
        for (name, text) in files { _ = try write(name, text) }
        var run = given
        run.paths = [folder]
        return try LintPipeline().run(run)
    }

    /// "a.swift:1:2 A003"
    private func places(_ run: LintRun) -> [String] {
        run.findings.map { "\($0.path.dropFirst(folder.count + 1)):\($0.line):\($0.col) \($0.rule)" }
    }

    private func found(_ files: [String: String]) throws -> [String] { places(try lint(files)) }

    /// The findings in the body of a function of a test file, with its lines from 1.
    private func inBody(_ body: String) throws -> [String] {
        try found(["ShopTests.swift": "func f() { \(body)\n}\n"]).map { String($0.dropFirst("ShopTests.swift:".count)) }
    }

    func testAProjectThatFollowsTheRulesHasNoFinding() throws {
        let run = try lint([
            "MarkBulkFilter.swift":
                "struct MarkBulkFilter: Filter {\n func call(_ payload: inout Payload) {\n  if payload.has(\"a\") { payload.insert(\"b\", 1) }\n }\n}\n",
            "ShopPipeline.swift":
                "final class ShopPipeline: Pipeline, @unchecked Sendable {\n override init() { super.init(); addFilter(MarkBulkFilter()) }\n}\n",
            "AuditTap.swift":
                "struct AuditTap: AsyncTapOf {\n func observe(_ payload: Order) async { print(payload.state) }\n}\n",
        ])
        XCTAssertEqual(places(run), [])
        XCTAssertEqual(run.report, "No findings.")
        XCTAssertEqual(run.exitCode, 0)
    }

    func testI000AFileThatDoesNotParse() throws {
        XCTAssertEqual(try found(["a.swift": "func a() {\n return (1\n}\n"]), ["a.swift:3:1 I000"])
    }

    func testA003ALocalTypeIsNotAStep() throws {
        let local = "struct L: Filter {}\n"
        XCTAssertEqual(try inBody(local + "p.addFilter(L())"), ["2:13 A003"])
        XCTAssertEqual(try inBody(local + "let step: any Filter = L()\np.addFilter(step)"), ["3:13 A003"])
        XCTAssertEqual(try inBody("struct Q: Predicate {}\np.addValve(Q(),\n A())"), ["2:12 A003"])
        XCTAssertEqual(try inBody(local + "let a = try L(); var b = a\np.addFilter(b)"), ["3:13 A003"])
        XCTAssertEqual(try inBody(local + "p.addFilter(L.init(a: 1))"), ["2:13 A003"])
        XCTAssertEqual(
            try found(["main.swift": "let p = Pipeline()\np.addPipeline(Pipeline())\n"]), ["main.swift:2:15 A005"])
    }

    func testWhatIsNotFollowed() throws {
        let local = "struct L: Filter {}\n"
        XCTAssertEqual(try inBody("do { struct L: Filter {}\n let step = L() }\np.addFilter(step)"), [])
        XCTAssertEqual(try inBody(local + "var step = L(); step = make()\np.addFilter(step)"), [])
        XCTAssertEqual(try inBody(local + "let step = L()\nall.forEach { step in p.addFilter(step) }"), [])
        XCTAssertEqual(try inBody(local + "let step = L()\nfor step in all { p.addFilter(step) }"), [])
        XCTAssertEqual(
            try inBody("p.addFilter(given); p.addFilter(make(1)); p.addFilter(Shop.DiscountFilter(0.1)); addFilter"), [])
        XCTAssertEqual(try inBody(local + "let step = L()\nall.map { (step: Step) in p.addFilter(step) }"), [])
        XCTAssertEqual(try inBody(local + "let step = L()\nif let step { p.addFilter(step) }"), [])
        XCTAssertEqual(try found(["ATests.swift": "func f() { struct L {} }\nfunc g() { p.addFilter(L()) }\n"]), [])
    }

    func testA005APlainPipelineIsNotAStep() throws {
        XCTAssertEqual(try inBody("p.addPipeline(Pipeline())"), ["1:26 A005"])
        XCTAssertEqual(
            try inBody("let inner = Codeupipe.Pipeline()\ninner.addFilter(A())\np.addPipeline(inner)"), ["3:15 A005"])
        XCTAssertEqual(try inBody("p.addPipeline(PipelineOf<Order>())"), ["1:26 A005"])
        XCTAssertEqual(try inBody("p.addPipeline(ShopPipeline()); let named = ShopPipeline()\np.addPipeline(named)"), [])
        let nested =
            "class ShopPipeline: Pipeline {\n func more() {\n  class Helper { init() {\n   addPipeline(Pipeline())\n } }\n }\n}\n"
        XCTAssertEqual(try found(["ShopPipeline.swift": nested]), ["ShopPipeline.swift:4:16 A005"])
    }

    func testI003AFilterOrAPredicateThatReadsState() throws {
        let filter = """
            struct AFilter: AsyncFilter {
             let other: Pipeline; let seen: State?
             func call(_ payload: inout Payload) async { payload.insert("n", other.state.executed) }
             func help() { use(seen, self.seen, order.seen, payload.state) }
             func more(_ payload: Order) { use(payload.state, a.state()) }
            }
            """
        XCTAssertEqual(
            try found(["AFilter.swift": filter]),
            ["AFilter.swift:3:72 I003", "AFilter.swift:4:20 I003", "AFilter.swift:4:31 I003", "AFilter.swift:4:57 I003"])
        let split = """
            struct BFilter: Filter {
             let seen: State
             func call(_ payload: inout Payload) { use(.state, a == .state, [.state]); if case .state = b { p
               .state } }
            }
            extension BFilter { func help() { use(seen) } }
            """
        XCTAssertEqual(try found(["BFilter.swift": split]), ["BFilter.swift:4:5 I003", "BFilter.swift:6:39 I003"])
        XCTAssertEqual(
            try found(["ATap.swift": "struct ATap: Tap {\n func observe(_ payload: Payload) { use(p.state) }\n}\n"]), [])
    }

    func testI005I006I007OnePrimitiveInAFileWithItsName() throws {
        let steps =
            "struct AFilter: Codeupipe.Filter {}\nstruct Seen {}\nextension Seen: TapOf { typealias Carried = Order }\nstruct Plain {}\n"
        XCTAssertEqual(
            try found(["Steps.swift": steps]),
            ["Steps.swift:1:8 I006", "Steps.swift:2:8 I005", "Steps.swift:2:8 I006", "Steps.swift:2:8 I007"])
        let two = "struct A: Filter {}\nstruct B: Filter {}\n"
        XCTAssertEqual(try found(["StepsTests.swift": two, "Tests/ShopTests/Steps.swift": two]), [])
        XCTAssertEqual(try found(["Log.swift": "struct Log: Logging.Filter {}\n"]), [])
    }

    func testI008LogicThatIsNotInAPrimitiveIsAWarning() throws {
        let files = [
            "Shop.swift": """
            func pick(_ a: Int) -> Int { switch a { default: 1 } }
            func plain() -> Int { a ?? (b ? 1 : 2) }
            struct Order {
             func total() { while true {} }
             init() { if a { b } }
             func label() { text(for: a, if: b); func text(for a: Int) {} }
             var c: Int { guard a else { return 1 }; return 2 }
             enum Inner { static func x() { for a in b { c } } }
            }
            extension Order { func more() { repeat {} while a } }
            let x = { if a { b } }()
            let y = 1
            """
        ]
        let run = try lint(files)
        XCTAssertEqual(
            places(run), ["1:6", "4:7", "5:2", "7:6", "8:27", "10:24", "11:5"].map { "Shop.swift:\($0) I008" })
        XCTAssertEqual(run.exitCode, 0)
        XCTAssertTrue(run.report.hasSuffix("\nNo findings. 7 warnings."), run.report)
        XCTAssertEqual(try lint(files, LintRun(strict: true)).exitCode, 1)
        XCTAssertEqual(places(try lint(files, LintRun(disable: ["CUP-I008"]))), [])
    }

    func testAMarkerAllowsAFindingAndOneThatAllowsNothingIsStale() throws {
        let text = """
            func f() {
             p.addPipeline(Pipeline()) // cup: allow-anonymous a test
             // cup: allow-anonymous
             p.addPipeline(Pipeline())
             p.addPipeline( // cup: allow-anonymous
              Pipeline())
             p.addPipeline(Pipeline()) // cup: allow-plain
             let s = "// cup: allow-name"
            }
            """
        let run = try lint(["ShopTests.swift": text])
        XCTAssertEqual(places(run), ["ShopTests.swift:7:16 A005", "ShopTests.swift:7:31 I009"])
        XCTAssertEqual(run.suppressed.count, 3)
        XCTAssertTrue(run.report.hasSuffix("1 finding (3 suppressed). 1 warning."), run.report)
        XCTAssertEqual(run.exitCode, 1)
    }

    func testFilesAreCollectedAndExcluded() throws {
        let bad = "func f() { if a { b } }"
        var files = Dictionary(
            uniqueKeysWithValues: ["a", "b/c", "vendor/x", ".build/x", "Pods/x"].map { ($0 + ".swift", bad) })
        files["notes.txt"] = "((("
        XCTAssertEqual(try found(files), ["a.swift:1:6 I008", "b/c.swift:1:6 I008"])
        XCTAssertEqual(places(try lint(files, LintRun(exclude: ["*/b/*"]))), ["a.swift:1:6 I008"])
        let missing = try LintPipeline().run(LintRun(paths: ["no-such-path"]))
        XCTAssertEqual(missing.exitCode, 2)
        XCTAssertEqual(missing.errorReport, "error: no-such-path: no such file or directory\n")
    }

    func testAFileIsCheckedOnceAndALinkToADirectoryIsNotFollowed() throws {
        let bad = "func f() { if a { b } }"
        _ = try lint(["a/b.swift": bad])
        let link = { try FileManager.default.createSymbolicLink(atPath: self.folder + "/" + $0, withDestinationPath: $1) }
        try link("a/loop", "..")
        try link("a/loop.swift", "..")
        try link("a/c.swift", "b.swift")
        let run = try LintPipeline().run(LintRun(paths: [folder, folder + "/a//./b.swift", folder + "/a/"]))
        XCTAssertEqual(places(run), ["a/b.swift:1:6 I008", "a/c.swift:1:6 I008"])
        XCTAssertEqual(run.errorReport, "")
    }

    func testADirectoryThatCannotBeReadIsAnError() throws {
        _ = try lint(["a/b.swift": ""])
        let set = { try FileManager.default.setAttributes([.posixPermissions: $0], ofItemAtPath: self.folder + "/a") }
        try set(0)
        defer { try? set(0o755) }
        // For root each directory can be read.
        try XCTSkipIf((try? FileManager.default.contentsOfDirectory(atPath: folder + "/a")) != nil)
        let run = try LintPipeline().run(LintRun(paths: [folder]))
        XCTAssertEqual(run.errorReport, "error: \(folder)/a/: cannot be read\n")
        XCTAssertEqual(run.exitCode, 2)
    }

    func testAGlobFollowsFnmatch() {
        let matches = { (path: String, glob: String) -> Bool in
            var run = LintRun(exclude: [glob])
            run.files = [path]
            DropExcludedFilter().call(&run)
            return run.files.isEmpty
        }
        for (path, glob) in [
            ("a/b.swift", "*.swift"), ("abc", "a?c"), ("a1", "a[0-9]"), ("ab", "a[!0-9]"), ("a[", "a["), ("a]", "a[]]"),
            ("a", "[!]b]"), ("ab/ab/c", "*ab*c"), ("a", "a**"),
        ] {
            XCTAssertTrue(matches(path, glob), glob)
        }
        for (path, glob) in [
            ("abc", "ab"), ("ab", "a[0-9]"), ("a1", "a[!0-9]"), ("a", "a?"), ("]", "[!]b]"), ("b", "[z-a]"),
            (String(repeating: "a", count: 200), String(repeating: "*a", count: 60) + "b"),
        ] {
            XCTAssertFalse(matches(path, glob), glob)
        }
    }

    func testTheConfigFileIsReadAndChecked() throws {
        let read = { (text: String) in try LintConfig.read(try self.write("cup.config.json", text)) }
        XCTAssertEqual(
            try read(#"{"other": 1, "lint": {"paths": ["a"], "disable": ["CUP-I008"]}}"#),
            LintConfig(paths: ["a"], disable: ["CUP-I008"]))
        XCTAssertEqual(try read("{}"), LintConfig())
        XCTAssertNil(try LintConfig.read(folder + "/none.json"))
        for (text, message) in [
            (#"{"lint": {"path": []}}"#, "unknown key 'path'"), (#"{"lint": {"paths": [1]}}"#, "must be a list of strings"),
            ("{", "is not valid JSON"),
        ] {
            XCTAssertThrowsError(try read(text)) { XCTAssertTrue("\($0)".contains(message), "\($0)") }
        }
    }
}
