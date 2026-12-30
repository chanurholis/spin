buildscript {
    dependencies {
        // The Android plugin compiles Kotlin itself, with the version it finds here.
        classpath(libs.kotlin.gradle)
    }
}

plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.compose.compiler) apply false
}
