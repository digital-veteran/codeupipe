// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax
import Foundation

/// A path cannot be read.
struct ReadError: Error, CustomStringConvertible {
    let description: String
}

/// Reads the Swift files under the paths.
///
/// Reads paths. Writes sources.
struct ReadSourcesFilter: FilterOf {
    func call(_ run: inout CompileRun) throws {
        var seen: Set<String> = []
        for path in try run.paths.flatMap(files) where seen.insert(URL(fileURLWithPath: path).standardized.path).inserted {
            guard let text = try? String(contentsOfFile: path, encoding: .utf8) else {
                throw ReadError(description: "\(path): cannot be read")
            }
            do {
                run.sources.append(SourceFile(try Tokenizer.read(path, text)))
            } catch let error as SyntaxError {
                throw Refusal("\(path):\(error.line):\(error.col): \(error.message)")
            }
        }
    }

    private func files(_ path: String) throws -> [String] {
        var isDirectory: ObjCBool = false
        guard FileManager.default.fileExists(atPath: path, isDirectory: &isDirectory) else {
            throw ReadError(description: "\(path): no such file or directory")
        }
        if !isDirectory.boolValue { return [path] }
        return try below(path.hasSuffix("/") ? path : path + "/")
    }

    private static let skipped: Set<String> = [
        "testdata", "vendor", "third_party", "node_modules", "Pods", "Carthage", "DerivedData",
    ]

    /// The files below a directory. A link to a directory is not followed, and the directories that the linter skips are not
    /// read: ".build" can have a copy of a file.
    private func below(_ root: String) throws -> [String] {
        let manager = FileManager.default
        guard let names = try? manager.contentsOfDirectory(atPath: root) else {
            throw ReadError(description: "\(root): cannot be read")
        }
        return try names.sorted().flatMap { name -> [String] in
            let path = root + name
            if (try? manager.attributesOfItem(atPath: path)[.type] as? FileAttributeType) == .typeDirectory {
                let isSkipped = ReadSourcesFilter.skipped.contains(name) || name.hasPrefix(".") || name.hasPrefix("_")
                return isSkipped ? [] : try below(path + "/")
            }
            var isDirectory: ObjCBool = false
            let isThere = manager.fileExists(atPath: path, isDirectory: &isDirectory) && !isDirectory.boolValue
            return name.hasSuffix(".swift") && (isThere || !isDirectory.boolValue) ? [path] : []
        }
    }
}
