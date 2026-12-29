# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Harness: the Kotlin program that runs the compiled modules and prints what happened, one JSON line for each case."""

import json
import re

from .kotlin_literal import KotlinLiteral
from .unsupported import Unsupported

SINK = r"""// Where the steps of the cases record what they see.
package sink

import java.util.concurrent.CompletableFuture
import java.util.concurrent.ExecutionException
import kotlin.coroutines.Continuation
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.coroutines.resume
import kotlin.coroutines.startCoroutine
import kotlin.coroutines.suspendCoroutine

object Sink {
    val taps = ArrayList<Any?>()
    val events = ArrayList<String>()
    var again: (() -> Unit)? = null

    fun record(value: Any?) {
        taps.add(value)
    }

    fun event(kind: String, step: String) {
        events.add("$kind:$step")
    }

    /** Runs the pipeline of the case again, once: the inner run does not run it a third time. */
    fun runAgain() {
        val run = again
        again = null
        run?.invoke()
    }

    /** Waits, and goes on in another thread. */
    suspend fun pause() = suspendCoroutine { caller -> CompletableFuture.runAsync { caller.resume(Unit) } }

    fun <T> await(block: suspend () -> T): T {
        val done = CompletableFuture<T>()
        block.startCoroutine(
            Continuation(EmptyCoroutineContext) { result -> result.fold(done::complete, done::completeExceptionally) },
        )
        try {
            return done.get()
        } catch (error: ExecutionException) {
            throw error.cause!!
        }
    }

    fun json(value: Any?): String = when (value) {
        null, is Boolean, is Double -> value.toString()
        is String -> value.map { if (it in ' '..'~' && it != '"' && it != '\\') "$it" else "\\u%04x".format(it.code) }
            .joinToString("", "\"", "\"")
        is List<*> -> value.joinToString(", ", "[", "]") { json(it) }
        is Map<*, *> -> value.entries.joinToString(", ", "{", "}") { json(it.key) + ": " + json(it.value) }
        else -> throw IllegalStateException("not a value of a Payload: ${value::class}")
    }
}
"""

BUILD = """plugins {
    kotlin("jvm")
    application
}

application {
    applicationName = "cases"
    mainClass = "MainKt"
}
"""

_CASE = """
private fun plain{index}(data: case{index}.CaseData): Map<String, Any?> {{
    val out = LinkedHashMap<String, Any?>()
{prints}
    return out
}}

private fun state{index}(state: case{index}.State): Map<String, Any?> =
    mapOf("executed" to state.executed, "skipped" to state.skipped, "errors" to state.errors.map {{ it.label }})

fun play{index}() {{
    var input = case{index}.CaseData()
{values}
    val before = Sink.json(plain{index}(input))
    val inner = ArrayList<Any?>()
    Sink.taps.clear()
    Sink.events.clear()
    Sink.again = {{
        var again = case{index}.CaseData()
{again}
        val state = case{index}.State()
        {start}{{ case{index}.runObserved(again, state) }}
        inner.add(state{index}(state))
    }}
    val state = case{index}.State()
    state.executed.add("of another run")
    var failed: String? = null
    var fields = emptyMap<String, Any?>()
    try {{
        fields = plain{index}({start}{{ case{index}.runObserved(input, state) }})
    }} catch (error: Exception) {{
        failed = error.message ?: error.toString()
    }}
    Sink.again = null
    println(Sink.json(mapOf(
        "index" to {index}.0, "error" to failed, "fields" to fields, "hooks" to Sink.events, "taps" to Sink.taps,
        "same" to (Sink.json(plain{index}(input)) == before), "inner" to inner,
    ) + state{index}(state)))
}}
"""


# cup: allow-plain text of the Kotlin program; BuildAndRunFilter is the step that uses it
class Harness:
    def case(self, index, case, module) -> tuple:
        """The code that runs one module, and the keys that its class has."""
        found = re.findall(r'/\*\* The key ("(?:[^"\\]|\\.)*")\. \*/\n    var (\w+): (\w+)\?', module)
        fields = [(kind, field, json.loads(key.replace("\\$", "$"))) for key, field, kind in found]
        text = KotlinLiteral().text
        prints = "\n".join(
            f"    if (data.{field} !{'==' if kind == 'Any' else '='} {f'case{index}.Absent' if kind == 'Any' else 'null'}) "
            f"out[{text(key)}] = data.{field}" for kind, field, key in fields)
        again = next((step["input"] for step in case["steps"] if step.get("op") == "run_again"), {})
        others = "val cupOther" in module
        code = _CASE.format(index=index, prints=prints, values=self.values("input", fields, case["input"], others),
                            again=self.values("again", fields, again, others),
                            start="Sink.await " if "suspend fun runObserved" in module else "run ")
        return code, [key for _kind, _field, key in fields]

    def values(self, target, fields, given, others) -> str:
        lines, named = [], set()
        for kind, field, key in fields:
            named.add(key)
            if key not in given:
                continue
            value = given[key]
            expected = {bool: "Boolean", int: "Double", float: "Double", str: "String"}.get(type(value))
            if kind != "Any" and expected != kind:
                raise Unsupported(f"the compiler types the key {key!r} as {kind}, and the input gives another type")
            lines.append(f"    {target}.{field} = {KotlinLiteral().of(float(value) if expected == 'Double' else value)}")
        rest = {key: value for key, value in given.items() if key not in named}
        if others and rest:
            # The compiled toDict gives the keys that no step names, so the input has them here.
            lines.insert(0, f"    {target} = {target}.copy(cupOther = {KotlinLiteral().of(rest)})")
        return "\n".join(lines)

    def files(self, codes) -> dict:
        """The program: a file for each case, and main."""
        files = {f"Play{index}.kt": "import sink.Sink\n" + code for index, code in codes.items()}
        files["Main.kt"] = "fun main() {\n" + "".join(f"    play{index}()\n" for index in codes) + "}\n"
        return files
