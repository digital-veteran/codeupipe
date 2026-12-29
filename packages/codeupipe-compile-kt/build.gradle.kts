// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
plugins {
    kotlin("jvm")
    application
}

dependencies {
    implementation(project(":codeupipe-kt"))
    implementation(project(":codeupipe-syntax-kt"))
}

// The pipelines that the tests compile, and the modules that come from them.
kotlin {
    sourceSets.test { kotlin.srcDirs("src/test/fixtures", "src/test/expected") }
}

application {
    applicationName = "codeupipe-compile"
    mainClass = "codeupipe.compile.MainKt"
}
