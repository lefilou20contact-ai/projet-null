# Release gates — PROJECT: NULL

A green CI build is necessary but not sufficient.

| Deliverable | Build gate | Runtime gate |
|---|---|---|
| Fabric | Gradle build + metadata validation | Load in Minecraft 26.3, create world, enter generated store |
| Horizon | WASM build + .hmod check | Load on the exact Horizon nightly; inspect runtime log |
| Desktop companion | Package build | 1/2/3 display and hot-plug tests |
| Android APK | Gradle assembleDebug | Install, pair, receive event, revoke |
| Web/PWA | JSON/asset validation | Android and iOS browser pairing tests |
| Penguin encounters | Java tests | Idle/stalk/chase/lose-target/cooldown in world |
| Menu/assets | Resource validation | Screenshots and audio playback in game |

Do not label any gate complete based only on source files existing or an artifact uploading.
