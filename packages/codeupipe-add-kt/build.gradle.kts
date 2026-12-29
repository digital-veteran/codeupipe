// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
plugins {
    kotlin("jvm")
    application
}

dependencies {
    implementation(project(":codeupipe-kt"))
    implementation(project(":codeupipe-syntax-kt"))
    implementation("org.yaml:snakeyaml:2.7")
}

application {
    applicationName = "cup-add"
    mainClass = "codeupipe.add.MainKt"
}
