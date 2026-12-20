# Patina

Patina is a desktop game launcher that brings every game you own into one library: PC stores (Steam, GOG, Epic and others) and console games played through emulators, old and new. Its discovery feed recommends games from every platform based on what you actually play.

**Patina Depot** is its self-hosted companion: a server in Docker that hosts your game collection and its dependencies (firmware, BIOS, runtimes) for the launchers you link to it. Without a Depot, Patina is a full launcher and discovery app.

Runs on Windows, Linux and the Steam Deck. Licensed under GPL-3.0.

![The Patina launcher](docs/images/launcher.png)

## Status

Early development. The workspace, tooling and CI are set up; milestone 1 (library, Steam import, game page, launching) is next.

## Build and run

Requirements: Rust (the version in `rust-toolchain.toml` installs itself through rustup), Node.js 26, pnpm, and on Linux the Tauri system libraries (`webkit2gtk-4.1`, `libsoup3`, `librsvg`, `libayatana-appindicator`).

```sh
pnpm install
git config core.hooksPath .githooks   # gitleaks pre-commit hook

pnpm launcher                         # launcher in development mode
pnpm launcher:build                   # release build and installers

PATINA_DEPOT_BIND_ADDR=127.0.0.1:8787 cargo run -p patina-provider   # the Depot
```

The Depot reads its configuration from the environment. `.env.example` lists every variable.

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
pnpm lint
```

## Docs

- [Architecture](docs/architecture.md): crates, how the launcher and the Depot talk, install layout
- [Depot API](docs/provider-api.md): endpoints, requests, responses, errors
- [Decisions](docs/decisions.md): choices that are expensive to undo
