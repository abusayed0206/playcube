// Trusted Web Activity: the app opens https://playcube.sayed.app full-screen in Chrome,
// which provides Web Bluetooth. One codebase with the web setup page.
plugins {
    id("com.android.application")
}

android {
    namespace = "app.sayed.playcube"
    compileSdk = 35

    defaultConfig {
        applicationId = "app.sayed.playcube"
        minSdk = 26 // adaptive icon only, no bitmap fallbacks needed
        targetSdk = 35
        versionCode = (System.getenv("GITHUB_RUN_NUMBER") ?: "1").toInt()
        versionName = "0.1.${System.getenv("GITHUB_RUN_NUMBER") ?: "0"}"
    }

    signingConfigs {
        // CI writes keystore.jks from the ANDROID_KEYSTORE_B64 secret when it exists.
        create("release") {
            val ks = file("keystore.jks")
            if (ks.exists()) {
                storeFile = ks
                storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("ANDROID_KEY_ALIAS") ?: "playcube"
                keyPassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = if (file("keystore.jks").exists()) signingConfigs.getByName("release")
                            else signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation("com.google.androidbrowserhelper:androidbrowserhelper:2.5.0")
}
