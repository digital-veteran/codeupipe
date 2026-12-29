// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** The label of a step: the name of its class. State and Hooks report a step by it. A class with no name gives "anonymous". */
internal fun labelOf(step: Any): String {
    val name = step.javaClass.name.substringAfterLast('.')
    // A function has its class in the place of a name: "MainKt$main$1", or "MainKt$$Lambda/0x..".
    val label = name.substringAfterLast('$').substringBefore('/')
    return if (label.isEmpty() || label[0].isDigit() || "\$\$Lambda" in name) "anonymous" else label
}
