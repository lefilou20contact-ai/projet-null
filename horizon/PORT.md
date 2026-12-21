# PROJECT: NULL — Horizon port

This is an independent Rust/WASM implementation for Horizon. Fabric is a behaviour reference, not source to copy: Horizon has its own Rust API.

## Scope

The Horizon edition is intended to reach feature parity with the Fabric edition where the Horizon SDK permits it. The mobile companion and multi-display desktop companion remain mandatory release requirements, not optional extras. They are separate companion applications and must communicate through an authenticated, consent-based protocol.

## Port status

| Fabric feature / requirement | Horizon route identified | Current Horizon status |
|---|---|---|
| Join-world welcome message | `player_logged_in` | Implemented in Rust; earlier Horizon package build passed |
| Hold-to-zoom on a configurable key | `register`, `client_tick_post`, `zoom`, `mouse_scrolling` | Ported into `horizon/rust/src/lib.rs`; unit tests added; latest CI compile still pending |
| `/projectnull help`, `status`, `ping`, `generate` | `register_commands`, `registered_player_command`, `ServerHost` | API identified; implementation pending |
| Abandoned store entrance and Backrooms passage | `ServerHost::edit_blocks`, structure templates and data-driven worldgen | API routes identified; generation logic still to port |
| Custom blocks and visual assets | Content mod registries, block models, blockstates, item models and language files | Existing Horizon content definitions are present; final custom textures and models are incomplete |
| Penguin entity and stalking/pursuit behaviour | Entity registration, `EntityPart`, goal/AI APIs, spawn hooks | API route identified; implementation pending |
| Horror ambience and events | Sound hooks and client audio host methods | API route identified; implementation pending |
| PROJECT: NULL menu and archive screen | Screen hooks, overlay screen API, draw contexts and key mappings | API route identified; distinctive menu still to implement |
| Desktop companion server | Existing Node.js WebSocket server with pairing and event whitelist | Protocol prototype and CI tests exist; game bridge missing |
| Multi-display companion windows | Controlled desktop companion UI with explicit display selection | Not implemented; remains mandatory |
| Android companion | Existing Android WebSocket client | Client prototype exists; game bridge and real pairing test missing |
| Browser/PWA and iOS-compatible fallback | Existing PWA WebSocket client | Client prototype exists; secure transport and real pairing test missing |

## Build and verification

- Horizon code is compiled to WebAssembly through GitHub Actions; the current port uses the pinned Horizon SDK.
- A successful `.hmod` build proves packaging and compilation, not in-game runtime behaviour.
- The latest zoom port has its own unit tests. Do not mark it complete until the pinned SDK build succeeds.
- The final menu, generated structure, penguin behaviour, audio, mobile pairing and multi-display windows each need their own tests and an in-game play test.

## Safety and compatibility boundaries

- No arbitrary inspection or modification of personal files, shell execution, clipboard access, keyboard injection, or disruptive host control.
- Horror effects stay inside Minecraft and explicitly paired companion clients.
- Companion pairing is time-limited and single-use; production transport must use authenticated encryption.
- Multi-display support means user-selected companion windows, not silently taking over displays.

## Next implementation order

1. Finish and validate the Rust zoom port against the pinned SDK.
2. Port the four PROJECT: NULL commands and the safe store/Backrooms generation.
3. Build the distinctive title/menu/archive experience using Horizon's screen and drawing APIs.
4. Port the penguin entity, stalking logic, sound and scare events.
5. Connect the game to the desktop WebSocket bridge; implement the multi-display desktop UI and Android/PWA clients.
6. Run the full feature set in an isolated Horizon instance. No feature is considered finished from a package build alone.
