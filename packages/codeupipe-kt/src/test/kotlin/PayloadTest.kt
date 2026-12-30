// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.KeyPredicate
import codeupipe.KeyType
import codeupipe.Payload
import org.junit.jupiter.api.Timeout
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotEquals
import kotlin.test.assertSame
import kotlin.test.assertTrue

class PayloadTest {
    @Test
    fun `get gives the value, the default for an absent key, and null for a null value`() {
        val payload = Payload("a" to 1, "none" to null)
        assertEquals(1.0, payload.get("a"))
        assertEquals(null, payload.get("b"))
        assertEquals("x", payload.get("b", "x"))
        assertEquals(null, payload.get("none", "x"))
        assertTrue(payload.has("none"))
        assertFalse(payload.has("b"))
    }

    @Test
    fun `a write changes the payload and gives it back`() {
        val payload = Payload()
        assertSame(payload, payload.insert("a", 1).insert("b", 2).remove("a").remove("a"))
        assertSame(payload, payload.merge(Payload("b" to 3, "c" to null)))
        assertEquals(mapOf("b" to 3.0, "c" to null), payload.toDict())
    }

    @Test
    fun `a number is a Double, also in a list and in a map`() {
        val payload = Payload("n" to 1L, "f" to 0.5f, "list" to listOf(1, listOf(2)), "map" to mapOf("a" to 1.toShort()))
        assertEquals(1.0, payload.get("n"))
        assertEquals(0.5, payload.get("f"))
        assertEquals(listOf(1.0, listOf(2.0)), payload.get("list"))
        assertEquals(mapOf("a" to 1.0), payload.get("map"))
        assertNotEquals<Any?>(1.0, Payload("b" to true).get("b"))
    }

    @Test
    fun `a value with no number to change is kept as it is`() {
        val list = listOf("a", listOf(1.5), null)
        assertSame(list, Payload("list" to list).get("list"))
    }

    @Test
    @Timeout(10, threadMode = Timeout.ThreadMode.SEPARATE_THREAD)
    fun `a deep value takes a short time`() {
        var given: Any? = 1
        var wanted: Any? = 1.0
        repeat(200) {
            given = if (it % 2 == 0) listOf("a", given) else mapOf("a" to "a", "b" to given)
            wanted = if (it % 2 == 0) listOf("a", wanted) else mapOf("a" to "a", "b" to wanted)
        }
        assertEquals(wanted, Payload("deep" to given).get("deep"))
    }

    @Test
    fun `the map of the caller and a copy are separate`() {
        val given = mutableMapOf<String, Any?>("a" to 1.0)
        val payload = Payload(given)
        given["a"] = 2.0
        val copy = payload.withTrace("t").copy()
        copy.insert("a", 3)
        val dict = payload.toDict()
        payload.insert("b", 1)
        assertEquals(mapOf<String, Any?>("a" to 1.0), dict)
        assertEquals(3.0, copy.get("a"))
        assertEquals("t", copy.traceId)
        assertEquals("", Payload().traceId)
    }

    @Test
    fun `a KeyPredicate knows each type`() {
        val payload = Payload(
            "null" to null, "boolean" to true, "number" to 1, "string" to "", "list" to listOf(1), "map" to mapOf("a" to 1),
        )
        val types = KeyType.entries - KeyType.ANY
        for (type in types) {
            val found = types.filter { KeyPredicate(it.name.lowercase(), type).test(payload) }
            assertEquals(listOf(type), found)
            assertFalse(KeyPredicate("absent", type).test(payload))
            assertTrue(KeyPredicate(type.name.lowercase()).test(payload))
        }
        assertFalse(KeyPredicate("absent").test(payload))
    }
}
