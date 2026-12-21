# PROJECT: NULL — Backrooms

PROJECT: NULL is a Minecraft 26.3 horror project. This repository is the assistant-owned development repository. The separate Mistral repository `penguin-backrooms` is not part of this work and must not be modified.

## Product requirements (release gates)

These are requirements, not optional ideas:

1. **Fabric edition**: a playable Minecraft Java 26.3 mod.
2. **Horizon edition**: a separately packaged Horizon content/WASM edition, validated against the exact Horizon nightly targeted by the player.
3. **Procedural liminal location**: an abandoned store generated as an entrance to connected Backrooms spaces; not a pre-made replacement world.
4. **Penguin entities**: original entities with stalking, pursuit, encounter logic and scare events.
5. **Original identity and menu**: PROJECT: NULL title/menu, textures, models, sounds, typography, settings and transitions.
6. **Multi-display experience**: required desktop companion capability. The app must enumerate available displays, open synchronized horror presentation windows on selected displays, recover from display changes, and provide clear controls. This is not a release-optional feature.
7. **Mobile companion**: required companion experience. Android APK is the native route. If installation is impossible, or on iOS, a mobile web/PWA route must provide the supported companion experience. The player can choose the web route on Android too.
8. **GitHub Actions**: reproducible build and validation workflows for each deliverable.

## Honest current status

| Area | Status |
|---|---|
| Fabric | Early source foundation; build/runtime still need verification |
| Store and Backrooms | Simple spawn-adjacent prototype, not natural world generation |
| Penguin AI and scare events | Not implemented yet |
| Custom menu/assets/audio | Not implemented yet |
| Horizon | Early WASM/content prototype; package build success does not prove in-game compatibility |
| Desktop multi-display companion | Not implemented yet |
| Android APK companion | Not implemented yet |
| Mobile web/PWA | Foundation being added; not yet connected to the game |
| End-to-end playtest | Not completed |

No release may be described as complete while a mandatory item above is missing or untested.

## Architecture and safety

- The Minecraft mod owns world state, encounters and game events.
- The desktop companion is a separate, clearly identified process. Multi-display windows are confined to the app's own windows and selected displays.
- The mobile companion communicates through an explicit pairing flow and local network session. The PWA is the fallback where native installation is unavailable.
- No hidden access to personal files, arbitrary file creation, shell execution, desktop locking, input capture, or interference with unrelated applications.
- All companion connections are visible, revocable and documented.

## Repository layout

- `src/main/`: Fabric mod.
- `horizon/`: Horizon package prototype.
- `companion/web/`: mobile web/PWA companion foundation.
- `docs/REQUIREMENTS.md`: detailed requirements and acceptance criteria.
- `.github/workflows/`: automated builds and source checks.

## Builds

Use GitHub Actions; local compilation is not required. Each artifact must be tested separately in its target runtime. A successful archive build is not proof of a successful in-game load.
