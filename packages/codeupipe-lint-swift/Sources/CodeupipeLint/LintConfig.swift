// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax
import Foundation

/// The arguments or the config file cannot be used.
public struct UsageError: Error, CustomStringConvertible {
    public let description: String

    public init(_ description: String) { self.description = description }
}

/// The lint section of the file that holds the settings of the project's tools.
public struct LintConfig: Equatable, Sendable {
    public var paths: [String] = []
    public var exclude: [String] = []
    public var disable: [String] = []

    public static let name = "cup.config.json"

    /// Reads the lint section of the file at path, or gives nil when the file is not there. A key of the section that the
    /// linter does not read is an error, so the file cannot hold a setting that does nothing. Other sections of the file are
    /// for other tools.
    // cup: allow-plain the edge of the program: it reads a file before the pipeline runs
    public static func read(_ path: String) throws -> LintConfig? {
        guard FileManager.default.fileExists(atPath: path) else { return nil }
        let root: Value
        do {
            root = try JsonReader.read(try String(contentsOfFile: path, encoding: .utf8))
        } catch let error as JsonError {
            throw UsageError("\(path) is not valid JSON: \(error)")
        }
        guard let all = root.map else { throw UsageError("\(path) must hold a JSON object") }
        guard let section = (all["lint"] ?? [:]).map else { throw UsageError("\(path): lint must be an object") }
        let keys = ["paths", "exclude", "disable"]
        var lists: [String: [String]] = [:]
        for (key, value) in section {
            if !keys.contains(key) {
                throw UsageError("\(path): lint: unknown key '\(key)' (the keys are \(keys.joined(separator: ", ")))")
            }
            let texts = value.list?.compactMap(\.string)
            guard let texts, texts.count == value.list?.count else {
                throw UsageError("\(path): lint.\(key) must be a list of strings")
            }
            lists[key] = texts
        }
        return LintConfig(paths: lists["paths"] ?? [], exclude: lists["exclude"] ?? [], disable: lists["disable"] ?? [])
    }
}
