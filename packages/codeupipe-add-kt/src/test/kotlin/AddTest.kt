// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.add.AddPipeline
import codeupipe.add.AddRun
import codeupipe.add.LayoutPipeline
import codeupipe.add.Refusal
import codeupipe.add.StalePipelinesFilter
import codeupipe.add.StepCall
import org.junit.jupiter.api.Assertions.assertTimeoutPreemptively
import org.junit.jupiter.api.function.ThrowingSupplier
import java.io.File
import java.nio.file.Files
import java.time.Duration
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/** The parts that the cases of conformance/add/cases.json do not judge. */
class AddTest {
    private val folder: File = Files.createTempDirectory("cup-add").toFile()

    @AfterTest
    fun clean() {
        folder.deleteRecursively()
    }

    private fun add(vararg args: String): List<String> = AddPipeline().run(AddRun(folder.path, args.toList())).written

    private fun layout(text: String): List<String> {
        folder.resolve("l.yaml").writeText(text)
        return LayoutPipeline().run(AddRun(folder.path, listOf("--layout=l.yaml"))).written
    }

    private fun read(path: String): String = folder.resolve(path).readText()

    @Test
    fun `the package and the place of the test come from the directory`() {
        assertEquals(
            listOf("app/src/main/kotlin/shop/in/AFilter.kt", "app/src/test/kotlin/shop/in/AFilterTest.kt"),
            add("filter", "A", "./app//src/main/kotlin/shop/in/"),
        )
        assertTrue("\npackage shop.`in`\n\nimport codeupipe.Filter\n" in read("app/src/main/kotlin/shop/in/AFilter.kt"))
        assertTrue("\npackage shop.`in`\n\nimport kotlin.test.Test\n" in read("app/src/test/kotlin/shop/in/AFilterTest.kt"))
        assertEquals("src/test/kotlin/shop/BFilterTest.kt", add("filter", "B", "src/jvmMain/kotlin/shop")[1])
        assertTrue("\npackage shop\n" in read("src/jvmMain/kotlin/shop/BFilter.kt"))
        assertEquals(listOf("src/pricing/ATap.kt", "src/test/kotlin/pricing/ATapTest.kt"), add("tap", "A", "src/pricing"))
        assertEquals(listOf("steps/ATap.kt", "src/test/kotlin/ATapTest.kt"), add("tap", "A", "steps"))
        assertFalse("package" in read("steps/ATap.kt"))
        assertEquals(listOf("AHook.kt", "src/test/kotlin/AHookTest.kt"), add("hook", "A", "."))
        assertEquals(listOf("src/main/kotlin/BHook.kt", "src/test/kotlin/BHookTest.kt"), add("hook", "B"))
    }

    @Test
    fun `a description stays in the comment`() {
        add("filter", "A", "--description=one\r\ntwo */")
        assertTrue(read("src/main/kotlin/AFilter.kt").startsWith("// AFilter: one\n// two */\nimport codeupipe.Filter\n"))
        add("filter", "B", "--description=one\n\ntwo\n")
        assertTrue(read("src/main/kotlin/BFilter.kt").startsWith("// BFilter: one\n//\n// two\nimport codeupipe.Filter\n"))
        add("filter", "C", "--description= ")
        assertTrue(read("src/main/kotlin/CFilter.kt").startsWith("// CFilter: TODO: say what CFilter does.\n"))
    }

    @Test
    fun `when a file cannot be written, none is`() {
        folder.resolve("src").mkdirs()
        folder.resolve("src/test").writeText("a file, not a directory")
        assertTrue("src/test/kotlin/AFilterTest.kt" in assertFailsWith<Refusal> { add("filter", "A") }.message!!)
        assertFalse(folder.resolve("src/main/kotlin/AFilter.kt").exists())
        folder.resolve("steps/BTap.kt").mkdirs()
        val text = "lang: kotlin\nroot: steps\ncomponents: [{kind: tap, name: A}, {kind: tap, name: B}]\n"
        folder.resolve("src/test").delete()
        assertTrue("it is a directory" in assertFailsWith<Refusal> { layout(text) }.message!!)
        assertFalse(folder.resolve("steps/ATap.kt").exists())
    }

    @Test
    fun `two components with one file on some systems are refused`() {
        val text = "lang: kotlin\ncomponents: [{kind: filter, name: HTTPGet}, {kind: filter, name: HttpGet}]\n"
        assertTrue("have the file HttpGetFilter.kt" in assertFailsWith<Refusal> { layout(text) }.message!!)
    }

    @Test
    fun `a layout that has itself in it is refused`() {
        val refused = { text: String -> assertFailsWith<Refusal> { layout("lang: kotlin\ncomponents:\n - $text\n") }.message!! }
        assertTrue("has itself in it" in refused("&a {kind: pipeline, name: P, steps: [[*a]]}"))
        val nine = { name: String -> List(9) { name }.joinToString() }
        assertTrue("too large" in refused("[&a [${nine("x")}], &b [${nine("*a")}], &c [${nine("*b")}], &d [${nine("*c")}], &e [${nine("*d")}], [${nine("*e")}]]"))
    }

    // Each of these uses the one before it two times: 2^40 ways from the last to the first.
    @Test
    fun `a pipeline that many others use is checked once`() {
        val rest = (1..40).joinToString("") { " - {kind: pipeline, name: P$it, steps: [P${it - 1}, P${it - 1}]}\n" }
        val made = assertTimeoutPreemptively(Duration.ofSeconds(20), ThrowingSupplier { layout("lang: kotlin\ncomponents:\n - {kind: pipeline, name: P0}\n$rest") })
        assertEquals(82, made.size)
    }

    @Test
    fun `an argument that cannot be used is refused`() {
        val refused = mapOf(
            listOf("filter", "A", "--description") to "needs a text",
            listOf("filter", "A", "b", "c") to "Too many arguments",
            listOf("filter", "A", "--desc", "x") to "Unknown option --desc",
        )
        for ((args, message) in refused) {
            assertTrue(message in assertFailsWith<Refusal> { add(*args.toTypedArray()) }.message!!)
        }
        assertEquals(emptyList(), folder.list()!!.toList())
    }

    @Test
    fun `a scalar of YAML has its type`() {
        val message = { text: String -> assertFailsWith<Refusal> { layout(text) }.message!! }
        assertTrue("has no name" in message("lang: kotlin\ncomponents: [{kind: filter, name: 12}]\n"))
        assertTrue("cannot be read" in message("lang: [kotlin"))
        assertEquals("The layout l.yaml, line 2 has the key lang two times in one mapping. Keep one.", message("lang: kotlin\nlang: go\n"))
        assertTrue("cannot be read" in message("lang: !!java.io.File [a]\n"))
        assertTrue("is not a text" in message("lang: kotlin\ncomponents: [{kind: filter, name: A, description: 089}]\n"))
        val texts = "lang: kotlin\ncomponents: [{kind: tap, name: On, description: 2026-01-02}, {kind: tap, name: No, description: !!str 12}]\n"
        assertEquals(listOf("src/main/kotlin/OnTap.kt", "src/main/kotlin/NoTap.kt"), layout(texts).filter { "main" in it })
        assertEquals("src/main/kotlin/TrueTap.kt", layout("lang: \"kotlin\"\ncomponents: [{kind: tap, name: 'true'}]\n")[0])
    }

    @Test
    fun `the steps of a pipeline are compared without their arguments`() {
        val calls = listOf(StepCall("addFilter", listOf("AFilter")), StepCall("addValve", listOf("QPredicate", "BFilter")))
        val has = { text: String -> StalePipelinesFilter().hasSteps(text, calls) }
        assertTrue(has("init { // addTap(No())\n addFilter(shop.AFilter(0.1, f(2)))\n addValve(QPredicate(\"addTap(\"), BFilter<Int>(1)) }"))
        assertFalse(has("addValve(QPredicate(), BFilter()); addFilter(AFilter())"))
        assertFalse(has("addFilter(AFilter()"))
    }
}
