# PROJECT: NULL — detailed requirements and acceptance criteria

## 1. Game and world
- Target Minecraft Java 26.3.
- Fabric and Horizon deliverables remain separate and must not be confused.
- The abandoned store is a generated structure/encounter entrance, not a pre-created Backrooms world.
- Generation must avoid overwriting existing player builds and must be deterministic per world seed.
- Backrooms spaces connect through navigable passages; future level pools support variation, secrets and environmental storytelling.

Acceptance: create a new test world, locate the generated entrance, enter it, traverse connected rooms, save/reload, and verify no duplicate or destructive regeneration.

## 2. Penguin encounters
- Original penguin entity with idle, investigate, stalk, chase, lose-target and cooldown states.
- Scare events are authored game events, not uncontrolled OS actions.
- Difficulty and encounter frequency are configurable.
- Multiplayer authority stays server-side; clients receive synchronized presentation events.

Acceptance: automated state-transition tests plus a manual world test; no repeated event spam or stuck pursuit.

## 3. PROJECT: NULL identity
- Custom title/menu, logo, typography, textures, sounds, transitions and settings.
- Menu communicates a mysterious in-world terminal/software identity rather than a vanilla menu reskin.
- Assets are original or properly licensed.

Acceptance: screenshots/video of menu and settings in the target runtime; no missing-asset warnings.

## 4. Required desktop multi-display companion
- Desktop companion is a required release component, not a toggleable deliverable.
- Detect connected displays and their work areas; support one, two or more displays.
- Open synchronized companion presentation windows on configured displays.
- React safely to display connect/disconnect and resolution changes.
- Provide visible pairing/status and a clear stop/close control.
- Windows are owned by the companion and cannot cover/lock the desktop without user control; no interaction with unrelated apps.

Acceptance: tests with 1, 2 and 3 displays where available, display hot-plug/reconfiguration, synchronized event delivery, and clean shutdown.

## 5. Required mobile companion
- Android APK is the native companion.
- Mobile web/PWA is a required fallback for Android users unable to install the APK and for iOS.
- Android web fallback must remain available; native app is not the only supported path.
- Pairing uses an explicit short-lived code/QR and local network session.
- The phone can receive synchronized events and expose companion controls/status.
- Explain browser limitations honestly; never claim browser APIs equal native Android capabilities.

Acceptance: Android APK installation/connection test, Android PWA test, iOS Safari PWA/web test, disconnect/reconnect test.

## 6. Networking and privacy
- Pairing is explicit; session secrets are short-lived and not committed.
- No cloud account is required for local pairing.
- No arbitrary filesystem browsing/writes, shell execution, clipboard scraping, keystroke capture, or control of unrelated apps.
- Provide disconnect/revoke controls and document network ports/data exchanged.

## 7. CI and release gates
- Fabric build and artifact validation.
- Horizon package build and target-runtime compatibility validation.
- Android APK build and artifact validation.
- Web/PWA static validation.
- Desktop companion build and multi-display test plan.
- A release is blocked while any mandatory deliverable is absent or untested.
