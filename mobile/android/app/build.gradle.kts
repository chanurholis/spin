import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.compose.compiler)
}

// The version is the desktop app's: both are released from the same Cargo.toml.
val appVersion = Regex("(?m)^version = \"(.+)\"").find(rootDir.resolve("../../Cargo.toml").readText())!!.groupValues[1]
val signing = Properties().apply {
    rootDir.resolve("keystore.properties").takeIf { it.exists() }?.inputStream()?.use(::load)
}

android {
    namespace = "io.github.chanurholis.spin"
    // Coil and Compose ask for the minor version.
    compileSdk {
        version = release(37) { minorApiLevel = 1 }
    }

    defaultConfig {
        applicationId = "io.github.chanurholis.spin"
        minSdk = 26
        targetSdk = 36
        versionName = appVersion
        // 0.4.3 is 4030, which leaves room for ten builds of one version.
        versionCode = appVersion.split(".").map { it.takeWhile(Char::isDigit).toInt() }.let { (a, b, c) -> (a * 10000 + b * 100 + c) * 10 }
        ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64") }
    }

    signingConfigs {
        if (!signing.isEmpty) {
            create("release") {
                storeFile = rootDir.resolve(signing.getProperty("storeFile"))
                storePassword = signing.getProperty("storePassword")
                keyAlias = signing.getProperty("keyAlias")
                keyPassword = signing.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        debug {
            // Beside the released app on one phone.
            applicationIdSuffix = ".debug"
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.findByName("release")
        }
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    lint {
        // Text only the phone has is English until it's translated, as on the desktop.
        disable += "MissingTranslation"
    }
}

// The core (mobile/core): its library for each kind of phone, and its Kotlin bindings.
// Cargo knows what changed, so both run every time and cost a second when nothing did.
// An IDE started from the Dock has no Cargo on its PATH.
val cargoPath = System.getProperty("user.home") + "/.cargo/bin" + File.pathSeparator + System.getenv("PATH")

val coreLibrary = tasks.register<Exec>("coreLibrary") {
    group = "build"
    description = "Builds the Rust core for each kind of phone."
    workingDir = rootDir.resolve("../core")
    environment("PATH", cargoPath)
    commandLine(
        "/usr/bin/env", "cargo", "ndk", "--platform", "26",
        "-t", "arm64-v8a", "-t", "armeabi-v7a", "-t", "x86_64",
        "-o", projectDir.resolve("src/main/jniLibs").path,
        "build", "--release", "--lib",
    )
}

val coreBindings = tasks.register<Exec>("coreBindings") {
    group = "build"
    description = "Writes the Rust core's Kotlin bindings."
    environment("PATH", cargoPath)
    commandLine("sh", rootDir.resolve("../tools/bindings.sh").path, "kotlin", projectDir.resolve("src/main/java").path)
}

tasks.named("preBuild") { dependsOn(coreLibrary, coreBindings) }

dependencies {
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.foundation)
    implementation(libs.compose.material3)
    implementation(libs.activity.compose)
    implementation(libs.core.ktx)
    implementation(libs.lifecycle.runtime.compose)
    implementation(libs.media3.exoplayer)
    implementation(libs.media3.exoplayer.hls)
    implementation(libs.media3.session)
    implementation(libs.coil.compose)
    implementation(libs.coil.network)
    implementation(libs.coroutines.android)
    implementation(libs.jna) { artifact { type = "aar" } }
}
