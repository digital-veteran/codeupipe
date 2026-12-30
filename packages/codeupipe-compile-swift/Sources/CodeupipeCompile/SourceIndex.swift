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
    func type(_ name: String, from: SourceFile?) throws -> (file: SourceFile, type: TypeDeclaration)? {
        let found = files.flatMap { file in
            file.file.types.filter { $0.name == name && isVisible(file, $0.modifiers, from) }.map { (file, $0) }
        }
        if found.count > 1 {
            throw Refusal(found[1].0, found[1].1.nameAt, "`\(name)` is declared two times. Give the files of one pipeline")
        }
        return found.first
    }

    /// A private declaration is seen in its own file only. With no file, each is seen.
    // cup: allow-plain shared by the Filters: it finds a declaration
    private func isVisible(_ file: SourceFile, _ modifiers: [String], _ from: SourceFile?) -> Bool {
        guard let from, file.code.path != from.home else { return true }
        return !modifiers.contains("private") && !modifiers.contains("fileprivate")
    }

    func variable(_ name: String, from: SourceFile) -> (file: SourceFile, variable: Variable)? {
        let found = files.flatMap { file in
            file.file.variables.filter { $0.name == name && isVisible(file, $0.modifiers, from) }.map { (file, $0) }
        }
        return found.count == 1 ? found[0] : nil
    }

    func functions(_ name: String, from: SourceFile) -> [(file: SourceFile, function: Function)] {
        files.flatMap { file in
            file.file.functions.filter { $0.name == name && isVisible(file, $0.modifiers, from) }.map { (file, $0) }
        }
    }

    /// A type or an extension of the files has a member with the name.
    func declaresMember(_ name: String) -> Bool {
        files.contains { file in (file.file.types + file.file.extensions).contains { $0.members.has(name) } }
    }

    /// The declarations with the name, that code of a file can use.
    func units(_ name: String, from: SourceFile) -> [Unit] {
        files.flatMap { file -> [Unit] in
            let members = file.file.members
            let types = members.types.filter { $0.name == name && isVisible(file, $0.modifiers, from) }.map { type in
                Unit(file, type.all, isStep: isStep(file, type), type: type)
            }
            let variables = members.variables.filter { $0.name == name && isVisible(file, $0.modifiers, from) }.map {
                Unit(file, $0.all, isVariable: !$0.isConstant || !$0.accessors.isEmpty || keepsState(file, $0))
            }
            let functions = members.functions.filter { $0.name == name && isVisible(file, $0.modifiers, from) }
            let aliases = members.aliases.filter { alias in
                let modifiers = alias.all.prefix(4).map { file.code.at($0).text }
                return alias.name == name && isVisible(file, modifiers, from)
            }
            return types + variables + functions.map { Unit(file, $0.all) } + aliases.map { Unit(file, $0.all) }
        }
    }

    /// The extensions of a type of the files.
    // cup: allow-plain shared by the Filters: it finds a declaration
    func extensions(of name: String, from: SourceFile) -> [Unit] {
        files.flatMap { file -> [Unit] in
            let isOther = file.code.path != from.code.path
            // The file has a private type of its own with the name.
            if isOther && file.file.types.contains(where: { $0.name == name && !isVisible(file, $0.modifiers, from) }) {
                return []
            }
            return file.file.extensions.filter { $0.name == name }.map { Unit(file, $0.all, type: $0) }
        }
    }

    /// The extensions that have a member with a name, that code of a file can use.
    func extensions(with member: String, from: SourceFile) -> [Unit] {
        files.flatMap { file in
            file.file.extensions.filter { one in
                let all =
                    one.functions.filter { $0.name == member }.map(\.modifiers)
                    + one.variables.filter { $0.name == member }.map(\.modifiers)
                return isVisible(file, one.modifiers, from) && all.contains { isVisible(file, $0, from) }
            }.map { Unit(file, $0.all, type: $0) }
        }
    }

    func isStep(_ file: SourceFile, _ type: TypeDeclaration) -> Bool {
        let parts = [(file, type)] + extensions(of: type.name, from: file).map { ($0.file, $0.type!) }
        return parts.contains { $0.0.code.role(of: $0.1) != nil }
    }

    /// An operator that the files declare outside of a type of their own.
    // cup: allow-plain shared by the Filters: it finds a declaration
    func declaresOperator(_ text: String) -> Bool {
        files.contains { file in
            let extended = file.file.extensions.filter { one in
                !files.contains { $0.file.types.contains { $0.name == one.name } }
            }
            return (file.file.functions + extended.flatMap(\.functions)).contains { function in
                guard file.code.at(function.nameAt).kind == .symbol else { return false }
                let end = (function.nameAt..<function.all.upperBound).first {
                    file.code.at($0).at("(", "<") && $0 > function.nameAt
                }
                return file.code.code(function.nameAt..<(end ?? function.nameAt + 1)) == text
            }
        }
    }

    /// The value can change between two runs: a lock, an atomic, or what has an object of a class of the files in it.
    func keepsState(_ file: SourceFile, _ variable: Variable, in type: TypeDeclaration? = nil) -> Bool {
        var seen: Set<String> = []
        return isShared(file, Array(variable.type) + Array(variable.value), type, &seen)
    }

    // cup: allow-plain shared by the Filters: it finds a declaration
    private func isShared(_ file: SourceFile, _ tokens: [Int], _ type: TypeDeclaration?, _ seen: inout Set<String>) -> Bool {
        for i in tokens where file.code.at(i).isWord {
            let word = file.code.at(i).text
            let isLibrary =
                word == "Mutex" || word.hasPrefix("Atomic") || word.hasPrefix("NS") || word.hasSuffix("Lock")
                || word.hasPrefix("UnsafeMutable")
            if isLibrary { return true }
            if !seen.insert("\(file.code.path):\(word)").inserted { continue }
            let types = (type?.types ?? []).map { (file, $0) } + files.flatMap { one in one.file.types.map { (one, $0) } }
            for (there, found) in types where found.name == word {
                if ["class", "actor"].contains(found.keyword) { return true }
                let stored = found.variables.filter(\.isStored).flatMap { Array($0.type) + Array($0.value) }
                if isShared(there, stored + found.members.other.flatMap { Array($0) }, found, &seen) { return true }
            }
            // "make()", and "Factory.make()".
            let made = types.map { ($0.0, $0.1.functions) } + files.map { ($0, $0.file.functions) }
            for (there, functions) in made {
                for one in functions where one.name == word && isShared(there, Array(one.result), nil, &seen) { return true }
            }
            if let (there, found) = variable(word, from: file) {
                if !found.isConstant || isShared(there, Array(found.type) + Array(found.value), nil, &seen) { return true }
            }
        }
        return false
    }

    /// A static variable of a type, also of a type in it.
    func staticState(_ file: SourceFile, _ type: TypeDeclaration) -> Variable? {
        let own = type.variables.first { one in
            one.modifiers.contains("static") && one.accessors.isEmpty && (!one.isConstant || keepsState(file, one, in: type))
        }
        return own ?? type.types.lazy.compactMap { staticState(file, $0) }.first
    }

    /// The name before "." is a module of the files: "Shop.TOTAL", or Codeupipe.
    // cup: allow-plain shared by the Filters: it finds a declaration
    func isModule(_ file: SourceFile, _ token: Int) -> Bool {
        let code = file.code
        guard code.at(token).isWord, code.at(token + 1).at("."), !code.at(token - 1).at(".", "?.") else { return false }
        let name = code.at(token).text
        return name == "Codeupipe" || (isOurs(name) && !file.hiding.contains(name) && units(name, from: file).isEmpty)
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
            found = variable(code.at(first).text, from: file).map { ($0.file, $0.variable) }
        } else if range.count == 3, code.at(first + 1).at("."), let owner = try type(code.at(first).text, from: file) {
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
