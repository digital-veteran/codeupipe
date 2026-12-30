// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf
import java.io.File
import java.io.IOException
import java.nio.file.FileAlreadyExistsException
import java.nio.file.Files

/**
 * Makes the directories and writes the files. A file that exists is kept. When one cannot be written, those that the run
 * wrote are taken away: it writes all of them or none.
 *
 * Reads root and components. Writes written and kept, component first.
 */
class WriteFilesFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        try {
            for (component in payload.components) {
                write(payload, component.componentPath, component.componentText)
                write(payload, component.testPath, component.testText)
            }
        } catch (refusal: Refusal) {
            for (path in payload.written) File(payload.root).resolve(path).delete()
            throw refusal
        }
    }

    private fun write(run: AddRun, path: String, text: String) {
        val file = File(run.root).resolve(path)
        if (file.isDirectory) throw Refusal("Cannot write $path: it is a directory.")
        if (file.exists()) {
            run.kept += path
            return
        }
        try {
            Files.createDirectories(file.absoluteFile.parentFile.toPath())
            file.createNewFile()
            run.written += path
            file.writeText(text)
        } catch (error: FileAlreadyExistsException) {
            throw Refusal("Cannot write $path: ${error.file} is not a directory.")
        } catch (error: IOException) {
            throw Refusal("Cannot write $path: ${error.message}")
        }
    }
}
