// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax

/// Finds the steps that are not named types at the top level of a file: CUP-A003, A005.
///
/// A step is the argument of addFilter, addTap or addPipeline, on any object. The two arguments of addValve are steps too. A
/// name is followed to the value that the same function gave it before the call. A parameter, a property, and the result of
/// another call are not followed.
///
/// Reads sources. Writes findings.
struct AnalyzeStepsFilter: FilterOf {
    /// The code of one function, and the types that it declares.
    private struct Body {
        let code: Source
        let range: Range<Int>
        let local: [TypeDeclaration]
    }

    private struct Verdict {
        let rule: Rule
        let subject: String
        let problem: String
        let at: Int
    }

    func call(_ run: inout LintRun) {
        for source in run.sources { run.findings += check(source.code, source.file.members) }
    }

    private func check(_ code: Source, _ members: Members) -> [Finding] {
        let bodies = (members.functions + members.initializers).compactMap(\.body)
        let ranges = bodies + members.variables.flatMap { [$0.value, $0.accessors] } + members.other
        return ranges.flatMap { check(code, $0) } + (members.types + members.extensions).flatMap { check(code, $0.members) }
    }

    private func check(_ code: Source, _ range: Range<Int>) -> [Finding] {
        let scanner = Scanner(code)
        let local = scanner.typesIn(range)
        let body = Body(code: code, range: range, local: local)
        var found = local.flatMap { check(code, $0.members) }
        for i in range {
            // The code of a local type is checked above.
            guard code.at(i).isWord, let nouns = AnalyzeStepsFilter.calls[code.at(i).text], code.at(i + 1).at("("),
                !local.contains(where: { $0.all.contains(i) })
            else { continue }
            for (noun, argument) in zip(nouns, scanner.split(i + 2..<code.pair(i + 1))) {
                guard let verdict = classify(body, argument, i, 0) else { continue }
                if verdict.rule == .A005 && noun != "Pipeline" { continue }
                let what = "\(noun == "Pipeline" ? "Step" : noun) `\(verdict.subject)` \(verdict.problem)"
                found.append(verdict.rule.finding(code, verdict.at, what, callLine: code.at(i).line))
            }
        }
        return found
    }

    /// What is wrong with a value as a step, if anything. A name is looked up before the token at from.
    private func classify(_ body: Body, _ given: Range<Int>, _ from: Int, _ depth: Int) -> Verdict? {
        let code = body.code
        let value = given.drop { code.at($0).at("try", "try!", "await") }
        guard depth <= 8, let first = value.first else { return nil }
        if value.count == 1 { return code.at(first).isWord ? follow(body, first, from, depth) : nil }
        var name = first
        while name + 2 < value.endIndex && code.at(name + 1).at(".") && code.at(name + 2).isWord { name += 2 }
        if code.at(name).at("init") && name > first { name -= 2 }  // Pipeline.init()
        let text = code.at(name).text
        var i = name + 1
        if code.at(i).at(".") { i += 2 }
        i = Scanner(code).afterAngles(i)
        guard code.at(i).at("("), code.after(i) == value.endIndex else { return nil }
        let subject = code.line(value)
        if name == first && body.local.contains(where: { $0.name == text }) {
            return Verdict(rule: .A003, subject: subject, problem: "is of a type that is declared in a function", at: first)
        }
        if text == "Pipeline" || text == "PipelineOf" {
            return Verdict(rule: .A005, subject: subject, problem: "is a plain Pipeline, nested as a step", at: first)
        }
        return nil
    }

    /// The value that a name was given last, before the token at from.
    private func follow(_ body: Body, _ name: Int, _ from: Int, _ depth: Int) -> Verdict? {
        let code = body.code
        let wanted = code.at(name).text
        var i = from - 1
        while i >= body.range.lowerBound {
            if code.at(i).at("}") {
                // A block that has ended: its names are not seen here.
                i = code.pair(i) - 1
                continue
            }
            if code.at(i).at(wanted) && !code.at(i - 1).at(".", "?.") {
                // A parameter of a closure, or of a loop.
                if code.at(i + 1).at("in", ",") || (code.at(i + 1).at(":") && !code.at(i - 1).at("let", "var")) {
                    return nil
                }
                var equals = i + 1
                if code.at(equals).at(":") && code.at(i - 1).at("let", "var") {
                    equals = Scanner(code).afterType(equals + 1, from)
                }
                if code.at(equals).at("=") {
                    let value = equals + 1..<Scanner(code).afterExpression(equals + 1, from)
                    guard let found = classify(body, value, i, depth + 1) else { return nil }
                    return Verdict(rule: found.rule, subject: wanted, problem: found.problem, at: name)
                }
                // "if let step {", or one that gets its value later.
                if code.at(i - 1).at("let", "var") { return nil }
            }
            i -= 1
        }
        return nil
    }

    private static let calls = [
        "addFilter": ["Step"], "addTap": ["Step"], "addPipeline": ["Pipeline"], "addValve": ["Predicate", "Step"],
    ]
}
