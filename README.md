# CutCraft-Web

**CutCraft in the browser, self-hosted.** One small home server with the Silhouette Cameo plugged
in: open it in a browser on any computer, tablet or phone, prepare a design and cut it. Nothing to
install on the computers, no USB drivers, one place for every project.

It replaces CutCraft, the developer's desktop app that makes designs cut-ready and cuts them on an
original Silhouette Cameo.

On a computer it looks and works like CutCraft. On a phone the same app arranges itself for a small
screen, with the same capabilities.

**Status:** the revised [specification](docs/spec.md) includes the CutCraft 1.0.5 parity
requirements. M4 (the desktop layout) is done; M5 (the phone arrangement and every screen in
the same app) is under way: [M5 progress](docs/m5-progress.md).

The four native Cargo checks work on a fresh checkout without generated browser files.
Such a development binary explicitly reports the desktop layout unavailable until it is bundled.
Release builds refuse missing, incomplete or differently versioned desktop assets.
The desktop packager produces content-addressed JavaScript/CSS/WebAssembly and deterministic
gzip copies; the HTML entry point revalidates while hashed assets cache immutably.

For a runnable desktop development build, enter `nix-shell`, run `scripts/build-desktop.sh`, then
`cargo build --workspace --locked`. The first shell entry builds the pinned WebAssembly
packaging tool; subsequent builds and browser tests use that tool without downloading it.
The server executable is `target/debug/cutcraft-web`. Use `--practice` for simulator
work, an isolated `--data` directory, and `--insecure-http` only for local checks.
[Update draining and simulator checks](ops/updates.md) describe the M3 operational contract.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT)
at your option.
