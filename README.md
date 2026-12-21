# Patina

Patina is a desktop game launcher that brings every game you own into one library: PC stores (Steam, GOG, Epic and others) and console games played through emulators, old and new. Its discovery feed recommends games from every platform based on what you actually play.

**Patina Depot** is its self-hosted companion: a server in Docker that hosts your game collection and its dependencies (firmware, BIOS, runtimes) for the launchers you link to it. Without a Depot, Patina is a full launcher and discovery app.

Runs on Windows, Linux and the Steam Deck. Licensed under GPL-3.0.

![The Patina launcher](docs/images/launcher.png)

## Status

Early development. Milestones 1 to 3 are done: the library with Steam import, game pages and launching; metadata, ROM folders and emulators; Discover with taste profiles, profiles and stats. Milestone 4 (the Depot: accounts, client keys, game hosting and downloads to the launcher) is next.

## Build and run

Requirements: Rust (the version in `rust-toolchain.toml` installs itself through rustup), Node.js 26, pnpm, and on Linux the Tauri system libraries (`webkit2gtk-4.1`, `libsoup3`, `librsvg`, `libayatana-appindicator`).

```sh
pnpm install
git config core.hooksPath .githooks   # gitleaks pre-commit hook

scripts/launch.sh                     # launcher in development mode (hot reload)
scripts/launch.sh --release           # optimized launcher, rebuilt when the sources changed

PATINA_DEPOT_BIND_ADDR=127.0.0.1:8787 PATINA_DEPOT_DATA_DIR=$PWD/target/depot-data \
  cargo run -p patina-provider                                       # the Depot, https://127.0.0.1:8787
```

The Depot reads its configuration from the environment. `.env.example` lists every variable.

## Releases

`scripts/release.sh 0.2.0` sets the version in the root `Cargo.toml`, runs every check below, builds the installer for this platform (AppImage on Linux, NSIS setup on Windows) into `release/v0.2.0/` with a `SHA256SUMS` file, then commits and tags `v0.2.0`. It never pushes. `git push origin main v0.2.0` starts the release workflow, which builds Linux and Windows and attaches both installers to a draft GitHub release; publishing the draft is a manual step.

`scripts/release.sh --build-only` checks and builds the current version without committing or tagging.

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
