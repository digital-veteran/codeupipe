// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import XCTest

final class PayloadTests: XCTestCase {
    func testGetTellsAnAbsentKeyFromANullValue() {
        let payload: Payload = ["a": nil, "b": 2]
        XCTAssertEqual(payload.get("a"), .null)
        XCTAssertTrue(payload.has("a"))
        XCTAssertNil(payload.get("c"))
        XCTAssertFalse(payload.has("c"))
        XCTAssertEqual(payload.get("c", 7), 7)
        XCTAssertEqual(payload.get("a", 7), .null)
        XCTAssertEqual(payload.get("b")?.number, 2)
        XCTAssertNil(payload.get("b")?.string)
    }

    func testAPayloadKeepsTheTypesOfSwift() {
        var payload = Payload()
        payload.insert("int", [1, 2].count)
        payload.insert("text", String("a"))
        payload.insert("list", [1.5, 2])
        payload.insert("map", ["a": [true]])
        payload.insert("mixed", [1, "a", nil, ["b": false]])
        payload.insert("none", Int?.none)
        payload.insert("null", nil)
        XCTAssertEqual(
            Value(payload.toDict()).description,
            #"{"int": 2, "list": [1.5, 2], "map": {"a": [true]}, "mixed": [1, "a", null, {"b": false}], "none": null, "null": null, "text": "a"}"#
        )
    }

    func testAWriteChangesOneCopy() {
        var payload = Payload(["a": 1])
        let before = payload.copy()
        payload.insert("a", 2)
        payload.merge(["b": 3])
        payload.remove("c")
        payload.withTrace("t-1")
        XCTAssertEqual(before.toDict(), ["a": 1])
        XCTAssertEqual(payload.toDict(), ["a": 2, "b": 3])
        XCTAssertEqual(payload.copy().traceId, "t-1")
        XCTAssertEqual(before.traceId, "")
    }

    func testAKeyPredicateKnowsEachType() {
        let payload: Payload = ["null": nil, "bool": true, "number": 1, "string": "1", "list": [], "map": [:]]
        for type in KeyType.allCases where type != .any {
            for key in payload.toDict().keys {
                XCTAssertEqual(KeyPredicate(key, type).test(payload), key == "\(type)", "\(key) \(type)")
            }
            XCTAssertFalse(KeyPredicate("absent", type).test(payload))
        }
        XCTAssertTrue(KeyPredicate("null").test(payload))
        XCTAssertFalse(KeyPredicate("absent").test(payload))
    }
}
