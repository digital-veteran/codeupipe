// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import java.io.File
import kotlin.io.path.createTempDirectory
import kotlin.test.Test
import kotlin.test.assertContains
import kotlin.test.assertEquals
import kotlin.test.fail

class CompileTest {
    private fun compile(path: String, pipeline: String, packageName: String): String =
        CompilePipeline().run(CompileRun(listOf(path), pipeline, packageName)).module

    // Set UPDATE_EXPECTED=1 to write the expected modules again, and read the difference.
    @Test
    fun `the compiler writes the expected modules`() {
        for (name in listOf("pricing", "ledger", "everything", "signup")) {
            val pipeline = name.replaceFirstChar(Char::uppercase) + "Pipeline"
            val got = compile("src/test/fixtures/$name", pipeline, "compiled.$name")
            val file = File("src/test/expected/compiled/$name/$pipeline.kt")
            if (System.getenv("UPDATE_EXPECTED") != null) file.also { it.parentFile.mkdirs() }.writeText(got)
            assertEquals(file.readText().replace("\r\n", "\n"), got)
        }
    }

    // The message of the refusal of P, or "".
    private fun refusal(source: String): String {
        val folder = createTempDirectory("cup-compile").toFile()
        try {
            File(folder, "P.kt").writeText("import codeupipe.*\n$source")
            compile(folder.path, "P", "refused")
            return ""
        } catch (found: Refusal) {
            return found.message!!
        } finally {
            folder.deleteRecursively()
        }
    }

    private fun steps(body: String): String = "class S : Filter { override fun call(payload: Payload) {} }\nclass P : Pipeline() { init { $body } }\n"

    private fun filter(body: String, more: String = "", setting: String = "\"a\""): String =
        "$more\nclass S(val key: String) : Filter {\n    override fun call(payload: Payload) { $body }\n}\n" +
            "class P : Pipeline() { init { addFilter(S($setting)) } }\n"

    private fun one(step: String, use: String = "S()"): String = "$step\nclass P : Pipeline() { init { addFilter($use) } }\n"

    private fun refused(vararg shapes: Triple<String, String, String>) {
        val wrong = shapes.mapNotNull { (name, source, want) ->
            val got = refusal(source)
            if (want in got) null else "$name: want \"$want\", got \"$got\""
        }
        if (wrong.isNotEmpty()) fail(wrong.joinToString("\n"))
    }

    @Test
    fun `a use of the payload that plain data does not have is refused`() = refused(
        Triple("another method", filter("payload.lineage()"), "is not in plain data"),
        Triple("a copy that is not kept", filter("payload.copy().toDict()"), "is kept in a name"),
        Triple("a merge from elsewhere", filter("payload.merge(other())", "fun other() = Payload()"), "did not make"),
        Triple("given to a function", filter("keep(payload)", "fun keep(given: Any) {}"), "given to other code"),
        Triple("given to a scope function", filter("with(payload) { remove(\"a\") }"), "given to other code"),
        Triple("a call on it", filter("payload.apply { remove(\"a\") }"), "given to other code"),
        Triple("a reference", filter("listOf(\"a\").forEach(payload::remove)"), "given to other code"),
        Triple("in a text", filter("println(\"\$payload\")"), "given to other code"),
        Triple("an operator", filter("payload[\"a\"]"), "given to other code"),
        Triple("a chain", filter("payload.insert(\"a\", 1).insert(\"b\", 2)"), "not in a chain"),
        Triple("a write in an expression", filter("val done = payload.insert(\"a\", 1)"), "not in a chain"),
        Triple("arguments by name", filter("payload.insert(key = \"a\", value = 1)"), "by their place"),
        Triple("a key from a function", filter("payload.has(name())", "fun name() = \"a\""), "not text in the code"),
        Triple("a key from the data", filter("for (k in listOf(\"a\")) payload.remove(k)"), "not text in the code"),
        Triple("a key that a parameter hides", filter("listOf(\"b\").forEach { NAME -> payload.remove(NAME) }", "const val NAME = \"a\""), "not text in the code"),
        Triple("a key two times", filter("payload.merge(Payload(\"a\" to 1, \"a\" to 2))"), "two times in one merge"),
        Triple("the name again", filter("val f = { payload: Int -> payload }"), "a name of its own"),
        Triple("a new Payload", filter("val one = Payload()"), "given to other code"),
        Triple("another part", filter("val state = State()"), "is not in plain code"),
        Triple("an extension", one("class S : Filter {\n  override fun call(payload: Payload) {}\n  fun Payload.fix() {}\n}"), "is not compiled"),
    )

    @Test
    fun `a step that is not plain code is refused`() = refused(
        Triple("a variable", filter("payload.insert(\"a\", count)", "var count = 1"), "variable of the program"),
        Triple("a list that changes", filter("seen.add(1)", "val seen = mutableListOf<Int>()"), "variable of the program"),
        Triple("a var member", one("class S : Filter {\n  var n = 0\n  override fun call(payload: Payload) {}\n}"), "does not change its settings"),
        Triple("a member that changes", one("class S : Filter {\n  val seen = HashMap<String, Int>()\n  override fun call(payload: Payload) {}\n}"), "does not change its settings"),
        Triple("another supertype", one("interface B\nclass S : Filter, B { override fun call(payload: Payload) {} }"), "another supertype"),
        Triple("a delegate", one("class S(f: Filter) : Filter by f", "S(S())"), "supertype"),
        Triple("type parameters", one("class S<T> : Filter { override fun call(payload: Payload) {} }", "S<Int>()"), "make each step as"),
        Triple("another step", filter("T().call(payload)", "class T : Filter { override fun call(payload: Payload) {} }"), "a step that uses another step"),
        Triple("a name of the module", filter("payload.insert(\"a\", run())", "fun run() = 1"), "a name of the module"),
        Triple("the name of the data", filter("payload.insert(\"a\", PData().a)", "class PData { val a = 1 }"), "a name of the module"),
        Triple("unread code", filter("payload.has(\"a\""), "P.kt:"),
    )

    @Test
    fun `a pipeline that does more than add steps is refused`() = refused(
        Triple("a loop", steps("for (i in 0..1) addFilter(S())"), "only adds steps"),
        Triple("a condition", steps("if (true) addFilter(S())"), "only adds steps"),
        Triple("another call", steps("println(1)"), "only adds steps"),
        Triple("lineage", steps("observe(lineage = true)"), "lineage is not compiled"),
        Triple("lineage by its place", steps("observe(true, true)"), "lineage is not compiled"),
        Triple("a computed setting", filter("", "fun name() = \"a\"", "name()"), "as a literal"),
        Triple("a function that makes a step", "fun make() = S()\n" + steps("addFilter(make())"), "make each step as"),
        Triple("an object expression", steps("addFilter(object : Filter {})"), "make each step as"),
        Triple("no source", steps("addFilter(Missing())"), "Give the file of each step"),
        Triple("a wrong role", steps("addTap(S())"), "is not a codeupipe Tap"),
        Triple("settings that it does not take", steps("addFilter(S(1))"), "does not take these settings"),
        Triple("settings that it needs", filter("", setting = ""), "does not take these settings"),
        Triple("nested in itself", steps("addPipeline(P())"), "nested in itself"),
        Triple("a plain pipeline", steps("addPipeline(Pipeline())"), "Nest a named pipeline"),
        Triple("a hook inside", "class H : Hook\nclass N : Pipeline() { init { useHook(H()) } }\n" + steps("addPipeline(N())"), "a Hook on a nested pipeline"),
        Triple("a setting of the pipeline", "class P(n: Int) : Pipeline()", "with settings is not compiled"),
        Triple("a member", "class P : Pipeline() { val n = 1 }", "with members is not compiled"),
        Triple("another method", "class P : Pipeline() { fun more() {} }", "only adds steps"),
        Triple("data of its own", "class D\nclass P : PipelineOf<D>()", "carries a Payload"),
        Triple("not a pipeline", "class P", "is not a codeupipe Pipeline"),
        Triple("two of one name", steps("addFilter(S())") + "class S", "declared two times"),
        Triple("a missing pipeline", "class Q", "`P` has no source"),
    )

    @Test
    fun `a refusal names the place`() = assertContains(refusal(steps("addFilter(Missing())")), "P.kt:3:41: ")
}
