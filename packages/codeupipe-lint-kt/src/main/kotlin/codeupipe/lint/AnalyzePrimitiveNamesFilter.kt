// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf
import java.io.File

/**
 * Finds a primitive whose class name or file name does not fit: CUP-I006, I007. A file of tests is not checked.
 *
 * CUP-I007: the class name ends with its role, such as Filter. CUP-I006: the file name is the class name, then ".kt".
 *
 * Reads sources. Writes findings.
 */
class AnalyzePrimitiveNamesFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        for (source in payload.sources.filter { !it.isTest }) {
            val file = File(source.code.path)
            for (primitive in source.primitives) {
                val name = primitive.type.name
                val wanted = if (name.endsWith(primitive.role)) name else name + primitive.role
                if (wanted != name) {
                    val what = "${primitive.role} `$name` does not say what it is. Name it `$wanted`"
                    payload.findings += Rule.I007.finding(source.code, primitive.type.nameAt, what)
                }
                if (file.nameWithoutExtension != wanted) {
                    val what = "`$wanted` is in `${file.name}`. Put it in `$wanted.kt`"
                    payload.findings += Rule.I006.finding(source.code, primitive.type.nameAt, what)
                }
            }
        }
    }
}
