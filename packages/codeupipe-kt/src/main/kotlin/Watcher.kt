// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** A Hook of a pipeline, sync or async. */
internal sealed class Watcher<P> {
    /** The Hook itself, for run, which has no async one. */
    abstract val now: HookOf<P>

    abstract suspend fun before(step: String, payload: P)

    abstract suspend fun after(step: String, payload: P)

    abstract suspend fun onError(step: String, error: Exception, payload: P)

    class Sync<P>(override val now: HookOf<P>) : Watcher<P>() {
        override suspend fun before(step: String, payload: P) = now.before(step, payload)

        override suspend fun after(step: String, payload: P) = now.after(step, payload)

        override suspend fun onError(step: String, error: Exception, payload: P) = now.onError(step, error, payload)
    }

    class Async<P>(val hook: AsyncHookOf<P>) : Watcher<P>() {
        override val now: HookOf<P> get() = throw AsyncStepInSyncRun(labelOf(hook))

        override suspend fun before(step: String, payload: P) = hook.before(step, payload)

        override suspend fun after(step: String, payload: P) = hook.after(step, payload)

        override suspend fun onError(step: String, error: Exception, payload: P) = hook.onError(step, error, payload)
    }
}
