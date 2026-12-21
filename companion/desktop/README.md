# PROJECT: NULL Desktop Companion

Desktop control station and event relay for the PROJECT: NULL game, Android app and browser companion.

## Run locally

Requires Node.js 20 or newer.

```sh
cd companion/desktop
npm install
npm start
```

Open **http://127.0.0.1:8766** on the desktop. The WebSocket relay listens on port **8765** and prints the LAN address, a six-digit pairing code (valid for two minutes, up to eight companion clients), and a game secret. Keep the game secret private.

## Multi-display

1. Open the local control station in a supported desktop browser.
2. Enter the pairing code and connect.
3. Choose **DÉTECTER LES ÉCRANS** and grant the browser's multi-screen permission if offered.
4. Open a separate PROJECT: NULL display window for each selected monitor.
5. The windows receive the same live events through BroadcastChannel. They remain ordinary windows that the user can move, resize or close.

If the browser does not support the Window Management API, a display window can still be opened and moved manually. Pop-up windows must be allowed for localhost.

## Protocol roles

- The game role authenticates with the random session secret and is the only role allowed to publish allow-listed events.
- The desktop control station and Android/PWA clients authenticate with the short-lived pairing code.
- Up to eight companion clients can share one pairing session.
- Companion clients receive presentation events only and may acknowledge them.
- No shell, filesystem, clipboard, keyboard injection or arbitrary URL commands are supported.

## Limitations

This is a functional desktop UI and relay prototype, not proof that Horizon's in-game runtime is connected yet. The local UI binds only to loopback; the relay binds to the LAN. Plain `ws://` traffic is unencrypted and must be used only on a trusted network. Horizon's WASM sandbox does not permit the local WebSocket connection required for this relay; the game bridge needs a separately packaged native Horizon component and a reachable public `wss://` endpoint or relay. Android/PWA pairing and multi-monitor placement still need runtime tests on the target devices and browser.
