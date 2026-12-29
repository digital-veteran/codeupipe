// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

/** The compiler cannot keep the output the same, so it writes nothing. The text names the place. */
class Refusal(message: String) : Exception(message) {
    constructor(file: SourceFile, token: Int, message: String) :
        this("${file.code.path}:${file.code.at(token).line}:${file.code.at(token).col}: $message")
}
