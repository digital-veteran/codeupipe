// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// cup-add is "codeupipe add" for Swift (conformance/ADD.md).
//
//     cup-add <kind> <name> [dir] [--description TEXT]
//     cup-add --layout cup.layout.yaml
//
// It runs in the root of the project and prints each file that it made. Exit code: 0 the files are made, 1 a file exists,
// 2 the arguments cannot be used. With 1 or 2 nothing is written. With --layout, a file that exists is kept.
import CupAdd
import Foundation

func note(_ line: String) { FileHandle.standardError.write(Data((line + "\n").utf8)) }

let args = Array(CommandLine.arguments.dropFirst())
let given = AddRun(args: args)
// "--description --layout" is a description.
let options = args.indices.filter { $0 == 0 || args[$0 - 1] != "--description" }.map { args[$0] }
do {
    let done =
        try options.contains { $0 == "--layout" || $0.hasPrefix("--layout=") }
        ? LayoutPipeline().run(given) : AddPipeline().run(given)
    for path in done.kept {
        let stale = ", and its steps are not those of the layout. Change the file: the command does not write it again."
        note("\(path) exists, kept" + (done.stale.contains(path) ? stale : ""))
    }
    for path in done.written { print(path) }
} catch let refusal as Refusal {
    note(refusal.message)
    exit(refusal.exitCode)
} catch {
    note("\(error)")
    exit(2)
}
