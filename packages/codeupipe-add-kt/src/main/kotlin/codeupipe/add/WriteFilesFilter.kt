// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf
import java.io.File
import java.io.IOException

/**
 * Makes the directories and writes the files. A file that exists is kept.
 *
 * Reads root and components. Writes written and kept, component first.
 */
class WriteFilesFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        for (component in payload.components) {
            write(payload, component.componentPath, component.componentText)
            write(payload, component.testPath, component.testText)
        }
    }

    private fun write(run: AddRun, path: String, text: String) {
        val file = File(run.root).resolve(path)
        if (file.exists()) {
            run.kept += path
            return
        }
        try {
            file.absoluteFile.parentFile.mkdirs()
            file.writeText(text)
        } catch (error: IOException) {
            throw Refusal("Cannot write $path: ${error.message}")
        }
        run.written += path
    }
}
