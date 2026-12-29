// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Writes the module: one file, with the data, the types of the steps, and run.
///
/// Reads all that the steps before it wrote. Writes module.
struct EmitModuleFilter: FilterOf {
    func call(_ run: inout CompileRun) { run.module = ModuleWriter(run: run).module() }
}
