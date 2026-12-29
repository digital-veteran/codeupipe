// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// A file of the pipeline: its tokens, and what it declares.
struct SourceFile: Sendable {
    let code: Source
    let file: Declarations

    init(_ code: Source) {
        self.code = code
        file = Scanner(code).file()
    }

    var scanner: Scanner { Scanner(code) }
}
