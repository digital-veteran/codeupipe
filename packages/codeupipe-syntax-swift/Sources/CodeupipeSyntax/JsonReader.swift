// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// JSON that cannot be read. The message has the place.
public struct JsonError: Error, CustomStringConvertible {
    public let description: String
}

/// Reads JSON as a Value. The JSONSerialization of Foundation gives a number for `true` on Linux.
public struct JsonReader {
    private let text: [UInt8]
    private var at = 0

    public static func read(_ text: String) throws -> Value {
        var reader = JsonReader(text: Array(text.utf8))
        let value = try reader.value(0)
        reader.space()
        if reader.at < reader.text.count { throw reader.fail("text after the value") }
        return value
    }

    private init(text: [UInt8]) { self.text = text }

    private func fail(_ message: String) -> JsonError {
        let line = text.prefix(at).filter { $0 == UInt8(ascii: "\n") }.count + 1
        return JsonError(description: "line \(line): \(message)")
    }

    private var next: UInt8? { at < text.count ? text[at] : nil }

    private mutating func space() {
        while let c = next, c == 32 || c == 10 || c == 13 || c == 9 { at += 1 }
    }

    private mutating func take(_ wanted: Unicode.Scalar) -> Bool {
        space()
        guard next == UInt8(ascii: wanted) else { return false }
        at += 1
        return true
    }

    private mutating func value(_ depth: Int) throws -> Value {
        if depth > 500 { throw fail("too many brackets") }
        if take("{") {
            var items: [String: Value] = [:]
            if take("}") { return .map(items) }
            repeat {
                space()
                let key = try string()
                if !take(":") { throw fail("a ':' is missing") }
                items[key] = try value(depth + 1)
            } while take(",")
            if !take("}") { throw fail("a '}' is missing") }
            return .map(items)
        }
        if take("[") {
            var items: [Value] = []
            if take("]") { return .list(items) }
            repeat { items.append(try value(depth + 1)) } while take(",")
            if !take("]") { throw fail("a ']' is missing") }
            return .list(items)
        }
        if next == UInt8(ascii: "\"") { return .string(try string()) }
        let start = at
        while let c = next, !Set("{}[]:,\" \n\r\t".utf8).contains(c) { at += 1 }
        let word = String(decoding: text[start..<at], as: UTF8.self)
        switch word {
        case "true": return true
        case "false": return false
        case "null": return .null
        default:
            // Double reads more than JSON has, such as "0x10".
            let isNumber = word.utf8.allSatisfy { (48...57).contains($0) || "+-.eE".utf8.contains($0) }
            guard let c = word.utf8.first, c == 45 || (48...57).contains(c), isNumber, let number = Double(word),
                number.isFinite
            else {
                throw fail(word.isEmpty ? "a value is missing" : "'\(word)' is not a value")
            }
            return .number(number)
        }
    }

    private mutating func string() throws -> String {
        guard next == UInt8(ascii: "\"") else { throw fail("a string is missing") }
        at += 1
        var out: [UInt8] = []
        while let c = next, c != UInt8(ascii: "\"") {
            at += 1
            if c != UInt8(ascii: "\\") {
                out.append(c)
                continue
            }
            guard let escaped = next else { break }
            at += 1
            switch escaped {
            case UInt8(ascii: "n"): out.append(10)
            case UInt8(ascii: "t"): out.append(9)
            case UInt8(ascii: "r"): out.append(13)
            case UInt8(ascii: "b"): out.append(8)
            case UInt8(ascii: "f"): out.append(12)
            case UInt8(ascii: "u"): out += Array(String(try scalar()).utf8)
            case UInt8(ascii: "\""), UInt8(ascii: "\\"), UInt8(ascii: "/"): out.append(escaped)
            default: throw fail("an escape that JSON does not have")
            }
        }
        if next == nil { throw fail("a string is not closed") }
        at += 1
        return String(decoding: out, as: UTF8.self)
    }

    private mutating func unit() throws -> UInt32 {
        guard at + 4 <= text.count, text[at] != UInt8(ascii: "+"),
            let found = UInt32(String(decoding: text[at..<at + 4], as: UTF8.self), radix: 16)
        else {
            throw fail("four digits are missing after \\u")
        }
        at += 4
        return found
    }

    /// A character after "\u". One outside of the first plane is two units.
    private mutating func scalar() throws -> Character {
        var code = try unit()
        if (0xD800..<0xDC00).contains(code), at + 1 < text.count, text[at] == UInt8(ascii: "\\"),
            text[at + 1] == UInt8(ascii: "u")
        {
            let start = at
            at += 2
            let low = try unit()
            // The second unit can be a character of its own. The first is then half of nothing.
            if (0xDC00..<0xE000).contains(low) {
                code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00)
            } else {
                at = start
            }
        }
        return Character(Unicode.Scalar(code) ?? "\u{FFFD}")
    }
}
