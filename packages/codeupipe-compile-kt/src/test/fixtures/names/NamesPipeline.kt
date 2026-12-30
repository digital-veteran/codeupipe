// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Names that hide other names, and code that is easy to read in a wrong way.
package names

import codeupipe.*
import names.lib.*

const val RATE = "rate"
const val LOW = "low"

object Fields {
    const val TOTAL = "total"
}

sealed interface Shape

data class Square(val side: Double) : Shape

data class Circle(val radius: Double) : Shape

typealias Row = Map<String, Any?>

val SIZES = mapOf<String, Any?>("s" to 1, "m" to 2)

private fun size(shape: Shape): Double = when (shape) {
    is Square -> shape.side
    is Circle -> shape.radius * 2
}

class ReadFilter(private val key: String = "note", private val factor: Int = 1) : Filter {
    override fun call(payload: Payload) {
        if (!payload.has("rate")) return
        payload.insert(Fields.TOTAL, 2 /* times */ * factor) // The value is "2 * factor".
        payload.insert("plain", /* one */ 1 /* and only */)
        payload.insert(key, "kept")
        payload.insert($$"a$b", $$"x$y")
    }
}

class HideFilter : Filter {
    override fun call(payload: Payload) {
        // These have the names of constants of the file, and other types.
        for ((RATE, n) in listOf(1 to "a")) payload.insert("first", RATE)
        listOf(2).forEachIndexed { at, LOW -> payload.insert("second", LOW) }
    }
}

class LevelFilter : Filter {
    override fun call(payload: Payload) {
        val low = payload.get(RATE)
        payload.insert(RATE, RATE)
        payload.insert("level", when (low) { LOW -> 0; RATE -> 1; else -> 2 })
        payload.insert("isOpen", true)
        payload.insert("open", 1)
    }
}

class SizeFilter : Filter {
    override fun call(payload: Payload) {
        val row: Row = SIZES
        payload.insert("sizes", row.size)
        payload.insert("size", size(Circle(1.5)) + size(Square(1.0)))
        payload.insert("day", java.time.Duration.ofDays(1).toHours())
        payload.insert("deep", deep(40))
    }

    private fun deep(levels: Int): Any? {
        var value: Any? = 1
        repeat(levels) { value = if (it % 2 == 0) listOf(value) else mapOf("in" to value) }
        return value
    }
}

class NamesPipeline : Pipeline() {
    init {
        addFilter(ReadFilter(factor = 3))
        addFilter(HideFilter())
        addFilter(LevelFilter())
        addFilter(MarkFilter(MARK))
        addFilter(names.other.MarkFilter())
        addFilter(SizeFilter())
    }
}
