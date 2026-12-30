// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// A file with private names that other files have too.

private func label(_ count: Int) -> Int { count }

func shown(_ count: Int) -> String { "\(label(count)) in all" }

private func max(_ one: Int, _ other: Int) -> String { "not this one" }

func nothing() -> String { max(1, 2) }

enum Mode: String {
    case on = "1"
    case off = "0", half = "0.5"
}

let first = 1, second = 2
