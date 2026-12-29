plugins {
    id("com.android.application")
}

android {
    namespace = "app.avatype"
    compileSdk = 36

    defaultConfig {
        applicationId = "app.avatype"
        minSdk = 26
        // Deliberately 34 for now; see "targetSdk" in
        // apps/android/README.md. Raising to 35 enforces
        // edge-to-edge on Android 15 and needs insets handling
        // plus device/emulator visual verification first.
        targetSdk = 34
        versionCode = 6
        versionName = "0.4.0"
        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
    }

    buildTypes {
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
    // core-ktx 1.19+ requires compileSdk 37, whose platform is not
    // released yet; 1.18.0 is the last release for compileSdk 36.
    implementation("androidx.core:core-ktx:1.18.0")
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
