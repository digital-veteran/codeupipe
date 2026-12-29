// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// The text of a string that has no value in it, or nil for another token.
// cup: allow-plain shared by the Filters: it reads a string of Swift
func text(of token: Token) -> String? {
    // "#..#" and """ are read by the compiler of Swift only.
    guard token.kind == .string, !token.text.hasPrefix("#"), !token.text.hasPrefix("\"\"\"") else { return nil }
    var out = String.UnicodeScalarView()
    var left = Array(token.text.unicodeScalars)[1..<(token.text.unicodeScalars.count - 1)]
    let escapes: [Unicode.Scalar: Unicode.Scalar] = [
        "n": "\n", "t": "\t", "r": "\r", "0": "\0", "\"": "\"", "'": "'", "\\": "\\",
    ]
    while let c = left.popFirst() {
        if c != "\\" {
            out.append(c)
            continue
        }
        guard let escaped = left.popFirst() else { return nil }
        if let one = escapes[escaped] {
            out.append(one)
            continue
        }
        // \u{1F600}
        guard escaped == "u", left.popFirst() == "{", let end = left.firstIndex(of: "}") else { return nil }
        guard let code = UInt32(String(String.UnicodeScalarView(left[..<end])), radix: 16), let scalar = Unicode.Scalar(code)
        else { return nil }
        out.append(scalar)
        left = left[(end + 1)...]
    }
    return String(out)
}

/// A text as a string of Swift.
// cup: allow-plain shared by the Filters: it writes a string of Swift
func literal(of text: String) -> String {
    let out = text.unicodeScalars.map { c -> String in
        switch c {
        case "\"", "\\": "\\\(c)"
        case "\n": "\\n"
        case " "..."~": String(c)
        default: "\\u{\(String(c.value, radix: 16))}"
        }
    }
    return "\"\(out.joined())\""
}
