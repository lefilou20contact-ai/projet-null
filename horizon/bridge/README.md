# PROJECT: NULL — Horizon native companion bridge

This is the native-only half of the Horizon companion integration. The main gameplay mod remains WebAssembly-sandboxed. This separate bridge is native because Horizon's WebSocket API is explicitly native-only.

## Permissions and limits

- The launcher will show a native-code trust prompt. The player must explicitly allow native code for the instance.
- The bridge reads only its own `config/project_null_bridge.toml` through Horizon's checked, mod-owned config-file API.
- It connects only to a configured public `wss://` endpoint. Horizon refuses local/private network WebSocket destinations for mods.
- It sends only allow-listed presentation events when the player enters the custom Backrooms carpet.
- It does not inspect arbitrary files, execute commands, control input, access the clipboard, or control other applications.

## Configuration

Create `config/project_null_bridge.toml` in the Horizon instance:

```toml
endpoint = "wss://your-public-relay.example:8765"
secret = "paste-the-game-secret-printed-by-the-desktop-relay"
```

The secret is a session credential. Keep it private. The endpoint must be a public WSS host with a valid TLS certificate; `ws://127.0.0.1`, private LAN IPs and local DNS destinations are refused by Horizon's API.

## Build

GitHub Actions creates a native scaffold pinned to the Horizon Nightly build, adds the WebSocket permission and builds the `.hmod` package. The launcher compiles native source for the player's exact platform and pinned game build.
