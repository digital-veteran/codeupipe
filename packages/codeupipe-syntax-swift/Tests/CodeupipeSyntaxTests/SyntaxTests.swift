// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax
import XCTest

final class SyntaxTests: XCTestCase {
    private func words(_ text: String) throws -> [String] {
        try Tokenizer.read("a.swift", text).tokens.dropLast().map(\.text)
    }

    func testTokens() throws {
        XCTAssertEqual(try words("a?.b ?? c! as? D"), ["a", "?.", "b", "??", "c", "!", "as?", "D"])
        XCTAssertEqual(
            try words("1...3 1.5e-3 0x1F 1_000 $0.x"), ["1", "...", "3", "1.5e-3", "0x1F", "1_000", "$0", ".", "x"])
        XCTAssertEqual(try words(#""a \(b["c"]) d" e"#), [#""a "#, #"\("#, "b", "[", #""c""#, "]", ")", #" d""#, "e"])
        XCTAssertEqual(try words(##"#"a \(b) "c" "# d"##), [##"#"a \(b) "c" "#"##, "d"])
        XCTAssertEqual(try words("\"\"\"\n a \"b\"\n \"\"\" c"), ["\"\"\"\n a \"b\"\n \"\"\"", "c"])
        XCTAssertEqual(try words("a / b / c"), ["a", "/", "b", "/", "c"])
        XCTAssertEqual(try words("x = /a\"b/ ; #/c/#"), ["x", "=", "/a\"b/", ";", "#/c/#"])
        XCTAssertEqual(try words("a /* b /* c */ d */ e // f\n g"), ["a", "e", "g"])
        XCTAssertEqual(try words("#if DEBUG\na\n#else\nb\n#endif\nc\n#selector(d)"), ["a", "c", "#selector", "(", "d", ")"])
    }

    func testCommentsHaveTheirPlace() throws {
        let source = try Tokenizer.read("a.swift", "a // one\r\n  // two\r\n\"é\" b")
        XCTAssertEqual(source.comments.map(\.text), ["// one", "// two"])
        XCTAssertEqual(source.comments.map(\.alone), [false, true])
        XCTAssertEqual([source.at(2).line, source.at(2).col], [3, 5])
    }

    func testWhatHasNoEndIsAnError() {
        for (text, line, col) in [
            ("a\n (b", 2, 2), ("a \"b\n\"", 1, 3), ("/* a", 1, 1), ("a )", 1, 3), ("(a]", 1, 3), ("\"\\(a\"", 1, 5),
        ] {
            XCTAssertThrowsError(try Tokenizer.read("a.swift", text), text) {
                let error = $0 as! SyntaxError
                XCTAssertEqual([error.line, error.col], [line, col], "\(text): \(error.message)")
            }
        }
    }

    func testDeclarations() throws {
        let source = try Tokenizer.read(
            "a.swift",
            """
            import Foundation
            @testable import struct Shop.Order
            public let limit: [String: Double] = ["a": 1], other = 2
            @available(macOS 13, *) public struct DiscountFilter<T: Equatable>: Codeupipe.Filter, Sendable where T: Hashable {
                let rate: Double
                private(set) var seen = 0 { didSet { print(seen) } }
                var twice: Double { rate * 2 }
                static let key = "price"
                init(rate: Double = 0.1) { self.rate = rate }
                func call(_ payload: inout Payload) async throws -> [Int]? { nil }
                enum Mode: String { case on, off; func flip() {} }
            }
            extension Double { func cents(of n: Int, _ m: (Int) throws -> Void) -> Double { self } }
            final class PricingPipeline: Pipeline, @unchecked Sendable {
                override init() {
                    super.init()
                }
            }
            func < (a: Order, b: Order) -> Bool { true }
            typealias Prices = [String: Double]
            struct Own: FilterOf { func call(_ a: inout Order) {} }
            print("done")
            """)
        let file = Scanner(source).file()
        XCTAssertEqual(file.imports, ["import Foundation", "@testable import struct Shop.Order"])
        XCTAssertEqual(file.variables.map(\.name), ["limit", "other"])
        XCTAssertEqual(source.code(file.variables[0].type), "[String: Double]")
        XCTAssertEqual(source.code(file.variables[1].value), "2")
        XCTAssertEqual(file.types.map(\.name), ["DiscountFilter", "PricingPipeline", "Own"])
        let filter = file.types[0]
        XCTAssertTrue(filter.isGeneric)
        XCTAssertEqual(filter.supertypes.map(\.name), ["Filter", "Sendable"])
        XCTAssertEqual(filter.variables.map(\.name), ["rate", "seen", "twice", "key"])
        XCTAssertEqual(filter.variables.map(\.isStored), [true, false, false, false])
        XCTAssertEqual(filter.initializers.map { source.code($0.parameters[0].value) }, ["0.1"])
        XCTAssertEqual(file.types[1].supertypes.map { source.code($0.all) }, ["Pipeline", "@unchecked Sendable"])
        let call = filter.functions[0]
        XCTAssertEqual(call.effects, ["async", "throws"])
        XCTAssertEqual(source.code(call.result), "[Int]?")
        XCTAssertEqual(call.parameters.map(\.label), ["_"])
        XCTAssertEqual(source.code(call.parameters[0].type), "inout Payload")
        XCTAssertEqual(filter.types[0].functions.map(\.name), ["flip"])
        XCTAssertEqual(file.extensions[0].functions[0].parameters.map(\.name), ["n", "m"])
        XCTAssertEqual(source.code(file.extensions[0].functions[0].result), "Double")
        XCTAssertEqual(file.functions.map(\.name), ["<"])
        XCTAssertEqual(file.members.aliases.map(\.name), ["Prices"])
        XCTAssertEqual(file.members.other.map(source.code), ["print(\"done\")"])
        XCTAssertEqual(
            file.types.map(source.role),
            [
                Role(name: "Filter", waits: false, ofOwnData: false), Role(name: "Pipeline", waits: false, ofOwnData: false),
                Role(name: "Filter", waits: false, ofOwnData: true),
            ])
    }

    func testAnExpressionEndsWithItsLineUnlessTheCodeGoesOn() throws {
        func first(_ text: String) throws -> String {
            let source = try Tokenizer.read("a.swift", text)
            return source.line(0..<Scanner(source).afterExpression(0, source.tokens.count - 1))
        }
        XCTAssertEqual(try first("a\nb"), "a")
        XCTAssertEqual(try first("a\n  ?? b\nc"), "a ?? b")
        XCTAssertEqual(try first("a +\n b\nc"), "a + b")
        XCTAssertEqual(try first("a\n -b"), "a")
        XCTAssertEqual(try first("a\n - b"), "a - b")
        XCTAssertEqual(try first("a!\nb"), "a!")
        XCTAssertEqual(try first("a\n ? b\n : c\nd"), "a ? b : c")
        XCTAssertEqual(try first("a\n .b { \n c\n }\nd"), "a .b { c }")
        XCTAssertEqual(try first("f(1,\n2), 3"), "f(1, 2)")
    }

    func testJson() throws {
        let text = #"{"a": [1, -2.5e2, true, null], "b": "\u00e9\ud83d\ude00\n\"", "c": {}}"#
        XCTAssertEqual(try JsonReader.read(text), ["a": [1, -250, true, nil], "b": "é😀\n\"", "c": [:]])
        XCTAssertEqual(try JsonReader.read(try JsonReader.read(text).description), try JsonReader.read(text))
        for bad in ["", "[1", "{\"a\" 1}", "nope", "\"a", "[1] 2", "[nan]"] {
            XCTAssertThrowsError(try JsonReader.read(bad), bad)
        }
    }
}
