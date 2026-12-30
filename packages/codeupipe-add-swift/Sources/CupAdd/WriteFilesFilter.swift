// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Foundation

/// Makes the directories and writes the files. A file that exists is kept. When one cannot be written, those that the run
/// wrote are taken away: it writes all of them or none.
///
/// Reads root and components. Writes written and kept, component first.
struct WriteFilesFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        do {
            for component in run.components {
                try write(&run, component.componentPath, component.componentText)
                try write(&run, component.testPath, component.testText)
            }
        } catch {
            for path in run.written { try? FileManager.default.removeItem(atPath: run.path(path)) }
            throw error
        }
    }

    private func write(_ run: inout AddRun, _ path: String, _ text: String) throws {
        let file = run.path(path)
        let directory = (file as NSString).deletingLastPathComponent
        var isDirectory: ObjCBool = false
        if FileManager.default.fileExists(atPath: file, isDirectory: &isDirectory) {
            if isDirectory.boolValue { throw Refusal("Cannot write \(path): it is a directory.") }
            run.kept.append(path)
            return
        }
        do {
            try FileManager.default.createDirectory(atPath: directory, withIntermediateDirectories: true)
        } catch { throw Refusal("Cannot write \(path): its directory cannot be made.") }
        do { try text.write(toFile: file, atomically: true, encoding: .utf8) } catch {
            throw Refusal("Cannot write \(path): the system does not allow it.")
        }
        run.written.append(path)
    }
}
