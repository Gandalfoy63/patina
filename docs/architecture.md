# Architecture

Patina has two programs: the **launcher**, a Tauri 2 desktop app on each player's machine, and **Patina Depot**, an optional self-hosted server. They share their wire types through `crates/core`.

## Crates and apps

| Path | Owns | Status |
| --- | --- | --- |
| `crates/core` | Shared types: Depot API error body, platform table, store and game model, `.patina/game.json` manifest | Started |
| `crates/launcher` | Tauri backend: library database, import, launching and play sessions, Proton and Wine, tray, shortcuts; later downloads and the Depot client | Started |
| `crates/provider` | Patina Depot (binary `patina-depot`): Axum server, scanner, build detection, requests, admin API | Started |
| `crates/importers` | One module per store or source behind `LibrarySource`: Steam and library folders so far | Started |
| `crates/search` | Local in-memory Tantivy index, typo tolerant | Started |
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
| `packages/ui` | Design tokens, logo and the shared component library | Started |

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

## Launcher backend

- **Data**: one SQLite file, `patina.db`, in the launcher data folder, opened with WAL and foreign keys. Migrations live in `crates/launcher/migrations/`. Queries are compile-checked against the offline data in `crates/launcher/.sqlx`; run `scripts/sqlx-prepare.sh launcher` after changing one.
- **Import**: each source scans on a blocking thread and merges into the library. Copies of one game from several stores become one game with several sources, matched on a normalised title and platform. A source that disappears from a scan is marked not installed, never deleted, so playtime and launch options survive a drive being unplugged.
- **Artwork**: copied into `games/<id>/.patina/` in the data folder, from Steam's local cache first, then from Steam's CDN in the background. The webview reads it through the asset protocol, scoped to the data folder and the library folders.
- **Launching**: Patina starts executables itself and waits for them. Store games open through their client (`steam://`); Patina then watches for a process running from the install folder. Sessions shorter than 30 seconds are not recorded. Windows executables on Linux run through the chosen Proton build or Wine, one prefix per game under `prefixes/<id>`.
- **Proton-GE**: downloaded from its GitHub releases, checked against the published SHA-512, and unpacked only after every entry and link in the archive is verified to stay inside the target folder.
- **Shortcuts and links**: desktop and menu shortcuts open `patina://launch/<id>`, so playtime is tracked. Release builds register the link handler and the start-with-OS entry; debug builds never touch either.
- **Events**: the backend emits `library-changed` after imports and `session` when a game starts or stops; the UI refreshes its cached queries from them.

## Launcher UI

- Every screen reads data through TanStack Query over the typed commands in `apps/launcher/src/lib/ipc.ts`.
- Strings live in `apps/launcher/src/i18n/{en,fr}.ftl` (UI) and `crates/launcher/locales/` (tray). Both languages must have the same message ids.
- Arrow keys and a controller move focus spatially (`lib/spatialNavigation.ts`, `lib/gamepad.ts`). Components keep the arrows only where they need them (text carets, open listboxes, tab lists). This is why `Select` in `packages/ui` is a listbox, not the native element: a native popup takes the keyboard and a controller cannot drive it.
- Library filters, sort and view live in the URL and are remembered between visits.

## Depot runtime

- Configuration comes only from the environment, validated at startup (`crates/provider/src/config.rs`); `.env.example` lists every variable.
- The server stops cleanly on Ctrl+C and on SIGTERM (`docker stop`).
- Backups and the restore command are documented here when they land in milestone 4.
