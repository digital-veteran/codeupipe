// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax

/// Finds a Filter or a Predicate that reads the State of a pipeline: CUP-I003.
///
/// In each method of a Filter or a Predicate, it flags each `.state`, on any object but the payload, and each use of a
/// property of the type whose type is State. A Tap and a Hook are not checked.
///
/// Reads sources. Writes findings.
struct AnalyzeStateReadsFilter: FilterOf {
    func call(_ run: inout LintRun) {
        for source in run.sources {
            for (step, method, body) in source.stepMethods(["Filter", "Predicate"]) {
                // An extension can use a property of the type.
                let own = source.parts.filter { $0.type.name == step.type.name }.flatMap(\.type.variables)
                for at in body where isRead(source.code, own, method, at) {
                    let read = (source.code.at(at).at("state") ? "." : "") + source.code.at(at).text
                    let what =
                        "\(step.role) `\(step.type.name)` reads the State of a pipeline in `\(method.name)`: `\(read)`"
                    run.findings.append(Rule.I003.finding(source.code, at, what))
                }
            }
        }
    }

    private func isRead(_ code: Source, _ own: [Variable], _ method: Function, _ at: Int) -> Bool {
        let isMember = code.at(at - 1).at(".", "?.")
        if code.at(at).at("state") && isMember {
            // ".state" with nothing before it is a case of an enum.
            if code.at(at - 2).kind == .symbol && !code.at(at - 2).at(")", "]", "}", "?", "!", ">") { return false }
            if code.at(at - 2).isWord && code.hasSpaceBefore(at - 1) && !code.startsLine(at - 1) { return false }
            return !code.at(at + 1).at("(") && !code.at(at - 2).at(method.parameters.last?.name ?? "")
        }
        guard code.at(at).isWord, !isMember || code.at(at - 2).at("self") else { return false }
        return own.contains {
            $0.name == code.at(at).text
                && ["State", "State?", "Codeupipe.State", "Codeupipe.State?"].contains(code.code($0.type))
        }
    }
}
