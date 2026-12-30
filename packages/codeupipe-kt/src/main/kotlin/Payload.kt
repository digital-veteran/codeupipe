// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/**
 * Payload carries the data of a run: keys, which are strings, and values.
 *
 * A value has a shape of JSON: null, a Boolean, a Double, a String, a List or a Map. A number of another type is kept
 * as a Double, also in a list and in a map: JSON has one number type.
 *
 * A write (insert, remove, merge, withTrace) changes the payload and gives it back, so writes chain. [copy] gives a
 * payload of its own.
 *
 *     val payload = Payload("price" to 100, "qty" to 12)
 *     val price = payload.get("price") as? Double ?: 0.0
 */
class Payload(data: Map<String, Any?> = emptyMap()) : PipelineData<Payload>, Stamped {
    constructor(vararg data: Pair<String, Any?>) : this(data.toMap())

    private val data = HashMap<String, Any?>()
    private val stamps = ArrayList<String>()

    /** The id of the run that this data is of. It is "" until it is set. */
    var traceId: String = ""
        private set

    /** The label of each step that ran, when lineage is on. */
    val lineage: List<String> get() = stamps.toList()

    init {
        for ((key, value) in data) insert(key, value)
    }

    /** The value, or [default] when the key is absent. A key can hold null; [has] tells the two apart. */
    fun get(key: String, default: Any? = null): Any? {
        val found = data[key]
        return if (found != null || data.containsKey(key)) found else default
    }

    /** The key is there, also with a null value. */
    fun has(key: String): Boolean = data.containsKey(key)

    fun insert(key: String, value: Any?): Payload {
        data[key] = shaped(value)
        return this
    }

    fun remove(key: String): Payload {
        data.remove(key)
        return this
    }

    /** Writes each key of [other] into this payload. */
    fun merge(other: Payload): Payload {
        data.putAll(other.data)
        return this
    }

    /** A payload of its own. The lists and the maps in it are shared: do not change them in place. */
    override fun copy(): Payload {
        val out = Payload()
        out.data.putAll(data)
        out.traceId = traceId
        out.stamps.addAll(stamps)
        return out
    }

    fun toDict(): Map<String, Any?> = HashMap(data)

    fun withTrace(id: String): Payload {
        traceId = id
        return this
    }

    /** Used by the Pipeline, when lineage is on. */
    override fun stamp(label: String) {
        stamps.add(label)
    }

    override fun toString(): String = "Payload($data)"

    private companion object {
        // One number type, as JSON has. A list or a map with nothing to change is kept, and not copied.
        fun shaped(value: Any?): Any? = when (value) {
            is Double, is String, is Boolean, null -> value
            is Number -> value.toDouble()
            is List<*> -> shapedList(value)
            is Map<*, *> -> shapedMap(value)
            else -> value
        }

        fun shapedList(value: List<*>): List<Any?> {
            var out: ArrayList<Any?>? = null
            for ((at, item) in value.withIndex()) {
                val shaped = shaped(item)
                if (shaped !== item) (out ?: ArrayList<Any?>(value).also { out = it })[at] = shaped
            }
            return out ?: value
        }

        fun shapedMap(value: Map<*, *>): Map<Any?, Any?> {
            var out: LinkedHashMap<Any?, Any?>? = null
            for ((key, item) in value) {
                val shaped = shaped(item)
                if (shaped !== item) (out ?: LinkedHashMap<Any?, Any?>(value).also { out = it })[key] = shaped
            }
            @Suppress("UNCHECKED_CAST")
            return out ?: value as Map<Any?, Any?>
        }
    }
}
