// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

/** A comment "cup: allow-...". It allows a finding on its line, or on the line below when it is alone. */
class Marker(val line: Int, val col: Int, val kind: String, val alone: Boolean)
