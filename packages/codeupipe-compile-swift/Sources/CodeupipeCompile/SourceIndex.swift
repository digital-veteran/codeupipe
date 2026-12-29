// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax
import Foundation

/// Finds a declaration of the top level by its name, in all the files.
struct SourceIndex: Sendable {
    let files: [SourceFile]

    /// A function, a type, a constant or an alias of the top level, that code can use.
    struct Unit: Sendable {
        let file: SourceFile
        let all: Range<Int>
        /// A variable, or a value that a run can change.
        let isVariable: Bool
        let isStep: Bool
        let isExtension: Bool
        /// For a type.
        let type: TypeDeclaration?

        init(
            _ file: SourceFile, _ all: Range<Int>, isVariable: Bool = false, isStep: Bool = false,
            type: TypeDeclaration? = nil
        ) {
            self.file = file
            self.all = all
            self.isVariable = isVariable
            self.isStep = isStep
            self.type = type
            isExtension = type?.keyword == "extension"
        }

        var id: String { "\(file.code.path):\(all.lowerBound)" }
    }

    // cup: allow-plain shared by the Filters: it finds a declaration
    func type(_ name: String) throws -> (file: SourceFile, type: TypeDeclaration)? {
        let found = files.flatMap { file in file.file.types.filter { $0.name == name }.map { (file, $0) } }
        if found.count > 1 {
            throw Refusal(found[1].0, found[1].1.nameAt, "`\(name)` is declared two times. Give the files of one pipeline")
        }
        return found.first
    }

    // cup: allow-plain shared by the Filters: it finds a declaration
    func variable(_ name: String) -> (file: SourceFile, variable: Variable)? {
        for file in files { if let found = file.file.variables.first(where: { $0.name == name }) { return (file, found) } }
        return nil
    }

    func functions(_ name: String) -> [(file: SourceFile, function: Function)] {
        files.flatMap { file in file.file.functions.filter { $0.name == name }.map { (file, $0) } }
    }

    /// A type or an extension of the files has a member with the name.
    func declaresMember(_ name: String) -> Bool {
        files.contains { file in (file.file.types + file.file.extensions).contains { $0.members.has(name) } }
    }

    /// The declarations with the name.
    func units(_ name: String) -> [Unit] {
        files.flatMap { file -> [Unit] in
            let members = file.file.members
            let types = members.types.filter { $0.name == name }.map { type in
                Unit(file, type.all, isStep: isStep(file, type), type: type)
            }
            let variables = members.variables.filter { $0.name == name }.map {
                Unit(file, $0.all, isVariable: !$0.isConstant || !$0.accessors.isEmpty || keepsState(file, $0))
            }
            return types + variables + members.functions.filter { $0.name == name }.map { Unit(file, $0.all) }
                + members.aliases.filter { $0.name == name }.map { Unit(file, $0.all) }
        }
    }

    /// The extensions of a type of the files, or those that have a member with a name.
    func extensions(_ matches: (TypeDeclaration) -> Bool) -> [Unit] {
        files.flatMap { file in file.file.extensions.filter(matches).map { Unit(file, $0.all, type: $0) } }
    }

    func isStep(_ file: SourceFile, _ type: TypeDeclaration) -> Bool {
        let parts =
            [(file, type)] + files.flatMap { one in one.file.extensions.filter { $0.name == type.name }.map { (one, $0) } }
        return parts.contains { $0.0.code.role(of: $0.1) != nil }
    }

    /// The value can change between two runs: a lock, an atomic, or an object of a class of the files.
    // cup: allow-plain shared by the Filters: it finds a declaration
    func keepsState(_ file: SourceFile, _ variable: Variable) -> Bool {
        (Array(variable.type) + Array(variable.value)).contains { i in
            let word = file.code.at(i)
            guard word.isWord else { return false }
            let isOurs = files.contains {
                $0.file.types.contains { $0.name == word.text && ["class", "actor"].contains($0.keyword) }
            }
            return isOurs || word.text == "Mutex" || word.text.hasPrefix("Atomic") || word.text.hasPrefix("NS")
                || word.text.hasSuffix("Lock") || word.text.hasPrefix("UnsafeMutable")
        }
    }

    /// The name before "." is a module of the files: "Shop.TOTAL", or Codeupipe.
    // cup: allow-plain shared by the Filters: it finds a declaration
    func isModule(_ file: SourceFile, _ token: Int) -> Bool {
        let code = file.code
        guard code.at(token).isWord, code.at(token + 1).at("."), !code.at(token - 1).at(".", "?.") else { return false }
        return code.at(token).at("Codeupipe") || (isOurs(code.at(token).text) && units(code.at(token).text).isEmpty)
    }

    /// The directory of a file has the name of the module, in capitals or not.
    func isOurs(_ module: String) -> Bool {
        files.contains { $0.code.path.split(separator: "/").dropLast().contains { $0.lowercased() == module.lowercased() } }
    }

    /// The text that a range is: a string, or a constant of the files that is a string.
    // cup: allow-plain shared by the Filters: it follows a constant to its text
    func text(in file: SourceFile, _ range: Range<Int>, _ depth: Int = 0) throws -> String? {
        guard let first = range.first, depth <= 8 else { return nil }
        let code = file.code
        if range.count == 1, let found = CodeupipeCompile.text(of: code.at(first)) { return found }
        if isModule(file, first) { return try text(in: file, first + 2..<range.upperBound, depth + 1) }
        var found: (SourceFile, Variable)?
        if range.count == 1 {
            found = variable(code.at(first).text).map { ($0.file, $0.variable) }
        } else if range.count == 3, code.at(first + 1).at("."), let owner = try type(code.at(first).text) {
            // Keys.total
            found = owner.type.variables.first { $0.name == code.at(first + 2).text && $0.modifiers.contains("static") }
                .map { (owner.file, $0) }
        }
        guard let (there, constant) = found, constant.isConstant, constant.accessors.isEmpty else { return nil }
        return try text(in: there, constant.value, depth + 1)
    }
}

extension Members {
    /// A function or a variable with the name, or a case of an enum.
    func has(_ name: String) -> Bool { functions.contains { $0.name == name } || variables.contains { $0.name == name } }
}
