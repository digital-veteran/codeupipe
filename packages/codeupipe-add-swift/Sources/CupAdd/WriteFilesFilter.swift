// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Foundation

/// Makes the directories and writes the files. A file that exists is kept.
///
/// Reads root and components. Writes written and kept, component first.
struct WriteFilesFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        for component in run.components {
            try write(&run, component.componentPath, component.componentText)
            try write(&run, component.testPath, component.testText)
        }
    }

    private func write(_ run: inout AddRun, _ path: String, _ text: String) throws {
        let file = run.path(path)
        if FileManager.default.fileExists(atPath: file) {
            run.kept.append(path)
            return
        }
        do {
            try FileManager.default.createDirectory(
                atPath: (file as NSString).deletingLastPathComponent, withIntermediateDirectories: true)
            try text.write(toFile: file, atomically: true, encoding: .utf8)
        } catch {
            throw Refusal("Cannot write \(path): \(error.localizedDescription)")
        }
        run.written.append(path)
    }
}
