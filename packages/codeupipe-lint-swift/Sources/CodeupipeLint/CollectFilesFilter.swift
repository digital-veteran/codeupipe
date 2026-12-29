// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Foundation

/// Gives the Swift files (.swift) under the given paths, in the order of their names.
///
/// It skips the directories testdata, vendor, third_party, node_modules, Pods, Carthage and DerivedData, and each directory
/// whose name starts with "." or "_".
///
/// Reads paths. Writes files, and errors for a path that is not there.
struct CollectFilesFilter: FilterOf {
    func call(_ run: inout LintRun) {
        for path in run.paths {
            var isDirectory: ObjCBool = false
            if !FileManager.default.fileExists(atPath: path, isDirectory: &isDirectory) {
                run.errors.append("\(path): no such file or directory")
            } else if isDirectory.boolValue {
                let root = path == "." ? "" : path.hasSuffix("/") ? path : path + "/"
                run.files += files(path).map { root + $0 }
            } else if path.hasSuffix(".swift") {
                run.files.append(path)
            }
        }
    }

    private func files(_ directory: String) -> [String] {
        guard let all = FileManager.default.enumerator(atPath: directory) else { return [] }
        var found: [String] = []
        while let path = all.nextObject() as? String {
            let name = (path as NSString).lastPathComponent
            let isSkipped = CollectFilesFilter.skipped.contains(name) || name.hasPrefix(".") || name.hasPrefix("_")
            if all.fileAttributes?[.type] as? FileAttributeType == .typeDirectory {
                if isSkipped { all.skipDescendants() }
            } else if name.hasSuffix(".swift") {
                found.append(path)
            }
        }
        return found.sorted()
    }

    private static let skipped: Set<String> = [
        "testdata", "vendor", "third_party", "node_modules", "Pods", "Carthage", "DerivedData",
    ]
}
