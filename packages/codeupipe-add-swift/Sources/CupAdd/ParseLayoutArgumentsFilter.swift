// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Finds the file after --layout, or in --layout=FILE.
///
/// Reads args. Writes layoutPath.
struct ParseLayoutArgumentsFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        var left = run.args[...]
        while let arg = left.popFirst() {
            if arg.hasPrefix("--layout=") {
                run.layoutPath = String(arg.dropFirst("--layout=".count))
            } else if arg == "--layout" {
                guard let path = left.popFirst() else { throw Refusal("--layout needs a file after it.") }
                run.layoutPath = path
            } else {
                throw Refusal("--layout takes no kind, name, dir or --description: they are in the layout.")
            }
        }
    }
}
