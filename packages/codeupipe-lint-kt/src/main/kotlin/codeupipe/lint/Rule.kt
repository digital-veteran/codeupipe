// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.syntax.Source

/**
 * The rules, each with its short name, what to do about a finding, and whether a finding is a warning.
 *
 * The ids are those of the other linters. A rule that the Kotlin compiler checks (CUP-A001, A002, A008, I001) is not here.
 */
enum class Rule(val slug: String, private val fix: String, val warning: Boolean = false) {
    A003(
        "local-type-step",
        "Declare it at the top level of a file as a named class that is a Filter (or a Tap, a Predicate, a Pipeline), so it " +
            "can be tested on its own.",
    ),
    A005(
        "unnamed-pipeline-step",
        "A nested pipeline must be a named pipeline (class UserOnboardingPipeline : Pipeline(), nested as " +
            "addPipeline(UserOnboardingPipeline())), named like a filter. A plain Pipeline can only run at the top level.",
    ),
    A009(
        "object-literal-step",
        "Write it as a named class at the top level of a file, so that State and Hooks report its name and it can be tested " +
            "on its own.",
    ),
    I000("parse-error", "Fix the syntax error so the file can be checked."),
    I003(
        "state-read-in-step",
        "A Filter's result and a Valve's decision must depend only on the Payload. Put what the step needs into the Payload, " +
            "or observe State from a Tap or a Hook.",
    ),
    I004(
        "write-outside-filter",
        "Only a Filter writes to the Payload. A Tap, a Predicate and a Hook read it: move the write into a Filter.",
    ),
    I005(
        "one-primitive-per-file",
        "Give each Filter, Predicate, Tap, Hook and named Pipeline its own file, so it can be tested alone and used again. " +
            "The pipeline file is where they come together.",
    ),
    I006("primitive-file-name", "The file name of a primitive is its class name, so one name gives the other."),
    I007(
        "primitive-role-suffix",
        "A primitive's class name ends with its role (Filter, Tap, Hook, Predicate, Pipeline), so the name tells what the " +
            "class is.",
    ),
    I008(
        "logic-outside-primitive",
        "Write it as a primitive, so that the pipeline has the logic and it can be tested as a step. For logic that must be " +
            "plain code, say why: // cup: allow-plain <reason>",
        warning = true,
    ),
    I009(
        "marker-allows-nothing",
        "Remove it, or put it on the line of the finding that it is for. A comment that allows nothing says that the code has " +
            "an exception that it does not have.",
        warning = true,
    ),
    ;

    val id: String get() = "CUP-$name"

    /** A finding of this rule. Its message reads "<what>. <fix>". */
    fun finding(path: String, line: Int, col: Int, what: String, callLine: Int = line): Finding =
        Finding(path, line, col, this, "$what. $fix", callLine)

    /** A finding at a token of source. */
    fun finding(source: Source, token: Int, what: String, callLine: Int = source.at(token).line): Finding =
        finding(source.path, source.at(token).line, source.at(token).col, what, callLine)
}
