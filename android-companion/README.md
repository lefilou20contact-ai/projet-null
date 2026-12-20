# PROJECT: NULL Companion (Android)

Android companion app for Minecraft mod events.

## Features in version 0.2.0
- Android 8.0+ (API 26).
- Stores one personal ntfy.sh topic locally; only HTTPS on `ntfy.sh` and a simple topic name are accepted.
- Optional notification polling with WorkManager. Android checks periodically (minimum interval 15 minutes; battery optimizations can delay it).
- Notifications are opt-in and require the Android notification permission on Android 13+.
- No file browsing, no device control, no screen overlays, and no background monitoring beyond the scheduled network check.
- The first polling cycle initializes the last-seen message ID without replaying old notifications.

## Build
GitHub Actions builds a debug APK automatically. No local Android Studio setup is required.
