// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// codeupipe-lint checks Swift code that uses codeupipe.
//
//     codeupipe-lint [--exclude GLOB] [--disable RULE] [--strict] [--config FILE] [--rules] [paths...]
//
// With no paths, they come from the lint section of cup.config.json. Exit code: 0 no findings, 1 findings, 2 a path could not
// be read or the arguments cannot be used. A warning does not make the exit code 1, unless --strict is given.
import CodeupipeLint
import Foundation

// cup: allow-plain the entry of the program: it reads the arguments
func parse(_ given: [String]) throws -> (run: LintRun, config: String?, rules: Bool) {
    var (run, config, rules) = (LintRun(), String?.none, false)
    var left = given[...]
    while let arg = left.popFirst() {
        let parts = arg.split(separator: "=", maxSplits: 1, omittingEmptySubsequences: false).map(String.init)
        let value = { () throws -> String in
            guard let value = parts.count > 1 ? parts[1] : left.popFirst() else {
                throw UsageError("option '\(parts[0])' needs a value")
            }
            return value
        }
        switch parts[0] {
        case _ where !arg.hasPrefix("--"): run.paths.append(arg)
        case "--exclude": run.exclude.append(try value())
        case "--disable": run.disable.append(try value())
        case "--config": config = try value()
        case "--rules" where parts.count == 1: rules = true
        case "--strict" where parts.count == 1: run.strict = true
        default: throw UsageError("unknown option '\(arg)'")
        }
    }
    return (run, config, rules)
}

/// The config file stands in for the arguments only when no paths are given: a path that someone names is checked, whatever
/// the file says.
// cup: allow-plain the entry of the program: it reads the config file
func addConfig(_ run: inout LintRun, _ file: String?) throws {
    guard let config = try LintConfig.read(file ?? LintConfig.name) else {
        if let file { throw UsageError("\(file): no such file") }
        return
    }
    run.paths = config.paths
    if run.exclude.isEmpty { run.exclude = config.exclude }
    if run.disable.isEmpty { run.disable = config.disable }
}

// cup: allow-plain the entry of the program: it reads the arguments, runs the pipeline and prints the result
func lint(_ given: [String]) throws -> Int32 {
    var (run, config, rules) = try parse(given)
    if rules {
        for rule in Rule.allCases { print("\(rule.id)  \(rule.slug)") }
        return 0
    }
    if run.paths.isEmpty { try addConfig(&run, config) }
    if run.paths.isEmpty { throw UsageError("give at least one path, or list them under lint.paths in \(LintConfig.name)") }
    for id in run.disable where !Rule.allCases.contains(where: { $0.id == id }) {
        throw UsageError("no such rule: \(id) (the rules are listed by --rules)")
    }
    let out = try LintPipeline().run(run)
    print(out.report)
    FileHandle.standardError.write(Data(out.errorReport.utf8))
    return out.exitCode
}

do {
    exit(try lint(Array(CommandLine.arguments.dropFirst())))
} catch {
    FileHandle.standardError.write(Data("error: \(error)\n".utf8))
    exit(2)
}
