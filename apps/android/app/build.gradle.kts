plugins {
    id("com.android.application")
}

android {
    namespace = "app.avatype"
    compileSdk = 37
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "app.avatype"
        minSdk = 26
        // Android 17 (absorbed from PR #23). Edge-to-edge insets
        // are applied in MainActivity, ShareActivity and the IME
        // input view; see "targetSdk 37" in apps/android/README.md.
        targetSdk = 37
        // 12 for 0.5.5: signed-over-signed upgrade over 0.5.3 (10);
        // 11 was reserved for the in-flight 0.5.4.
        versionCode = 12
        versionName = "0.5.5"
        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
    }

    buildTypes {
        debug {
            // Separate testing app (app.avatype.debug, "AvaType
            // Debug") that installs alongside the signed release
            // instead of colliding with it: same applicationId with
            // a different (debug) certificate is what blocked
            // install-over-previous. Its IME is likewise a distinct
            // entry; enable the one matching the build you test.
            applicationIdSuffix = ".debug"
        }
        release {
            isMinifyEnabled = false
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    packaging {
        resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
    }
}

dependencies {
implementation("androidx.core:core-ktx:1.20.0")
    implementation("androidx.appcompat:appcompat:1.8.0")
    // JVM unit tests for the pure locale/history logic only.
    testImplementation("junit:junit:4.13.2")
}

// AGP 9 built-in Kotlin: compiler options live outside the android block.
kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}
