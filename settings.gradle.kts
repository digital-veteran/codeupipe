// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// One Gradle build for the Kotlin packages and their conformance runner. The root of the repository is not a package.
pluginManagement {
    repositories {
        gradlePluginPortal()
        mavenCentral()
    }
    plugins {
        kotlin("jvm") version "2.2.21"
    }
}

dependencyResolutionManagement {
    repositories { mavenCentral() }
}

rootProject.name = "codeupipe-kotlin"

for (name in listOf("codeupipe-kt", "codeupipe-syntax-kt", "codeupipe-lint-kt", "codeupipe-compile-kt", "codeupipe-add-kt")) {
    include(name)
    project(":$name").projectDir = file("packages/$name")
}
include("runner")
project(":runner").projectDir = file("conformance/runners/kotlin")
