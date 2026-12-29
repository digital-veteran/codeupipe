// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** run met a step or a Hook that can wait. Use runAsync. No step ran. */
class AsyncStepInSyncRun(label: String) :
    IllegalStateException("run cannot run async step '$label'. Use runAsync")
