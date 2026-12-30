// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Foundation

/// Gives the Swift files (.swift) under the given paths, in the order of their names.
///
/// It skips the directories testdata, vendor, third_party, node_modules, Pods, Carthage and DerivedData, and each directory
/// whose name starts with "." or "_".
///
/// A link to a directory is not followed, and a file is there once.
///
/// Reads paths. Writes files, and errors for a path that is not there and for a directory that cannot be read.
struct CollectFilesFilter: FilterOf {
    func call(_ run: inout LintRun) {
        for path in run.paths {
            var isDirectory: ObjCBool = false
            if !FileManager.default.fileExists(atPath: path, isDirectory: &isDirectory) {
                run.errors.append("\(path): no such file or directory")
            } else if isDirectory.boolValue {
                let root = path == "." ? "" : path.hasSuffix("/") ? path : path + "/"
                collect(root, &run)
            } else if path.hasSuffix(".swift") {
                run.files.append(path)
            }
        }
        var seen: Set<String> = []
        run.files = run.files.map(plain).filter { seen.insert($0).inserted }
    }

    /// "./a//b.swift" is "a/b.swift".
    private func plain(_ path: String) -> String {
        let parts = path.split(separator: "/").filter { $0 != "." }.joined(separator: "/")
        return path.hasPrefix("/") ? "/" + parts : parts
    }

    /// The files below a directory. The root is "" or ends with "/".
    private func collect(_ root: String, _ run: inout LintRun) {
        let manager = FileManager.default
        guard let names = try? manager.contentsOfDirectory(atPath: root.isEmpty ? "." : root) else {
            run.errors.append("\(root.isEmpty ? "." : root): cannot be read")
            return
        }
        for name in names.sorted() {
            let path = root + name
            let type = try? manager.attributesOfItem(atPath: path)[.type] as? FileAttributeType
            if type == .typeDirectory {
                let isSkipped = CollectFilesFilter.skipped.contains(name) || name.hasPrefix(".") || name.hasPrefix("_")
                if !isSkipped { collect(path + "/", &run) }
            } else if name.hasSuffix(".swift") && !isLinkToDirectory(path) {
                run.files.append(path)
            }
        }
    }

    private func isLinkToDirectory(_ path: String) -> Bool {
        var isDirectory: ObjCBool = false
        return FileManager.default.fileExists(atPath: path, isDirectory: &isDirectory) && isDirectory.boolValue
    }

    private static let skipped: Set<String> = [
        "testdata", "vendor", "third_party", "node_modules", "Pods", "Carthage", "DerivedData",
    ]
}
