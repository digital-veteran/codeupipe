// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.syntax.JsonReader
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class JsonReaderTest {
    @Test
    fun `JSON becomes the values of a Payload`() {
        assertEquals(
            mapOf("a" to listOf(1.0, -0.25, true, null), "b\n\u00e9" to emptyMap<String, Any?>(), "c" to 1e20),
            JsonReader.read(""" {"a": [1, -2.5e-1, true, null], "b\n\u00e9": {}, "c": 1e20} """),
        )
    }

    @Test
    fun `text that is not JSON is refused`() {
        for (text in listOf("", "{", "[1,]", "{\"a\" 1}", "{\"a\":1,\"a\":2}", "01", "\"a", "nul", "1 2", "{a: 1}", "\"\\x\"")) {
            assertFailsWith<IllegalArgumentException>(text) { JsonReader.read(text) }
        }
    }
}
