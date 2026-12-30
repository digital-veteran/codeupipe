package codeupipe.add

/**
 * The command cannot do what it was asked, and writes nothing. exitCode is 1 when a file exists, and 2 when the arguments
 * cannot be used (conformance/ADD.md).
 */
class Refusal(message: String, val exitCode: Int = 2) : Exception(message)
