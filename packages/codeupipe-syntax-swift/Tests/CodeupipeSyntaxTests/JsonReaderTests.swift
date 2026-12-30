// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax
import XCTest

final class JsonReaderTests: XCTestCase {
    func testJson() throws {
        let text = #"{"a": [1, -2.5e2, true, null], "b": "\u00e9\ud83d\ude00\n\"", "c": {}}"#
        XCTAssertEqual(try JsonReader.read(text), ["a": [1, -250, true, nil], "b": "é😀\n\"", "c": [:]])
        XCTAssertEqual(try JsonReader.read(try JsonReader.read(text).description), try JsonReader.read(text))
        XCTAssertEqual(try JsonReader.read(#""\ud83dA \ud83d\u0041 \udc00""#), "\u{FFFD}A \u{FFFD}A \u{FFFD}")
        let deep = String(repeating: "[", count: 2_000)
        for bad in ["", "[1", "{\"a\" 1}", "nope", "\"a", "[1] 2", "[nan]", "0x10", #""\u+123""#, deep] {
            XCTAssertThrowsError(try JsonReader.read(bad), bad)
        }
    }
}
