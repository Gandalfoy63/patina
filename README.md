<div align="center">

<img src="brand/intro/full.gif" alt="Patina" width="420">

### Every game you own, in one library.

[![Windows, Linux, Steam Deck](https://img.shields.io/badge/runs%20on-Windows%20%7C%20Linux%20%7C%20Steam%20Deck-63bdf5?style=flat-square&labelColor=16202c)](https://github.com/Gandalfoy63/patina-launcher) [![Docker pulls](https://img.shields.io/docker/pulls/gandasdevstudio/patina-depot?style=flat-square&labelColor=16202c&color=63bdf5)](https://hub.docker.com/r/gandasdevstudio/patina-depot) [![CI](https://img.shields.io/github/actions/workflow/status/Gandalfoy63/patina/ci.yml?branch=main&label=checks&style=flat-square&labelColor=16202c)](https://github.com/Gandalfoy63/patina/actions) [![Licence: GPL-3.0](https://img.shields.io/badge/licence-GPL--3.0-63bdf5?style=flat-square&labelColor=16202c)](LICENSE)

[Launcher](https://github.com/Gandalfoy63/patina-launcher) &nbsp;|&nbsp; [Depot](https://github.com/Gandalfoy63/patina-depot) &nbsp;|&nbsp; [Companion](https://github.com/Gandalfoy63/patina-companion) &nbsp;|&nbsp; [Docs](docs/architecture.md)

</div>

<p align="center">
  <img src="docs/images/launch.webp" alt="Patina starting: the logo falls into the one empty slot of a box of games, then the library opens" width="800">
</p>

Patina brings your PC store games and your emulated console games together, recommends what to play next from what you actually play, and looks good doing it. Host a **Patina Depot** and your collection, saves and friends come along, on your own server.

> [!NOTE]
> Early development: v0.1.0 is the first release. [Download the launcher](https://github.com/Gandalfoy63/patina-launcher/releases/latest) for Windows or Linux, or [the Android app](https://github.com/Gandalfoy63/patina-companion/releases/latest).

## Meet Patina

The first start finds your stores, pulls your games in, and asks what you love.

<p align="center">
  <img src="docs/images/onboarding.webp" alt="The first start: welcome, games flying from their stores into the logo, linking a Depot, choosing a drive, picking favourite games" width="800">
</p>

## A look around

| Home | Library |
| :---: | :---: |
| ![Home, with the last game played, playtime and suggestions](docs/images/home.webp) | ![The library, with a game list and covers](docs/images/library.webp) |
| **Discover** | **Game page** |
| ![Discover, with games featured for you](docs/images/discover.webp) | ![A game page, with playtime and compatibility](docs/images/game.webp) |

<p align="center">
  <img src="docs/images/big-picture.webp" alt="Big Picture, the full screen mode for a controller" width="800"><br>
  <sub>Big Picture: made for a controller, a TV and the Steam Deck</sub>
</p>

## Features

### Library
- Steam, GOG, Epic, itch.io and more, next to your ROM folders
- Covers, playtime, saves and achievements in one place
- Collections, filters, several installed versions, and "What should I play?"

### Emulators
- Installs emulators from their official releases and sets them up
- Launches each console game with the right one
- ROM patches, shaders, cheats and native ports

### Discover
- Recommendations across every platform, explained by your own play history
- Wishlist, release calendar, series pages and price history

### Play
- Big Picture, a Linux session through gamescope, and an in-game overlay
- Controller remapping, performance reports, replay clips and a speedrun timer
- Mods from mod.io and Nexus Mods, with profiles

### Together, on your own Depot
- Friends, chat, groups, events, challenges and netplay
- Requests, quotas and downloads checked file by file
- Install a game on your PC from your phone

Animations everywhere, and one **Reduce motion** switch that turns them off. In English and French.

## The parts

| | What it is | Get it |
| --- | --- | --- |
| **[patina-launcher](https://github.com/Gandalfoy63/patina-launcher)** | The desktop launcher for Windows, Linux and the Steam Deck | [Download](https://github.com/Gandalfoy63/patina-launcher/releases/latest) |
| **[patina-depot](https://github.com/Gandalfoy63/patina-depot)** | The self-hosted server and its admin page | [Docker Hub](https://hub.docker.com/r/gandasdevstudio/patina-depot) |
| **[patina-companion](https://github.com/Gandalfoy63/patina-companion)** | The Android app that installs games on your PCs through your Depot | [Download](https://github.com/Gandalfoy63/patina-companion/releases/latest) |

This repository is their home. It holds the docs and everything the parts share, and each part includes it as a git submodule in `shared/`:

- `crates/core`: types and rules shared by the apps and the Depot API
- `crates/importers`, `crates/saves`, `crates/depot-link`: library import, save snapshots, and links to a Depot
- `packages/ui`: design tokens, brand, motion and React components
- `apps/website`: the project website, with its own Docker image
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

## Licence

Patina is free software under the [GNU General Public License 3.0](LICENSE). Store, console and game names and artwork belong to their owners; Patina is not affiliated with them.
