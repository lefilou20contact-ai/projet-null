# PROJECT: NULL — Backrooms

A Minecraft Java 26.3 horror mod project, built with Fabric and GitHub Actions.

## Current Fabric foundation

- Java 25 / Minecraft 26.3 / Fabric Loader 0.19.5.
- A generated liminal store near the Overworld spawn.
- A connected first Backrooms corridor-and-room sequence, varied deterministically by world seed.
- A hidden world marker prevents the structure from being generated again on every restart.
- GitHub Actions builds a Fabric JAR and uploads it as `project-null-fabric-26.3`.

## Companion editions

- `horizon/`: an early sandboxed Rust/WASM package prototype.
- `android-companion/`: an optional Android notification companion prototype.

These are separate prototypes, not yet feature-equivalent to the Fabric mod.

## Planned development

1. Penguin entity, stalking behaviour and scare sequences.
2. More Backrooms levels, procedural room pools, environmental storytelling and rare events.
3. Original models, textures, sounds, title screen and in-game settings.
4. Opt-in desktop companion effects, restricted to the game and explicitly selected displays.
5. Optional Android companion integration; iOS receives an in-game/web companion alternative.

## Privacy and player control

The mod does not inspect arbitrary personal files, execute programs, or take control of the host device. Any companion feature must be opt-in, explain what it does, and be easy to disable. Desktop effects remain within the game or a clearly labelled companion window; they never lock the desktop or interfere with other applications.

## Build

Push to `main` or run **Build PROJECT NULL Fabric mod** manually in GitHub Actions. The resulting JAR is available in the workflow artifacts.

This is an active development build, not a finished release.
