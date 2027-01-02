plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "os.a.harness"
    compileSdk = 37
    buildToolsVersion = "36.0.0"
    ndkVersion = "28.2.13676358"

    defaultConfig {
        applicationId = "os.a.harness"
        minSdk = 31
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += "arm64-v8a" }
    }

    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
        }
        release {
            optimization { enable = true }
            signingConfig = signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }

    sourceSets {
        for (type in listOf("debug", "release")) {
            getByName(type) {
                kotlin.directories.add(layout.buildDirectory.dir("rust/$type/kotlin").get().asFile.path)
                jniLibs.directories.add(layout.buildDirectory.dir("rust/$type/jniLibs").get().asFile.path)
            }
        }
    }
}

dependencies {
    implementation(project(":ui-kit"))
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.foundation)
    implementation(libs.activity.compose)
    implementation(variantOf(libs.jna) { artifactType("aar") })
}
