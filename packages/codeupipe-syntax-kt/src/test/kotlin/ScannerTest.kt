// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.syntax.Declarations
import codeupipe.syntax.Kind
import codeupipe.syntax.Scanner
import codeupipe.syntax.Source
import codeupipe.syntax.SyntaxError
import codeupipe.syntax.Tokenizer
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class ScannerTest {
    private fun tokens(text: String) = Tokenizer.read("a.kt", text).tokens.dropLast(1).map { it.text }

    private fun scan(text: String): Pair<Source, Declarations> {
        val source = Tokenizer.read("a.kt", text)
        return source to Scanner(source).file()
    }

    @Test
    fun `a file becomes tokens`() {
        assertEquals(listOf("a", "?.", "b", "!in", "1", "..", "2.5e-3", "as?", "T", "!", "inner"), tokens("a?.b !in 1..2.5e-3 as? T !inner"))
        assertEquals(listOf("'\\''", "`a b`", "0xE", "+", "1L"), tokens("'\\'' `a b` 0xE+1L"))
        assertEquals(listOf("x"), tokens("/* a /* b */ c */ x // y"))
        assertEquals(listOf("\"\"\"a \"b\" \"\"\"\"", "x"), tokens("\"\"\"a \"b\" \"\"\"\" x"))
    }

    @Test
    fun `a string with values has the code of the values`() {
        assertEquals(listOf("\"a $", "b", " ", "\${", "c", "(", "\"d\"", ")", "}", "\""), tokens("\"a \$b \${c(\"d\")}\""))
        val source = Tokenizer.read("a.kt", "\"\${x}\" + 1")
        assertEquals(5, source.after(0))
        assertEquals(Kind.TEMPLATE, source.at(4).kind)
        assertEquals(listOf("\"5\$ \\\$a\""), tokens("\"5\$ \\\$a\""))
    }

    @Test
    fun `a string with dollars before it needs as many for a value`() {
        assertEquals(listOf("$$\"costs $5 \$a $$", "b", " $", "\${", "c", "}", "\""), tokens("$$\"costs $5 \$a $\$b $\${c}\""))
        val raw = "$$\"\"\"{\"\${\": 1}\"\"\""
        assertEquals(listOf(raw, "x"), tokens("$raw x"))
    }

    @Test
    fun `a mark of the encoding is not code`() {
        assertEquals("shop", scan("\uFEFFpackage shop\nclass A").second.packageName)
    }

    @Test
    fun `code that is not complete is read to its end`() {
        for (text in listOf("fun a<", "fun a<b", "fun `a`<b\nval c = 1", "class A { constructor }", "class", "val", "@", "import", "fun f(")) {
            try {
                scan(text)
            } catch (_: SyntaxError) {
                // A bracket that has no end.
            }
        }
    }

    @Test
    fun `an end that is missing has a place`() {
        for ((text, place) in mapOf("a\n (b" to "2:2", "\"a\n\"" to "1:1", " /* a" to "1:2", "(a]" to "1:3", "a}" to "1:2", "\"\${a\"" to "1:5")) {
            val error = assertFailsWith<SyntaxError>(text) { Tokenizer.read("a.kt", text) }
            assertEquals(place, "${error.line}:${error.col}", text)
        }
    }

    @Test
    fun `the declarations of a file`() {
        val (source, file) = scan(
            """
            @file:Suppress("A")
            package shop.steps

            import codeupipe.Filter
            import codeupipe.Payload as P

            private const val RATE = 0.1
            val total: Double
                get() = 2.0
            val Payload.price get() = 1
            typealias Prices = Map<String, Double>
            internal suspend fun <T> List<T>.pick(at: Int = 1, vararg more: (Int) -> Unit): T? =
                this
                    .get(at)
            fun plain() { if (a) b }
            @Deprecated("x") data class Order(val price: Double, var qty: Double = 1.0) : PipelineData<Order>, Base(1) by x {
                override fun copy(): Order = Order(price, qty)
                companion object { const val KEY = "a" }
                init { a() }
                constructor() : this(1.0) { b() }
                class Inner
            }
            object Plain : shop.Filter
            enum class Tier { GOLD, SILVER { fun x() = 1 }; fun name() = 1 }
            fun interface One { fun one() }
            """.trimIndent(),
        )
        assertEquals("shop.steps", file.packageName)
        assertEquals(listOf("Filter" to "codeupipe.Filter", "P" to "codeupipe.Payload"), file.imports.map { it.name to it.path })
        assertEquals(listOf("RATE", "total", "price"), file.variables.map { it.name })
        assertEquals(listOf(true, false, false), file.variables.map { it.isConstant })
        assertEquals(listOf("pick", "plain"), file.functions.map { it.name })
        val pick = file.functions[0]
        assertEquals(listOf("internal", "suspend"), pick.modifiers)
        assertEquals("List<T>", source.code(pick.receiver))
        assertEquals("T?", source.code(pick.result))
        assertEquals("this .get(at)", source.line(pick.body!!))
        assertEquals(listOf("at" to "Int", "more" to "(Int) -> Unit"), pick.parameters.map { it.name to source.code(it.type) })
        assertEquals("1", source.code(pick.parameters[0].value))
        assertEquals(listOf("Order", "Plain", "Tier", "One"), file.types.map { it.name })
        val order = file.types[0]
        assertEquals(listOf("PipelineData", "Base"), order.supertypes.map { it.name })
        assertEquals(listOf("price", "qty"), order.parameters.map { it.name })
        assertEquals(listOf("Companion", "Inner"), order.types.map { it.name })
        assertEquals("KEY", order.types[0].variables[0].name)
        assertEquals("a()", source.code(order.initializers.single()))
        assertEquals("b()", source.code(order.constructors.single().body!!))
        assertEquals("shop.Filter", source.code(file.types[1].supertypes[0].all))
        assertEquals(listOf("name"), file.types[2].functions.map { it.name })
        assertEquals("Prices", file.aliases.single().name)
        assertEquals("typealias Prices = Map<String, Double>", source.code(file.aliases.single().all))
    }

    @Test
    fun `an expression ends with its line, unless the code goes on`() {
        fun first(text: String): String {
            val source = Tokenizer.read("a.kt", text)
            return source.line(codeupipe.syntax.Range(0, Scanner(source).afterExpression(0, source.tokens.size - 1)))
        }
        assertEquals("a", first("a\nb"))
        assertEquals("a ?: b", first("a\n  ?: b\nc"))
        assertEquals("a + b", first("a +\n b\nc"))
        assertEquals("a .b { c }", first("a\n .b { \n c\n }\nd"))
        assertEquals("a!!", first("a!!\nb"))
        assertEquals("f(1, 2)", first("f(1,\n2), 3"))
        assertEquals("mapOf<String, Any?>(a)", first("mapOf<String, Any?>(a), 3"))
        assertEquals("a < b", first("a < b, c > d"))
        assertEquals("if (a) b else c", first("if (a)\n b\nelse\n c\nd"))
        assertEquals("when (a) { b }", first("when (a)\n{ b }\nc"))
        assertEquals("try { a } catch (e: E) { b } finally { c }", first("try { a }\ncatch (e: E) { b }\nfinally { c }\nd"))
        assertEquals("a * b", first("a *\n b\nc"))
        assertEquals("f(a)", first("f(a)\nb"))
    }
}
