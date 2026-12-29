// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// What the steps use: constants, functions and types of the files.
package shop.parts

import kotlin.math.round

const val GREETING = "Welcome"
const val TOTAL = "total"

/** A type of the files. */
data class Tier(val name: String) {
    fun upper(): String = name.uppercase()
}

fun Double.cents(): Double = round(this * 100) / 100
