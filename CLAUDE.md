# Patina

Patina is a desktop game launcher in Rust (Tauri 2, React, TypeScript) that brings PC store games and emulated console games into one library, with a cross-platform discovery feed.
Patina Depot is its self-hosted companion server (Axum, SQLite, Docker) that hosts a personal game collection plus firmware and runtimes for linked launchers.
Platforms: Windows, Linux (Arch), Steam Deck. No macOS. UI in English and French. GPL-3.0-only, public repository.
The full spec is `Patina project rules.md`; section 8 is the product, section 8.18 the milestones.
Current state: all 15 milestones done (launcher, metadata and emulators, Discover, the Depot, requests with search and download, notifications and updates, other stores, saves, achievements, LAN downloads, Big Picture, Linux session, Steam Deck setup, social core with friends, chat, reviews, invites, netplay, Discord, quotas, delta and self-updates, customization with metadata edits, collections and themes, community section, screenshots, backup, social extended with groups, events, challenges, leaderboards, public profile links, recaps and the Discord bot, the in-game overlay, replay buffer clips, sandboxed WebAssembly plugins, mods from mod.io and Nexus Mods with profiles, emulator mods and cheats, modpacks on the Depot, the Android companion that installs games on your PCs through the Depot, the Astro website, the AUR package and SignPath signing, shared shader caches and emulator settings, performance reports, badges and goals, launch scripts, controller combos, remapping and shared layouts, multiple installed versions, the play picker, quick resume, ROM patches, shaders, native ports, streaming helpers, storage helpers, display and power per game, the quick menu, soundtrack, speedrun timer, screenshot editor, game night, price history, multiplayer filters, series pages and other releases). Speedrun auto-splitting waits for an owner decision (docs/decisions.md).

## Commands

| Task | Command |
| --- | --- |
| Build | `cargo build --workspace && pnpm build` |
| Run launcher | `pnpm launcher` (Tauri dev, Vite on port 1420) |
| Run Depot | `PATINA_DEPOT_BIND_ADDR=127.0.0.1:8787 PATINA_DEPOT_DATA_DIR=$PWD/target/depot-data cargo run -p patina-provider` (owner: `... cargo run -p patina-provider -- owner set <name>`) |
| Test one | `cargo test -p patina-provider config::tests::lists_missing_variables_by_name` |
| Test all | `cargo test --workspace` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings && pnpm lint` |
| Format | `cargo fmt --all && pnpm format` |
| Licences and advisories | `cargo deny check` |

First clone: `pnpm install` and `git config core.hooksPath .githooks` (gitleaks pre-commit).

## Non-negotiables

1. Security of the Depot > working code > speed > polish. Depot security and secret rules never bend.
2. Never read, print, create or edit `.env`, `.env.*` (except `.env.example`), key or credential files. Never run `env`, `printenv`, `docker inspect`, `docker compose config`. If a secret shows up in output, stop, say where without quoting it, ask the user to rotate it.
3. Every Depot request is authenticated (hashed UUIDv4 bearer keys over HTTPS) and authorized per object. Errors use `ApiErrorBody` and never expose paths, SQL or stack traces.
4. Ask before an expensive-to-undo decision: UI framework, database, Depot API contract, on-disk install layout, auth model. Record it in `docs/decisions.md`. Decide everything else yourself.
5. Never add a crate or npm package from memory: check the registry and the docs for the pinned version.
6. Launcher and Depot shared types live once in `crates/core`; TypeScript types come from them through `ts-rs`.
7. No `todo!()`, `unimplemented!()`, fake data or swallowed errors. Every external call has a timeout.
8. Never block the tokio runtime: hashing, extraction and scans go to `spawn_blocking`.
9. Tests ship with the expensive parts: detection, importers, scoring, downloads and checksums, Depot auth. Never weaken a test to pass.
10. UI uses `packages/ui` tokens only: no raw hex, no gradients except cover scrims, no emojis, no decorative motion.
11. Every view has loading, empty, error and success states, and works with keyboard and controller.
12. Every UI string goes through Fluent, English and French. Sentence case, verbs on buttons.
13. Update `docs/provider-api.md` in the same commit as any Depot API change.
14. Conventional Commits, small and frequent. Report only what you ran; say what you did not check.

## Where things are

- `crates/core`: shared types (`api.rs`: Depot error body).
- `crates/launcher`: Tauri 2 backend, `tauri.conf.json`, icons, capabilities.
- `crates/provider`: Patina Depot binary `patina-depot` (`config.rs`, `error.rs`, `server.rs`).
- `apps/launcher`: launcher UI (Vite, React, Tailwind 4).
- `packages/ui`: design tokens (`src/tokens.css`) and, later, shared components.
- `docs/`: `architecture.md`, `provider-api.md`, `decisions.md`.
- `.claude/rules/`: path-scoped rules (Rust, frontend, design, Depot security, workflow).
- Planned crates (importers, emulators, metadata, recommend, search, mods, input, social, discord-bot) and apps (depot-admin, mobile, website) are added at their milestone; see `docs/architecture.md`.

## Gotchas

