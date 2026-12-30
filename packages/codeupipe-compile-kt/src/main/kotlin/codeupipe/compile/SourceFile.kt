// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Declarations
import codeupipe.syntax.Scanner
import codeupipe.syntax.Source

/** A file of the pipeline: its tokens, and what it declares. */
class SourceFile(val code: Source, home: SourceFile? = null) {
    val scanner = Scanner(code)
    val declarations: Declarations = scanner.file()

    /** The file whose imports and package the names have. An argument of a step is code of the file that makes the step. */
    val home: SourceFile = home ?: this
}
