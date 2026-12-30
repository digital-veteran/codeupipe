// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeCompile
import Foundation

// codeupipe-compile writes a codeupipe pipeline as plain Swift.
//
//     codeupipe-compile PATH... PIPELINE [--out FILE] [--name NAME]
//
// The paths are the files, or the directories, of the pipeline and its steps. PIPELINE is the class of the pipeline. NAME is
// the name of the enum in the file: "Pricing" for PricingPipeline when it is not given. With no --out the code goes to stdout.
// Exit code: 0 the code is written, 1 the pipeline is refused, 2 the command could not run. With 1 or 2 nothing is written.

struct UsageError: Error, CustomStringConvertible {
    let description: String
}

// cup: allow-plain the entry of the program: it reads the arguments and writes the file
func compile(_ given: [String]) throws {
    var options: [String: String] = [:]
    var rest: [String] = []
    var left = given[...]
    while let one = left.popFirst() {
        if !one.hasPrefix("--") {
            rest.append(one)
        } else if !["--out", "--name"].contains(one) {
            throw UsageError(description: "unknown option \(one)")
        } else if let value = left.popFirst() {
            options[one] = value
        } else {
            throw UsageError(description: "\(one) needs a value")
        }
    }
    guard rest.count >= 2 else {
        throw UsageError(description: "usage: codeupipe-compile PATH... PIPELINE [--out FILE] [--name NAME]")
    }
    let run = CompileRun(paths: rest.dropLast(), pipeline: rest.last!, name: options["--name"])
    let module = try CompilePipeline().run(run).module
    if let out = options["--out"] {
        do { try module.write(toFile: out, atomically: true, encoding: .utf8) } catch {
            throw UsageError(description: "\(out): cannot be written")
        }
    } else {
        print(module, terminator: "")
    }
}

func complain(_ error: any Error) { FileHandle.standardError.write(Data("\(error)\n".utf8)) }

do {
    try compile(Array(CommandLine.arguments.dropFirst()))
} catch let refusal as Refusal {
    complain(refusal)
    exit(1)
} catch {
    complain(error)
    exit(2)
}
