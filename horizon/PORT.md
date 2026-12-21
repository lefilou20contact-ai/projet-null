# PROJECT: NULL — Horizon port

This is an independent Rust/WASM implementation for Horizon. Fabric is a behaviour reference, not source to copy: Horizon has a different runtime and API.

## Scope

The Horizon edition is intended to reach feature parity with the Fabric edition where the Horizon SDK permits it. The mobile companion and multi-display desktop companion remain mandatory release requirements, not optional extras. They are separate companion applications and must communicate through an authenticated, consent-based protocol.

## Behaviour and port status

| Player-visible behaviour | Evidence / reference | Horizon implementation | Status |
|---|---|---|---|
| PROJECT: NULL identity and welcome message on world join | Existing Horizon Rust hook | `player_logged_in` sends a themed welcome | coded; build previously passed |
| Abandoned store entrance and Backrooms passage | Fabric prototype behaviour | Needs a server-side world/block placement hook or supported structure system | blocked pending SDK hook discovery |
| Manual generation command | Fabric prototype command `/projectnull generate` | Needs command registration and safe server-side world edits | blocked pending SDK hook discovery |
| Status/help/ping commands | Fabric prototype commands | Needs command registration | blocked pending SDK hook discovery |
| Custom blocks and visual assets | Horizon content files | Existing registry/content package; custom artwork still incomplete | partial |
| Penguin entity and stalking/pursuit behaviour | Required PROJECT: NULL design | Needs entity/AI hooks and entity registration | blocked pending SDK hook discovery |
| Horror ambience and events | Required PROJECT: NULL design | Needs client audio/render/event hooks | blocked pending SDK hook discovery |
| Dedicated PROJECT: NULL menu and archive screen | Fabric prototype screens; user wants a distinctive horror menu | Needs supported screen/UI API | blocked pending SDK hook discovery |
| Zoom key | Fabric prototype | Needs client key mapping and camera/FOV API | blocked pending SDK hook discovery |
| Desktop companion server | Existing Node.js WebSocket prototype | Must be connected to Horizon game events; no arbitrary host access | partial; protocol server exists, game bridge missing |
| Multi-display horror companion windows | Mandatory user requirement | Requires a controlled desktop companion UI with explicit display selection | not implemented |
| Android companion | Mandatory user requirement | Android WebSocket client exists; game server bridge still missing | partial |
| Browser/PWA fallback and iOS-compatible web experience | Mandatory fallback requirement | PWA client exists; secure WebSocket deployment and real pairing test still needed | partial |

## Safety and compatibility boundaries

- No arbitrary inspection or modification of personal files, shell execution, clipboard access, keyboard injection, or disruptive host control.
- Horror effects stay inside Minecraft and explicitly paired companion clients.
- Companion pairing is time-limited and single-use; production transport must use authenticated encryption.
- Multi-display support means user-selected companion windows, not silently taking over displays.
- Never mark a behaviour done from a successful package build alone. It needs a meaningful test and, for game integration, an in-game play test.

## Next implementation gates

1. Discover exact hooks/types from the pinned Horizon SDK for commands, world edits, client screens/input/render/audio, and entity AI.
2. Port one small vertical slice at a time, with Rust rule tests and SDK checks.
3. Connect the Horizon game process to the existing companion protocol using a narrow event bridge.
4. Implement and test the multi-display desktop UI and Android/PWA pairing.
5. Play-test the .hmod in an isolated Horizon instance before calling features complete.
