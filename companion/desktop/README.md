# PROJECT: NULL Desktop Companion

This is a required release component, not an optional add-on.

## Responsibilities
- Own the local pairing session and event relay.
- Enumerate connected displays and create synchronized app-owned presentation windows on selected displays.
- Handle display connect/disconnect and resolution changes without trapping the user.
- Provide visible connected-device list, session stop and per-device revoke controls.
- Receive game events from the local Minecraft mod and relay allow-listed presentation events to paired mobile clients.

## Current status
Architecture and protocol are documented in `docs/COMPANION_PROTOCOL.md`. The desktop executable, display enumeration, WebSocket server and end-to-end pairing are not implemented yet. Do not claim multi-display support until runtime tests pass.

## Safety boundary
Only app-owned windows are used. No desktop overlay injection, input capture, arbitrary file access, shell execution or interference with other applications.
