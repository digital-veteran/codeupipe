# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""The pricing example in Kotlin, and the one with an async step, live and compiled, for examples.py."""

import os
import shutil

_DRIVER = """fun main() {{
    val result = pricing.run(pricing.PricingData(price = {price}, qty = {qty}.0))
    println("result:   " + mapOf("price" to result.price, "qty" to result.qty, "bulk" to result.bulk).toSortedMap())
}}
"""
_ASYNC_DRIVER = """suspend fun main() {{
    // No step names the key "qty".
    val input = pricing.PricingAsyncData(price = {price}, tier = "gold", cupOther = mapOf("qty" to {qty}))
    val result = pricing.runAsync(input)
    val fields = mapOf("price" to result.price, "rate" to result.rate, "tier" to result.tier)
    println("result:   " + (result.cupOther + fields).toSortedMap())
}}
"""
_BUILD = """plugins {
    kotlin("jvm")
    application
}

application {
    applicationName = "cupexample"
    mainClass = "MainKt"
}
"""


# cup: allow-plain the pricing example of one language, for the script examples.py
def languages(tools):
    gradle = shutil.which("gradle") or "gradle"
    script = ".bat" if os.name == "nt" else ""

    def build(root, *tasks):
        return tools.output([gradle, "--quiet", "--console=plain", "-p", root, *tasks])

    def compiled(work, sources, pipeline, main):
        """What the compiled form prints. ``main`` is the file that runs it."""
        build(tools.REPO, ":codeupipe-compile-kt:installDist")
        compiler = tools.REPO / "packages/codeupipe-compile-kt/build/install/codeupipe-compile/bin" / f"codeupipe-compile{script}"
        settings = (tools.REPO / "settings.gradle.kts").read_text(encoding="utf-8").split("rootProject.name")[0]
        tools.write(work / "settings.gradle.kts", settings + 'rootProject.name = "cupexample"\n')
        tools.write(work / "build.gradle.kts", _BUILD)
        source = work / "src/main/kotlin"
        tools.write(source / "Main.kt", main)
        examples = tools.REPO / "packages/codeupipe-kt/examples"
        tools.output([compiler, *(examples / name for name in sources), pipeline, "--package", "pricing",
                      "--out", source / "Pricing.kt"])
        build(work, "installDist")
        return tools.output([work / "build/install/cupexample/bin" / f"cupexample{script}"])

    def kotlin(work):
        live = build(tools.REPO, ":codeupipe-kt:pricing")
        main = _DRIVER.format(price=tools.PRICE, qty=tools.QTY)
        return live, compiled(work, ["pricing"], "PricingPipeline", main)

    def kotlin_async(work):
        live = build(tools.REPO, ":codeupipe-kt:pricingAsync")
        main = _ASYNC_DRIVER.format(price=tools.PRICE, qty=tools.QTY)
        return live, compiled(work, ["pricing", "pricingasync"], "PricingAsyncPipeline", main)

    return {"kotlin": kotlin, "kotlin-async": kotlin_async}
