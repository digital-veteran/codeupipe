// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The Kotlin conformance runner: it runs the cases and reports what happened.
//
//     cup-runner <target> < cases.json > results.json
//
//     run         the Pipeline of packages/codeupipe-kt
//     run_async   its runAsync, with async and sync steps in turn
//     bench:run   the same as run, timed on the scenarios of conformance/bench
//
// The runner never judges: conformance/run.py compares the results of every target with the same expectations.
import codeupipe.Filter
import codeupipe.KeyPredicate
import codeupipe.KeyType
import codeupipe.Payload
import codeupipe.Predicate
import codeupipe.State
import codeupipe.Tap
import codeupipe.syntax.JsonReader
import codeupipe.syntax.JsonWriter
import cupops.AddFilter
import cupops.AppendFilter
import cupops.CopyFilter
import cupops.EqualsPredicate
import cupops.FailFilter
import cupops.FailTap
import cupops.ForkFilter
import cupops.HasFilter
import cupops.MergeFilter
import cupops.MutateFilter
import cupops.NoopHook
import cupops.NoopTap
import cupops.RecordHook
import cupops.RecordTap
import cupops.RemoveFilter
import cupops.RunAgainFilter
import cupops.SetFilter
import cupops.Sink
import cupops.ToDictFilter
import cupops.TruthyPredicate
import kotlin.system.exitProcess

typealias Json = Map<String, Any?>

/** A case that this runner cannot express. It is reported, never judged. */
class Unsupported(message: String) : Exception(message)

// cup: allow-plain reads the fields of a case
fun Json.value(name: String): Any? = if (name in this) get(name) else throw Unsupported("the step has no '$name'")

fun Json.text(name: String): String = value(name) as String

@Suppress("UNCHECKED_CAST")
fun Json.map(name: String): Json = value(name) as Json

@Suppress("UNCHECKED_CAST")
fun Json.maps(name: String): List<Json> = value(name) as List<Json>

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
fun filterOf(spec: Json, sink: Sink): Filter = when (val op = spec.text("op")) {
    "set" -> SetFilter(spec.text("key"), spec.value("value"))
    "mutate" -> MutateFilter(spec.text("key"), spec.value("value"))
    "append" -> AppendFilter(spec.text("key"), spec.value("value"))
    "copy" -> CopyFilter(spec.text("from"), spec.text("to"))
    "add" -> AddFilter(spec.text("key"), spec.value("by") as Double)
    "remove" -> RemoveFilter(spec.text("key"))
    "merge" -> MergeFilter(spec.map("value"))
    "has" -> HasFilter(spec.text("key"), spec.text("to"))
    "fail" -> FailFilter(spec.text("message"))
    "run_again" -> RunAgainFilter(sink, spec.map("input"))
    "to_dict" -> ToDictFilter(spec.text("to"))
    "fork" -> ForkFilter(spec.text("key"), spec.value("value"), spec.text("to"))
    else -> throw Unsupported("unknown filter op '$op'")
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
fun tapOf(spec: Json, sink: Sink): Tap = when (val op = spec.text("op")) {
    "record" -> RecordTap(sink, spec.text("key"))
    "fail" -> FailTap(spec.text("message"))
    "noop" -> NoopTap()
    else -> throw Unsupported("unknown tap op '$op'")
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
fun predicateOf(spec: Json): Predicate = when (val op = spec.text("op")) {
    "equals" -> EqualsPredicate(spec.text("key"), spec.value("value"))
    "truthy" -> TruthyPredicate(spec.text("key"))
    "key" -> KeyPredicate(spec.text("key"), typeOf(spec["type"]))
    else -> throw Unsupported("unknown valve op '$op'")
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
fun typeOf(name: Any?): KeyType = when (name) {
    null -> KeyType.ANY
    "bool" -> KeyType.BOOLEAN
    else -> KeyType.entries.firstOrNull { it.name.lowercase() == name } ?: throw Unsupported("unknown type '$name'")
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
fun build(steps: List<Json>, target: Target, sink: Sink) {
    for (spec in steps) {
        when (val kind = spec.text("kind")) {
            "filter" -> target.filter(filterOf(spec, sink), waits = spec["async"] == true)
            "tap" -> target.tap(tapOf(spec, sink))
            "valve" -> target.valve(predicateOf(spec.map("when")), filterOf(spec.map("filter"), sink))
            "pipeline" -> {
                val inner = target.inner()
                build(spec.maps("steps"), inner, sink)
                target.pipeline.addPipeline(inner.pipeline)
            }
            else -> throw Unsupported("unknown step kind '$kind'")
        }
    }
}

// cup: allow-plain the entry of the runner: it plays one case and reports what the run did
fun runCase(spec: Json, mixed: Boolean): Json {
    val sink = Sink()
    val steps = spec.maps("steps")
    val target = Target(mixed)
    build(steps, target, sink)
    // The cases name their steps, and the runtime reports labels (conformance/API.md). A label that is not of a step
    // stays as it is, and fails the comparison.
    val names = target.pipeline.labels.zip(steps.map { it.text("name") }).toMap()
    val report = { state: State ->
        mapOf(
            "executed" to state.executed.map { names[it] ?: it },
            "skipped" to state.skipped.map { names[it] ?: it },
            "errors" to state.errors.map { names[it.label] ?: it.label },
        )
    }

    val events = ArrayList<Pair<String, String>>()
    val waits = spec["hooks"] == "async"
    val hooks = waits || spec["hooks"] == true
    if (hooks) target.hook(RecordHook(events), waits)

    // A run_again step runs this pipeline again, as the other runners do.
    sink.runAgain = { input ->
        val state = State()
        target.run(Payload(input), state)
        sink.innerStates.add(state)
    }

    val input = Payload(spec.map("input"))
    val given = if (spec["given_state"] == true) State() else null
    val result = linkedMapOf("id" to spec["id"])
    try {
        result["output"] = target.run(input, given).toDict()
    } catch (error: Exception) {
        result["error"] = error.message
    }
    result["pipeline_state"] = report(target.pipeline.state)
    result["state"] = report(given ?: target.pipeline.state)
    result["inner_states"] = sink.innerStates.map(report)
    result["taps"] = sink.taps
    if (hooks) result["hooks"] = events.map { (kind, step) -> "$kind:${names[step] ?: step}" }
    result["input_after"] = input.toDict()
    return result
}

// cup: allow-plain the runner of the benchmark
fun benchCase(spec: Json): Json {
    val target = Target(mixed = false)
    build(spec.maps("steps"), target, Sink())
    if ("hooks" in spec) target.pipeline.useHook(NoopHook())
    return Bench.measure(target.pipeline, Payload(spec.map("input"))) + ("id" to spec["id"])
}

// cup: allow-plain the entry of the runner
fun main(args: Array<String>) {
    val play: (Json) -> Json = when (val target = args.firstOrNull()) {
        "run" -> { spec -> runCase(spec, mixed = false) }
        "run_async" -> { spec -> runCase(spec, mixed = true) }
        "bench:run" -> ::benchCase
        else -> {
            System.err.println("unknown target '$target'. The targets are: run, run_async, bench:run")
            exitProcess(2)
        }
    }

    @Suppress("UNCHECKED_CAST")
    val cases = JsonReader.read(String(System.`in`.readBytes())) as List<Json>
    val results = cases.map { spec ->
        try {
            play(spec)
        } catch (reason: Unsupported) {
            mapOf("id" to spec["id"], "unsupported" to reason.message)
        }
    }
    println(JsonWriter.write(results))
}
