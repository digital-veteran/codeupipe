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
        for path in try run.paths.flatMap(files) where seen.insert(path).inserted {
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
        let root = path.hasSuffix("/") ? path : path + "/"
        return try FileManager.default.subpathsOfDirectory(atPath: path).filter { $0.hasSuffix(".swift") }.sorted().map {
            root + $0
        }
    }
}
