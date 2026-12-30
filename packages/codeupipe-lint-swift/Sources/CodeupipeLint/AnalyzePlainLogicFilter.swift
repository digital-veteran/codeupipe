// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax

/// Finds logic that is not in a primitive: CUP-I008, a warning.
///
/// Logic is an if, a guard, a switch, a for, a while or a repeat. Logic in a closure counts for the function around it.
/// "? :", "??", "&&" and "||" are not logic.
///
/// Flagged, once each: a function, a method or an init of a type that is not a primitive, and the first property of a file or
/// of such a type whose value or accessors have logic. Not flagged: the code of a primitive, code with no logic, the
/// statements of a `main.swift`, and a file of tests.
///
/// Reads sources. Writes findings.
struct AnalyzePlainLogicFilter: FilterOf {
    func call(_ run: inout LintRun) {
        for source in run.sources where !source.isTest {
            let code = source.code
            for function in source.file.functions where hasLogic(code, function.body) {
                let what = "Function `\(function.name)` has logic that is not in a primitive"
                run.findings.append(Rule.I008.finding(code, function.nameAt, what))
            }
            if let property = source.file.variables.first(where: { hasLogic(code, $0) }) {
                let what = "Property `\(property.name)` has logic that is not in a primitive"
                run.findings.append(Rule.I008.finding(code, property.nameAt, what))
            }
            for (type, role) in source.parts where role == nil { run.findings += check(code, type) }
        }
    }

    private func check(_ code: Source, _ type: TypeDeclaration) -> [Finding] {
        let flag = { (at: Int, what: String) in
            Rule.I008.finding(code, at, "\(what) has logic, and `\(type.name)` is not a primitive")
        }
        var found = (type.functions + type.initializers).filter { hasLogic(code, $0.body) }.map {
            flag($0.nameAt, "Method `\(type.name).\($0.name)`")
        }
        if let property = type.variables.first(where: { hasLogic(code, $0) }) {
            found.append(flag(property.nameAt, "Property `\(type.name).\(property.name)`"))
        }
        return found + type.types.filter { code.role(of: $0) == nil }.flatMap { check(code, $0) }
    }

    private func hasLogic(_ code: Source, _ variable: Variable) -> Bool {
        hasLogic(code, variable.value) || hasLogic(code, variable.accessors)
    }

    private func hasLogic(_ code: Source, _ range: Range<Int>?) -> Bool {
        // "text(for: x)" and "func text(for x: Int)" have a label.
        (range ?? 0..<0).contains {
            code.at($0).at("if", "guard", "switch", "for", "while", "repeat") && !code.at($0 - 1).at(".", "(", ",")
                && !code.at($0 + 1).at(":")
        }
    }
}
