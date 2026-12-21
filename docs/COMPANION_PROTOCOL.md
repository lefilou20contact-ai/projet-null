# PROJECT: NULL companion protocol (v1)

## Transport
The desktop companion is the session authority. It exposes a local-network WebSocket endpoint only after the player explicitly enables pairing. The Minecraft mod connects to the companion over loopback on the same computer; the phone joins the same LAN using a QR code or short-lived numeric pairing code.

No public internet relay is required. Do not bind to all interfaces until the player explicitly starts a pairing session. Use TLS where practical for LAN sessions; otherwise use a per-session random secret and authenticated challenge-response, and disclose that LAN traffic is not encrypted.

## Pairing lifecycle
1. Desktop companion generates a cryptographically random session secret and a short-lived pairing code.
2. Player scans QR / enters code on Android APK or web PWA.
3. Companion validates code, issues a scoped session token and shows the connected device.
4. Events are broadcast only to paired devices/displays.
5. Player can revoke one device or stop the whole session at any time.

Pairing codes expire after 2 minutes and are single-use. Tokens are held in memory and invalidated on session stop.

## Message envelope
All messages are UTF-8 JSON, one object per WebSocket message:
```json
{"protocol":"project-null/1","type":"event","id":"uuid","timestamp":1797850000,"payload":{"event":"ambient_shift","intensity":1}}
```

Allowed event names: `ambient_shift`, `penguin_sighting`, `pursuit_started`, `pursuit_ended`, `level_transition`, `system_status`.
Payloads contain presentation instructions only. They must never contain filesystem paths, shell commands, keystrokes, clipboard data or arbitrary URLs.

Client messages: `hello`, `paired`, `ack`, `ping`, `disconnect`.
Server messages: `pair_challenge`, `paired`, `event`, `status`, `revoked`.

## Display behavior
Desktop companion enumerates displays and opens one app-owned presentation window on each selected display. It must not hide OS controls, capture input, prevent closing, or draw over unrelated applications. Display changes trigger safe window repositioning; missing displays fall back to the primary display.

## Mobile behavior
Android native app and web PWA implement the same pairing/event subset. iOS and Android browsers may restrict background execution, notifications and discovery; the web companion must show those limitations and remain usable while foregrounded.

## Release tests
- Invalid, expired and reused pairing codes are rejected.
- Unpaired clients receive no events.
- Revocation immediately stops event delivery.
- A session stops cleanly and invalidates tokens.
- Test one, two and three displays plus hot-plug where hardware permits.
- Test Android native, Android browser/PWA and iOS Safari.
