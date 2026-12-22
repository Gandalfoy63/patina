# Patina

Patina is a desktop game launcher that brings every game you own into one library: PC stores (Steam, GOG, Epic and others) and console games played through emulators, old and new. Its discovery feed recommends games from every platform based on what you actually play.

**Patina Depot** is its self-hosted companion: a server in Docker that hosts your game collection and its dependencies (firmware, BIOS, runtimes) for the launchers you link to it. Without a Depot, Patina is a full launcher and discovery app.

Runs on Windows, Linux and the Steam Deck. Licensed under GPL-3.0.

![The Patina launcher](docs/images/launcher.png)

## The parts

| Part | What it is | Get it |
| --- | --- | --- |
| [patina-launcher](https://github.com/Gandalfoy63/patina-launcher) | The desktop launcher for Windows, Linux and the Steam Deck | [Releases](https://github.com/Gandalfoy63/patina-launcher/releases) |
| [patina-depot](https://github.com/Gandalfoy63/patina-depot) | The self-hosted server and its admin page | [Docker Hub](https://hub.docker.com/r/gandasdevstudio/patina-depot) |
| [patina-companion](https://github.com/Gandalfoy63/patina-companion) | The Android app that installs games on your PCs through your Depot | Built from source for now |

This repository is their home. It holds the documentation and everything the parts share; each part includes it as a git submodule in `shared/`:

- `crates/core`: types and rules shared by the apps and the Depot API
- `crates/importers`, `crates/saves`, `crates/depot-link`: library import, save snapshots, and links to a Depot
- `packages/ui`: design tokens, brand, motion and React components
- `apps/website`: the project website, served by the Depot image
- `brand/`: the logo intro as video and GIF

## Status

Early development. All 15 milestones are built, from the library and emulators to the Depot, social features, Big Picture, the in-game overlay, mods, the phone companion, distribution, controller remapping, performance reports and the extras (play picker, ROM patches, native ports, streaming and storage helpers, speedrun timer, game night, price history). Much of it is not yet tested on real hardware.

## Work on the shared code

Requirements: Rust (the version in `rust-toolchain.toml` installs itself through rustup), Node.js 26 and pnpm.

```sh
pnpm install
git config core.hooksPath .githooks   # gitleaks pre-commit hook
pnpm --filter @patina/website dev     # the website
```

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
