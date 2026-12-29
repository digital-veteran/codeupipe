// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Declarations
import codeupipe.syntax.Scanner
import codeupipe.syntax.Source

/** A file of the pipeline: its tokens, and what it declares. */
class SourceFile(val code: Source) {
    val scanner = Scanner(code)
    val declarations: Declarations = scanner.file()
}
