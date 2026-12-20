# Architecture

Patina has two programs: the **launcher**, a Tauri 2 desktop app on each player's machine, and **Patina Depot**, an optional self-hosted server. They share their wire types through `crates/core`.

## Crates and apps

| Path | Owns | Status |
| --- | --- | --- |
| `crates/core` | Shared types: Depot API types, and later game, platform, file format and the platform table | Started |
| `crates/launcher` | Tauri backend: commands, downloads, install manager, Depot client | Started |
| `crates/provider` | Patina Depot (binary `patina-depot`): Axum server, scanner, build detection, requests, admin API | Started |
| `crates/importers` | One module per store or source behind `LibrarySource` | Milestone 1 |
| `crates/search` | Local Tantivy index | Milestone 1 |
| `crates/metadata` | IGDB, SteamGridDB, Steam store, ScreenScraper clients and disk cache | Milestone 2 |
| `crates/emulators` | Emulator registry: install, update, configure, launch | Milestone 2 |
| `crates/input` | Controller detection, emulator mappings, remapping | Milestone 2 |
| `crates/recommend` | Play tracking and recommendation scoring | Milestone 3 |
| `crates/social` | Depot social: profiles, friends, feed, chat, groups, recaps | Milestone 8 |
| `crates/discord-bot` | Discord bot and slash commands | Milestone 10 |
| `crates/mods` | Mod sources, staging, profiles, modpacks | Milestone 12 |
| `apps/launcher` | Launcher UI (React, TypeScript, Tailwind), desktop and Big Picture | Started |
| `apps/depot-admin` | Depot admin UI | Milestone 4 |
| `apps/mobile` | Mobile companion (Tauri 2 mobile) | Milestone 13 |
| `apps/website` | Static project website | Milestone 13 |
| `packages/ui` | Design tokens and the shared component library | Tokens only |

The Cargo workspace takes every folder under `crates/`, and pnpm takes every folder under `apps/` and `packages/`. Adding a crate or app is just creating its folder.

## How the launcher and the Depot talk

```mermaid
flowchart LR
    subgraph Player machine
        UI["apps/launcher<br/>React UI"] -- "Tauri commands" --> Backend["crates/launcher<br/>Tauri backend"]
    end
    subgraph Depot host
        Depot["crates/provider<br/>patina-depot"] --> DB[("SQLite")]
        Depot --> Files[("Storage paths")]
    end
    Backend -- "REST JSON over HTTPS<br/>Bearer client key" --> Depot
    Backend <-- "WebSocket: presence, chat,<br/>progress, notifications" --> Depot
    Core["crates/core<br/>shared types"] -.-> Backend
    Core -.-> Depot
```

- The UI never talks to the Depot directly. It calls Tauri commands; the Rust backend holds the client key (in the OS keychain) and makes every request.
- REST for request and response, one WebSocket per launcher for live events. Every message type is defined in `crates/core` and documented in `docs/provider-api.md`.

## Install layout on disk

Library folders live on any drive, like Steam, and games move between them:

```text
<library>/
  <platform>/          switch, ps2, pc...
    <format>/          nsp, xci, chd... For PC: the store (steam, gog, epic, native)
      <game>/
        <game files>
        .patina/
          game.json    metadata, launch manifest, version, checksums
          cover.jpg
          hero.jpg
          logo.png
```

The `.patina` folder holds everything needed to show and launch the game, so a moved or restored library never downloads art or metadata again. Games installed by Steam, GOG or Epic stay where their client put them; their `.patina` data lives in the launcher's data folder (under the Tauri identifier `app.patina.launcher`). The Depot uses the same layout under each storage path.

## Depot runtime

- Configuration comes only from the environment, validated at startup (`crates/provider/src/config.rs`); `.env.example` lists every variable.
- The server stops cleanly on Ctrl+C and on SIGTERM (`docker stop`).
- Backups and the restore command are documented here when they land in milestone 4.
