// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The runtime needs only the standard library of Kotlin.
plugins {
    kotlin("jvm")
}

val examples: SourceSet by sourceSets.creating {
    kotlin.srcDir("examples")
    compileClasspath += sourceSets.main.get().output
    runtimeClasspath += sourceSets.main.get().output
}
configurations["examplesImplementation"].extendsFrom(configurations.implementation.get())

for ((task, main) in mapOf("pricing" to "pricing.MainKt", "pricingAsync" to "pricingasync.MainKt")) {
    tasks.register<JavaExec>(task) {
        description = "Runs the example $task."
        classpath = examples.runtimeClasspath
        mainClass = main
    }
}
tasks.test { classpath += examples.output }
dependencies { testImplementation(examples.output) }
