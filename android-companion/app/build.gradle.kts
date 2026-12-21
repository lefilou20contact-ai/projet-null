plugins {
    id("com.android.application")
}

android {
    namespace = "com.filou.projectnull"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.filou.projectnull"
        minSdk = 26
        targetSdk = 35
        versionCode = 3
        versionName = "0.3.0"
    }
}

dependencies {
    implementation("com.squareup.okhttp3:okhttp:4.12.0")
}