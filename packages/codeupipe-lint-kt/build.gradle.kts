// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
plugins {
    kotlin("jvm")
    application
}

dependencies {
    implementation(project(":codeupipe-kt"))
    implementation(project(":codeupipe-syntax-kt"))
}

application {
    applicationName = "codeupipe-lint"
    mainClass = "codeupipe.lint.MainKt"
}
