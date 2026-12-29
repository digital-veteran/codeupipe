// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.jetbrains.kotlin.gradle.dsl.KotlinJvmProjectExtension

plugins {
    kotlin("jvm") apply false
}

subprojects {
    group = "codeupipe"
    version = "0.1.0"
    plugins.withId("org.jetbrains.kotlin.jvm") {
        extensions.configure<KotlinJvmProjectExtension> {
            compilerOptions {
                jvmTarget = JvmTarget.JVM_17
                allWarningsAsErrors = true
            }
        }
        tasks.withType<JavaCompile> { options.release = 17 }
        dependencies { "testImplementation"(kotlin("test")) }
        tasks.withType<Test> { useJUnitPlatform() }
    }
}
