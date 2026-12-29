// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax
import Foundation

/// Finds the targets in the text of Package.swift. It does not run it: a target whose name is not a plain string is not found.
///
/// Reads root. Writes targets, and directory when none was given.
struct ReadManifestFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        if let text = try? String(contentsOfFile: run.path("Package.swift"), encoding: .utf8) {
            do { run.targets = targets(try Tokenizer.read("Package.swift", text)) } catch let error as SyntaxError {
                throw Refusal("Package.swift, line \(error.line) cannot be read: \(error.message).")
            }
        }
        if !run.directory.isEmpty { return }
        guard let first = run.targets.first(where: { !$0.isTest }) else {
            throw Refusal(
                "There is no target in a Package.swift here, so give the directory: codeupipe add filter Discount Sources/Shop"
            )
        }
        run.directory = first.path
    }

    private func targets(_ code: Source) -> [Target] {
        code.tokens.indices.compactMap { i in
            guard code.at(i).at("target", "executableTarget", "testTarget", "macro"), code.at(i - 1).at("."),
                code.at(i + 1).at("(")
            else { return nil }
            let given = Scanner(code).split(i + 2..<code.pair(i + 1))
            let text = { (label: String) -> String? in
                given.first {
                    code.at($0.lowerBound).at(label) && $0.count == 3 && code.at($0.lowerBound + 2).kind == .string
                }
                .map { code.at($0.lowerBound + 2).text.trimmingCharacters(in: ["\""]) }
            }
            // ".target(name:)" in a list of dependencies has no more than a name and a condition.
            let isDependency = code.enclosing(i, 0..<code.tokens.count).map { code.at($0 - 2).at("dependencies") } ?? false
            guard let name = text("name"), !isDependency else { return nil }
            let isTest = code.at(i).at("testTarget")
            return Target(name: name, isTest: isTest, path: text("path") ?? "\(isTest ? "Tests" : "Sources")/\(name)")
        }
    }
}
