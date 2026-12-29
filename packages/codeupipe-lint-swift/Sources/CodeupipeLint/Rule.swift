// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// The rules, each with its short name, what to do about a finding, and whether a finding is a warning.
///
/// The ids are those of the other linters. A rule that the Swift compiler checks (CUP-A001, A002, A008, I001, I004) is not
/// here.
public enum Rule: String, CaseIterable, Sendable {
    case A003, A005, I000, I003, I005, I006, I007, I008, I009

    public var id: String { "CUP-" + rawValue }

    public var slug: String { Rule.texts[self]!.slug }

    public var isWarning: Bool { self == .I008 || self == .I009 }

    /// A finding of this rule. Its message reads "<what>. <fix>".
    func finding(_ path: String, _ line: Int, _ col: Int, _ what: String, callLine: Int? = nil) -> Finding {
        Finding(
            path: path, line: line, col: col, rule: self, message: "\(what). \(Rule.texts[self]!.fix)",
            callLine: callLine ?? line)
    }

    /// A finding at a token of a file.
    func finding(_ source: Source, _ token: Int, _ what: String, callLine: Int? = nil) -> Finding {
        finding(source.path, source.at(token).line, source.at(token).col, what, callLine: callLine)
    }

    private static let texts: [Rule: (slug: String, fix: String)] = [
        .A003: (
            "local-type-step",
            "Declare it at the top level of a file as a named type that is a Filter (or a Tap, a Predicate, a Pipeline), so it "
                + "can be tested on its own."
        ),
        .A005: (
            "unnamed-pipeline-step",
            "A nested pipeline must be a named pipeline (final class UserOnboardingPipeline: Pipeline, nested as "
                + "addPipeline(UserOnboardingPipeline())), named like a filter. A plain Pipeline can only run at the top level."
        ),
        .I000: ("parse-error", "Fix the syntax error so the file can be checked."),
        .I003: (
            "state-read-in-step",
            "A Filter's result and a Valve's decision must depend only on the Payload. Put what the step needs into the Payload, "
                + "or observe State from a Tap or a Hook."
        ),
        .I005: (
            "one-primitive-per-file",
            "Give each Filter, Predicate, Tap, Hook and named Pipeline its own file, so it can be tested alone and used again. "
                + "The pipeline file is where they come together."
        ),
        .I006: ("primitive-file-name", "The file name of a primitive is its type name, so one name gives the other."),
        .I007: (
            "primitive-role-suffix",
            "A primitive's type name ends with its role (Filter, Tap, Hook, Predicate, Pipeline), so the name tells what the "
                + "type is."
        ),
        .I008: (
            "logic-outside-primitive",
            "Write it as a primitive, so that the pipeline has the logic and it can be tested as a step. For logic that must be "
                + "plain code, say why: // cup: allow-plain <reason>"
        ),
        .I009: (
            "marker-allows-nothing",
            "Remove it, or put it on the line of the finding that it is for. A comment that allows nothing says that the code has "
                + "an exception that it does not have."
        ),
    ]
}
