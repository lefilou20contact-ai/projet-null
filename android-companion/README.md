# PROJECT: NULL Companion (Android)

Android native companion for the local PROJECT: NULL protocol.

## Version 0.3.0 — experimental WebSocket client
- Android 8.0+ (API 26).
- Connects to the desktop companion WebSocket address (ws:// or wss://).
- Numeric pairing code sent in a project-null/1 hello message.
- Receives allowed events and can acknowledge them.
- Manual disconnect and locally saved server address.
- No access to personal files, system commands or screen capture.

## Current limitations
The Android client is implemented, but the desktop WebSocket server is not yet present in the repository. Pairing therefore cannot yet complete against the game. ws:// is unencrypted and should only be used on a trusted local network. The final version should prefer TLS or robust session authentication.

## Build
GitHub Actions builds a debug APK automatically. No local Android Studio setup is required.
