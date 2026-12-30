// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.lint.DropExcludedFilter
import codeupipe.lint.LintConfig
import codeupipe.lint.LintPipeline
import codeupipe.lint.LintRun
import java.io.File
import java.io.IOException
import java.nio.file.Files
import org.junit.jupiter.api.Assumptions.assumeTrue
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNull
import kotlin.test.assertTrue

class LintTest {
    private val folder: File = Files.createTempDirectory("cup-lint").toFile()

    @AfterTest
    fun clean() {
        folder.deleteRecursively()
    }

    private fun lint(vararg files: Pair<String, String>, run: LintRun = LintRun()): LintRun {
        folder.listFiles()!!.forEach { it.deleteRecursively() }
        for ((path, text) in files) folder.resolve(path).apply { parentFile.mkdirs() }.writeText(text)
        run.paths = listOf(folder.path)
        return LintPipeline().run(run)
    }

    // "a.kt:1:2 A003"
    private fun places(run: LintRun): List<String> = run.findings.map {
        "${File(it.path).relativeTo(folder.normalize()).invariantSeparatorsPath}:${it.line}:${it.col} ${it.rule}"
    }

    private fun found(vararg files: Pair<String, String>): List<String> = places(lint(*files))

    // The findings in the body of a function of a test file, with its lines from 1.
    private fun inBody(body: String): List<String> =
        found("ShopTest.kt" to "fun f() { $body\n}\n").map { it.removePrefix("ShopTest.kt:") }

    @Test
    fun `a project that follows the rules has no finding`() {
        val run = lint(
            "MarkBulkFilter.kt" to "class MarkBulkFilter : Filter {\n override fun call(payload: Payload) {\n  if (payload.has(\"a\")) payload.insert(\"bulk\", true)\n }\n}\n",
            "ShopPipeline.kt" to "class ShopPipeline : Pipeline() {\n init { addFilter(MarkBulkFilter()); addTap(AuditTap) }\n}\n",
            "AuditTap.kt" to "object AuditTap : AsyncTapOf<Order> {\n override suspend fun observe(payload: Order) = println(payload.state)\n}\n",
        )
        assertEquals(emptyList(), places(run))
        assertEquals("No findings.", run.report)
        assertEquals(0, run.exitCode)
    }

    @Test
    fun `I000 a file that does not parse`() {
        assertEquals(listOf("a.kt:3:1 I000"), found("a.kt" to "fun a() {\n return (1\n}\n"))
    }

    @Test
    fun `A003 a local class is not a step`() {
        assertEquals(listOf("2:13 A003"), inBody("class L : Filter\np.addFilter(L())"))
        assertEquals(listOf("3:13 A003"), inBody("class L : Filter\nval step: Filter = L()\np.addFilter(step)"))
        assertEquals(listOf("2:12 A003"), inBody("class Q : Predicate\np.addValve(Q(),\n A())"))
        assertEquals(listOf("3:13 A003"), inBody("class L : Filter\nval a = L(); var b = a\np.addFilter(b)"))
        assertEquals(listOf("2:22 A003"), inBody("class L : Filter\np.addFilter(filter = L())"))
    }

    @Test
    fun `A009 an object expression has no name`() {
        val run = lint("ShopTest.kt" to "val p = Pipeline().apply {\n addTap(object : Tap {\n override fun observe(payload: Payload) = Unit\n})\n}\n")
        assertEquals(listOf("ShopTest.kt:2:9 A009"), places(run))
        assertTrue("Step `object : Tap` is an object expression, which has no name. Write it as" in run.report)
        assertEquals(listOf("2:13 A009"), inBody("val step = object : Filter { val a = \"\${1}\" }\np.addFilter(step)"))
    }

    @Test
    fun `what is not followed`() {
        assertEquals(emptyList(), inBody("run { class L : Filter\n val step = L() }\np.addFilter(step)"))
        assertEquals(emptyList(), inBody("class L : Filter\nvar step = L(); step = make()\np.addFilter(step)"))
        assertEquals(emptyList(), inBody("class L : Filter\nval step = L()\nall.forEach { step -> p.addFilter(step) }"))
        assertEquals(emptyList(), inBody("p.addFilter(given); p.addFilter(make(1)); p.addFilter(shop.DiscountFilter(0.1)); addFilter"))
        assertEquals(emptyList(), found("ATest.kt" to "fun f() { class L }\nfun g() { p.addFilter(L()) }\n"))
    }

    @Test
    fun `A005 a plain pipeline is not a step`() {
        assertEquals(listOf("1:25 A005"), inBody("p.addPipeline(Pipeline())"))
        assertEquals(listOf("3:15 A005"), inBody("val inner = codeupipe.Pipeline()\ninner.addFilter(A())\np.addPipeline(inner)"))
        assertEquals(listOf("1:25 A005"), inBody("p.addPipeline(PipelineOf<Order>().apply { addFilter(A()) }.also { it.b() })"))
        assertEquals(emptyList(), inBody("p.addPipeline(ShopPipeline()); val named = ShopPipeline()\np.addPipeline(named); p.addPipeline(Pipeline().build())"))
        assertEquals(
            listOf("ShopPipeline.kt:4:16 A005"),
            found("ShopPipeline.kt" to "class ShopPipeline : Pipeline() {\n fun more() {\n  class Helper { init {\n   addPipeline(Pipeline())\n } }\n }\n}\n"),
        )
    }

    @Test
    fun `I003 a Filter or a Predicate that reads State`() {
        val filter = "class AFilter(private val other: Pipeline, val seen: State?) : AsyncFilter {\n" +
            " override suspend fun call(payload: Payload) { payload.insert(\"n\", other.state.executed) }\n" +
            " fun help() = use(seen, this.seen, order.seen, payload.state)\n fun more(payload: Order) = payload.state + a.state()\n}\n"
        assertEquals(listOf("AFilter.kt:2:74 I003", "AFilter.kt:3:19 I003", "AFilter.kt:3:30 I003", "AFilter.kt:3:56 I003"), found("AFilter.kt" to filter))
        assertEquals(emptyList(), found("ATap.kt" to "class ATap : Tap {\n override fun observe(payload: Payload) = use(p.state)\n}\n"))
    }

    @Test
    fun `I004 a step that reads, writes to its payload`() {
        val hook = "class AHook : Hook {\n override fun before(step: String, payload: Payload) {\n  payload.insert(\"a\", 1).insert(\"b\", 2)\n" +
            "  payload.copy().get(\"a\")\n  each { payload -> payload.insert(\"a\", 1) }\n  other.payload.insert(\"a\", 1)\n  payload.has(\"insert\")\n }\n}\n"
        val run = lint("AHook.kt" to hook)
        assertEquals(listOf("AHook.kt:3:3 I004"), places(run))
        assertTrue("Hook `AHook` writes to its payload in `before`: `payload.insert(\"a\", 1)`. Only a Filter writes" in run.report)
        val typed = "class BPredicate : PredicateOf<Order> {\n override fun test(payload: Order): Boolean {\n  payload.bulk = true\n  payload.qty++\n  ++payload.qty\n" +
            "  payload.lines[0].price += 1\n  val a = payload.qty == 1\n  return payload.bulk\n }\n}\n"
        assertEquals(listOf("BPredicate.kt:3:3 I004", "BPredicate.kt:4:3 I004", "BPredicate.kt:5:3 I004", "BPredicate.kt:6:3 I004"), found("BPredicate.kt" to typed))
    }

    @Test
    fun `I004 a write in the branch of an expression`() {
        val tap = "class ATap : Tap {\n override fun observe(payload: Payload) =\n  if (a)\n   payload.insert(\"a\", 1)\n  else Unit\n}\n"
        assertEquals(listOf("ATap.kt:4:4 I004"), found("ATap.kt" to tap))
    }

    @Test
    fun `I005 I006 I007 one primitive in a file with its name`() {
        assertEquals(
            listOf("Steps.kt:1:7 I006", "Steps.kt:2:8 I005", "Steps.kt:2:8 I006", "Steps.kt:2:8 I007"),
            found("Steps.kt" to "class AFilter : codeupipe.Filter\nobject Seen : TapOf<Order>\nclass Plain\n"),
        )
        assertEquals(emptyList(), found("StepsTest.kt" to "class A : Filter\nclass B : Filter\n", "src/test/kotlin/Steps.kt" to "class A : Filter\nclass B : Filter\n"))
        assertEquals(emptyList(), found("Log.kt" to "import java.util.logging.Filter\nclass Log : Filter\n"))
        assertEquals(emptyList(), found("Log.kt" to "class Log : java.util.logging.Filter\n"))
        assertEquals(listOf("Log.kt:2:7 I006", "Log.kt:2:7 I007"), found("Log.kt" to "import codeupipe.Filter as Step\nclass Log : Step\n"))
    }

    @Test
    fun `I008 logic that is not in a primitive is a warning`() {
        val file = "Shop.kt" to "fun pick(a: Int) = when (a) { else -> 1 }\nfun plain() = a ?: b\nclass Order {\n fun total() { while (true) {} }\n" +
            " init { if (a) b }\n val c get() = if (a) 1 else 2\n companion object { fun x() { for (a in b) c } }\n}\nval x = run { if (a) b }\nval y = 1\n"
        val run = lint(file)
        assertEquals(listOf("Shop.kt:1:5 I008", "Shop.kt:4:6 I008", "Shop.kt:5:2 I008", "Shop.kt:6:6 I008", "Shop.kt:7:25 I008", "Shop.kt:9:5 I008"), places(run))
        assertEquals(0, run.exitCode)
        assertTrue(run.report.endsWith("\nNo findings. 6 warnings."))
        assertEquals(1, lint(file, run = LintRun(strict = true)).exitCode)
        assertEquals(emptyList(), places(lint(file, run = LintRun(disable = listOf("CUP-I008")))))
    }

    @Test
    fun `a marker allows a finding, and one that allows nothing is stale`() {
        val run = lint(
            "ShopTest.kt" to "fun f() {\n p.addPipeline(Pipeline()) // cup: allow-anonymous a test\n // cup: allow-anonymous\n p.addPipeline(Pipeline())\n" +
                " p.addPipeline( // cup: allow-anonymous\n  Pipeline())\n p.addPipeline(Pipeline()) // cup: allow-plain\n val s = \"// cup: allow-name\"\n}\n",
        )
        assertEquals(listOf("ShopTest.kt:7:16 A005", "ShopTest.kt:7:31 I009"), places(run))
        assertEquals(3, run.suppressed.size)
        assertTrue(run.report.endsWith("1 finding (3 suppressed). 1 warning."))
        assertEquals(1, run.exitCode)
    }

    @Test
    fun `files are collected and excluded`() {
        val bad = "fun f() { if (a) b }"
        val files = arrayOf("a.kt" to bad, "b/c.kt" to bad, "vendor/x.kt" to bad, ".git/x.kt" to bad, "build/x.kt" to bad, "notes.txt" to "(((", "build.gradle.kts" to bad)
        assertEquals(listOf("a.kt:1:5 I008", "b/c.kt:1:5 I008"), found(*files))
        assertEquals(listOf("a.kt:1:5 I008"), places(lint(*files, run = LintRun(exclude = listOf("*/b/*")))))
        val missing = LintPipeline().run(LintRun(paths = listOf("no-such-path")))
        assertEquals(2, missing.exitCode)
        assertEquals("error: no-such-path: no such file or directory\n", missing.errorReport)
    }

    @Test
    fun `a file is checked once, and a link to a directory is not followed`() {
        lint("a/b.kt" to "fun f() { if (a) b }")
        try {
            Files.createSymbolicLink(folder.resolve("a/up").toPath(), folder.toPath())
        } catch (_: IOException) {
            // Windows can refuse a link. The rest is checked there too.
        }
        val twice = LintPipeline().run(LintRun(paths = listOf(folder.path, folder.resolve("a").path)))
        assertEquals(listOf("a/b.kt:1:5 I008"), places(twice))
    }

    @Test
    fun `a directory that cannot be read is an error`() {
        lint("a/b.kt" to "fun f() { if (a) b }")
        val closed = folder.resolve("a")
        closed.setReadable(false)
        try {
            assumeTrue(closed.listFiles() == null, "this user can read each directory")
            val run = LintPipeline().run(LintRun(paths = listOf(folder.path)))
            assertEquals(2, run.exitCode)
            assertEquals("error: ${closed.path}: cannot be read\n", run.errorReport)
        } finally {
            closed.setReadable(true)
        }
    }

    @Test
    fun `a glob follows fnmatch`() {
        fun matches(path: String, glob: String): Boolean {
            val run = LintRun(files = listOf(path), exclude = listOf(glob))
            DropExcludedFilter().call(run)
            return run.files.isEmpty()
        }
        assertTrue(matches("a/b.kt", "*.kt") && matches("abc", "a?c") && matches("a1", "a[0-9]"))
        assertTrue(matches("ab", "a[!0-9]") && matches("a[", "a[") && !matches("abc", "ab"))
        assertTrue(matches("a]", "a[]b]") && matches("ab", "a[]b]") && matches("ac", "a[!]b]") && !matches("a]", "a[!]b]"))
        assertTrue(matches("a^", "a[^]") && matches("a-", "a[a-]") && !matches("am", "a[z-a]") && matches("am", "a[!z-a]"))
    }

    @Test
    fun `the config file is read and checked`() {
        val file = folder.resolve("cup.config.json")
        val read = { text: String -> LintConfig.read(file.apply { writeText(text) }.path) }
        assertEquals(LintConfig(listOf("a"), disable = listOf("CUP-I008")), read("""{"other": 1, "lint": {"paths": ["a"], "disable": ["CUP-I008"]}}"""))
        assertEquals(LintConfig(), read("{}"))
        assertNull(LintConfig.read(folder.resolve("none.json").path))
        for ((text, message) in mapOf("""{"lint": {"path": []}}""" to "unknown key 'path'", """{"lint": {"paths": [1]}}""" to "must be a list of strings", "{" to "is not valid JSON")) {
            assertTrue(message in assertFailsWith<IllegalArgumentException> { read(text) }.message!!)
        }
    }
}
