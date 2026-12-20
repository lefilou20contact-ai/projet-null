# Horizon Rust edition

This edition is built as a single sandboxed WebAssembly `.hmod` package for Horizon 26.3.

## Included now
- The store/Backrooms decorative blocks and their existing custom textures.
- The Backrooms ticket and penguin egg items.
- A PROJECT: NULL creative tab.
- A Rust hook compiled to WebAssembly. When a player joins, it displays an in-game welcome message.
- The code runs in Horizon's WebAssembly sandbox; it does not access files, control the computer, or display windows outside Minecraft.

## Not ported yet
The Fabric-generated store, custom maze/dimension, custom penguin model and AI, scare sequence system, and desktop/mobile bridge are not yet reproduced by this Horizon edition. The current entity/AI systems need separate Horizon hooks and renderer support.

## Build
GitHub Actions creates a WASM project using `cargo horizon-mod`, copies the content and Rust source into it, runs `cargo horizon-mod build --wasm` and `cargo horizon-mod check`, then uploads `penguin_backrooms.hmod`.
