// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// A file of the pipeline: its tokens, and what it declares.
struct SourceFile: Sendable {
    let code: Source
    let file: Declarations
    /// The file whose private names the code can use: its own, or that of the pipeline for an argument of a step.
    let home: String
    /// The names that code in the file declares, which hide a module with that name.
    let hiding: Set<String>
    private let conditions: [Condition]

    init(_ code: Source, home: String? = nil) {
        self.code = code
        self.home = home ?? code.path
        file = Scanner(code).file()
        conditions = Condition.all(code)
        hiding = Locals(code).names(0..<code.tokens.count - 1)
    }

    /// Code goes into the module as it is, so the other branch of an "#if" would go by unread.
    // cup: allow-plain shared by the Filters: it reads the shape of the code
    func noConditions(_ range: Range<Int>, strict: Bool = false) throws {
        let (from, to) = (code.at(range.lowerBound).offset, code.at(max(range.upperBound - 1, range.lowerBound)).end)
        for one in conditions where one.from < to && one.to > from {
            if strict || one.hasElse || one.from < from {
                throw Refusal(
                    self, range.lowerBound,
                    strict
                        ? "a pipeline with an #if is not compiled"
                        : "code with an #else, or inside of an #if, is not compiled")
            }
        }
    }

    var scanner: Scanner { Scanner(code) }
}
