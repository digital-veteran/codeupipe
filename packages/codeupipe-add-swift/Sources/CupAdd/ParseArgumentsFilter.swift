// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Reads "<kind> <name> [dir] [--description TEXT]". The description can come before or after the others.
///
/// Reads args. Writes components (one) and directory.
struct ParseArgumentsFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        var rest: [String] = []
        var description = ""
        var left = run.args[...]
        while let arg = left.popFirst() {
            if arg == "--description" {
                guard let text = left.popFirst() else { throw Refusal("--description needs a text after it.") }
                description = text
            } else if arg.hasPrefix("--description=") {
                description = String(arg.dropFirst("--description=".count))
            } else if arg.hasPrefix("--") {
                throw Refusal("Unknown option \(arg). The options are: --description, --layout.")
            } else {
                rest.append(arg)
            }
        }
        if rest.isEmpty { throw Refusal("codeupipe add needs a kind: filter, predicate, tap, hook or pipeline.") }
        if rest.count == 1 { throw Refusal("codeupipe add needs a name for the \(rest[0]).") }
        if rest.count > 3 { throw Refusal("Too many arguments: the arguments are a kind, a name and a directory.") }
        if rest.count == 3 { run.directory = rest[2].isEmpty ? "." : rest[2] }
        run.components = [Component(kind: rest[0], name: rest[1], description: description)]
    }
}
