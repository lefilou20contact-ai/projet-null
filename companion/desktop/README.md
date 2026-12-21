# PROJECT: NULL Desktop Companion

Required desktop-side LAN relay prototype for the Android and web companion clients.

## Run locally
Requires Node.js 20 or newer.

```sh
cd companion/desktop
npm install
npm start
```

The server prints a LAN WebSocket address, a one-use six-digit pairing code (2-minute expiry), and a game secret. Enter the address and pairing code in the mobile client. The Minecraft mod integration must use the game secret and send the allow-listed event messages. Keep the game secret private.

## Protocol roles
- First authenticated `hello` with `payload.role = "game"` and the session secret attaches the local game client.
- Mobile `hello` carries the one-use numeric code.
- Only the game role may publish allow-listed events.
- Mobile clients receive only presentation events and may acknowledge them.
- No shell, filesystem, clipboard, keyboard or arbitrary URL commands are supported.

## Prototype limitations
This is a LAN relay, not yet the graphical desktop companion. It does not enumerate monitors or create synchronized display windows. It uses plain `ws://`, so LAN traffic is unencrypted; use only on a trusted network. The production version must add TLS or an authenticated encrypted transport, pairing UI, device revocation controls, and runtime integration tests.
