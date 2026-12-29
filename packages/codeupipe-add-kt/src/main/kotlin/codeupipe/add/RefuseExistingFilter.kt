// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf
import java.io.File

/**
 * Refuses, with exit code 1, when one of the files exists: a file is never overwritten.
 *
 * Reads root and components.
 */
class RefuseExistingFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        val found = payload.components.flatMap { listOf(it.componentPath, it.testPath) }
            .filter { File(payload.root).resolve(it).exists() }
        if (found.isNotEmpty()) throw Refusal(found.joinToString("\n") { "$it exists" }, exitCode = 1)
    }
}
