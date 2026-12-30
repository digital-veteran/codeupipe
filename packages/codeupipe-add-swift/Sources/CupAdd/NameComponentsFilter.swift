// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Foundation

/// Gives each component its type name, its module and the paths of its two files (conformance/ADD.md, "Names").
///
/// The module is the target of Package.swift that has the directory. With none, it is the name after Sources. The test is in
/// the test target of the module, in the same directories.
///
/// Reads directory, targets and components. Writes typeName, module, componentPath and testPath of each component.
struct NameComponentsFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        let directory = parts(run.directory)
        let (module, inside) = moduleOf(directory, run.targets.filter { !$0.isTest })
        let tests = run.targets.first { $0.isTest && $0.name == module + "Tests" }?.path ?? "Tests/\(module)Tests"
        var seen: [String: String] = [:]
        var files: [String: String] = [:]
        run.components = try run.components.map { given in
            var component = given
            let type = try typeName(given.kind, given.name)
            if let other = seen.updateValue(given.name, forKey: type) {
                throw Refusal("Two components are \(type): \(other) and \(given.name).")
            }
            // HTTPGet and HttpGet are two types, and one file on Windows and on macOS.
            if let other = files.updateValue(given.name, forKey: type.lowercased()) {
                throw Refusal("Two components have the file \(type).swift on some systems: \(other) and \(given.name).")
            }
            component.typeName = type
            component.module = module
            component.componentPath = (directory + ["\(type).swift"]).joined(separator: "/")
            component.testPath = (parts(tests) + inside + ["\(type)Tests.swift"]).joined(separator: "/")
            return component
        }
    }

    /// "./a//b/../c/" is ["a", "c"]. An absolute path keeps its first "/".
    private func parts(_ path: String) -> [String] {
        var out: [String] = path.hasPrefix("/") ? [""] : []
        for part in path.split(separator: "/") where part != "." {
            if part == ".." && !out.isEmpty && out.last != ".." { out.removeLast() } else { out.append(String(part)) }
        }
        return out
    }

    /// The module of a directory, and the directories inside of it.
    private func moduleOf(_ directory: [String], _ targets: [Target]) -> (String, [String]) {
        let found = targets.filter { directory.starts(with: parts($0.path)) }.max {
            parts($0.path).count < parts($1.path).count
        }
        if let found { return (found.name, Array(directory.dropFirst(parts(found.path).count))) }
        if let sources = directory.lastIndex(of: "Sources"), sources + 1 < directory.count {
            return (directory[sources + 1], Array(directory[(sources + 2)...]))
        }
        return (targets.first?.name ?? directory.last ?? "App", [])
    }

    private func typeName(_ kind: String, _ name: String) throws -> String {
        let kinds = ["filter", "predicate", "tap", "hook", "pipeline"]
        if kind == "valve" {
            throw Refusal(
                "A Valve is not a type. Make a Predicate and a Filter, and join them with add_valve(predicate, filter), which is "
                    + "addValve.")
        }
        if ["payload", "state"].contains(kind) {
            throw Refusal("The runtime makes the \(capital(kind)). A user does not write one.")
        }
        if !kinds.contains(kind) {
            throw Refusal("Unknown kind \"\(kind)\". The kinds are: \(kinds.joined(separator: ", ")).")
        }
        let isUsable = { (c: Unicode.Scalar) in
            c.isASCII && (c.properties.isAlphabetic || ("0"..."9").contains(c) || "_-".unicodeScalars.contains(c))
        }
        guard let first = name.unicodeScalars.first, first.isASCII, first.properties.isAlphabetic,
            name.unicodeScalars.allSatisfy(isUsable)
        else {
            throw Refusal(
                "The name \"\(name)\" cannot be used. A name starts with a letter, and has only letters, digits, _ and -.")
        }
        let out = name.split { "_-".contains($0) }.map { capital(String($0)) }.joined()
        if out == capital(kind) {
            throw Refusal(
                "The name \"\(name)\" is only the role, and the runtime has a type \(out). Give the component a name of its own, "
                    + "such as Discount.")
        }
        return out.hasSuffix(capital(kind)) ? out : out + capital(kind)
    }

    private func capital(_ word: String) -> String { word.prefix(1).uppercased() + word.dropFirst() }
}
