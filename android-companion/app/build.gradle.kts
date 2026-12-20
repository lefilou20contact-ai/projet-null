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
        versionCode = 2
        versionName = "0.2.0"
    }
}

dependencies {
    implementation("androidx.work:work-runtime:2.10.1")
}
