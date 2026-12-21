# Architecture

Patina has two programs: the **launcher**, a Tauri 2 desktop app on each player's machine, and **Patina Depot**, an optional self-hosted server. They share their wire types through `crates/core`.

## Crates and apps

| Path | Owns | Status |
| --- | --- | --- |
| `crates/core` | Shared types: Depot API error body, platform table, store and game model, `.patina/game.json` manifest | Started |
| `crates/launcher` | Tauri backend: library database, import, launching and play sessions, Proton and Wine, tray, shortcuts, the Depot client and downloads | Started |
| `crates/provider` | Patina Depot (binary `patina-depot`): Axum server, scanner, build detection, requests, admin API | Started |
| `crates/importers` | One module per store or source behind `LibrarySource`: Steam, library folders and ROM folders; console detection from file headers; DAT parsing and hashing | Started |
| `crates/search` | Local in-memory Tantivy index, typo tolerant | Started |
| `crates/metadata` | Steam store, IGDB, SteamGridDB and libretro thumbnail clients | Started |
| `crates/emulators` | Emulator registry, installs from official releases, system files, PCSX2 configuration, launch commands | Started |
| `crates/input` | Controller remapping and per-game profiles (the quit combo lives in the launcher for now) | Milestone 5 |
| `crates/recommend` | Taste profiles from play history, favourites and thumbs; explained match scoring and similar games | Started |
| `crates/social` | Depot social: profiles, friends, feed, chat, groups, recaps | Milestone 8 |
| `crates/discord-bot` | Discord bot and slash commands | Milestone 10 |
| `crates/mods` | Mod sources, staging, profiles, modpacks | Milestone 12 |
| `apps/launcher` | Launcher UI (React, TypeScript, Tailwind), desktop and Big Picture | Started |
| `apps/depot-admin` | Depot admin UI: sign-in, dashboard, game review, people and keys, setup reports, settings | Started |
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
- **ROMs**: library folders are also scanned for loose ROMs and disc images. The platform comes from the file header (Nintendo magics, ISO 9660 system areas, Sega headers), then from folder names. Cue, gdi and m3u files hide the tracks they list; multi-disc games and Switch updates collapse into one game. With a DAT imported, a background pass hashes each ROM once (cached by path, size and date) and marks exact SHA-1 matches as verified. Switch dumps are never hashed.
- **ROM reorganization**: ROMs outside the layout are shown as a plan (from, to, size) and moved or copied only after confirmation. Applying recomputes the plan rather than trusting paths from the UI, moves each game's files together (tracks, other discs, Switch updates, same-name saves), puts a game back if one of its files fails, never overwrites, and writes an undo log to `reorganize/` in the data folder. Source folders are left in place; undo removes only the empty folders the move created.
- **Platform folders**: Settings can create the layout ahead of time in a library folder, `<platform>/` and optionally `<platform>/<format>/` for each chosen console (presets: all, Nintendo, PlayStation, Xbox, Sega). The library path is read from the database, not taken from the UI; existing folders and files are never touched, and a file in the way is reported.
- **Emulators**: installed from the official release API of each project into `emulators/<id>/app`, with their data beside it in `emulators/<id>/data` (or Eden's portable `user` folder), so a copy the user installed keeps its own settings. Downloads are checked against the published SHA-256 when there is one; archives are unpacked with the same path checks as Proton-GE. A ROM starts in the game's own emulator choice, else the platform's, and is refused early with `system_files_missing` when a managed copy lacks keys, firmware or BIOS. Keys, firmware and BIOS come from the user's own dumps or from the linked Depot's `system` folders, downloaded to a private folder, checked against the Depot's BLAKE3 and then imported the same way. The first installable emulator of a platform whose system files the Depot has in full is marked **Recommended**. Holding Select and Start for a second quits the newest emulated game.
- **Depot updates**: an installed Depot game's manifest records its `build`. Each Depot sync compares it with the newest build the Depot offers and keeps the difference in `depot_updates`; the game page then shows **Update** with the version change and the full download size (delta updates come in milestone 8). With "Download updates in the background" on, new builds queue as background downloads. An update downloads the pinned build into the library folder's staging area, moves over every file the old build did not ship (saves, settings, art in `.patina`), swaps the folders by rename and removes the old one; a failed swap puts the old folder back.
- **Live events and notifications**: while a Depot is linked, `live.rs` keeps one WebSocket to `/api/v1/events`, pinned to the link's certificate (or the OS trust store for a public one), reconnecting with backoff from 5 seconds to 5 minutes and restarting when the link or profile changes. `library_changed` and ready requests trigger a catalog sync (bursts join one sync); the 15-minute sync remains the fallback. Request changes, new updates found by a sync and Depot alerts become entries in `notifications` (structured JSON, worded by the UI, 200 kept per profile), shown in the top bar's bell. When the window is not in front, the same entries become desktop notifications through `tauri-plugin-notification`, worded in Rust from `locales/`, each kind behind its own setting; request steps between approved and ready stay in the bell.
- **Metadata**: after each scan, one background pass at a time fills empty fields only: Steam store details for Steam games (cached for a month), IGDB for others, SteamGridDB art, and libretro box art for verified ROMs. Each game is asked about at most once a month, with a pause between games.
- **API keys**: SteamGridDB and IGDB keys are kept in the system keyring (Secret Service, Windows Credential Manager) under the service `app.patina.launcher`, never in the database or logs. The UI can only set, replace or remove them.
- **Shortcuts and links**: desktop and menu shortcuts open `patina://launch/<id>`, so playtime is tracked. Release builds register the link handler at launch and the start-with-OS entry once onboarding is finished; debug builds never touch either.
- **Store catalog**: Discover reads Steam's keyless store front lists (top sellers, new releases, coming soon, specials) and Epic's free games feed, at most every six hours. Store pages are then read one page at a time with a pause between pages, wishlisted games first; cover, hero and header URLs come from Steam's item assets, since newer apps keep them in hashed folders. Images are downloaded into `catalog/` in the data folder (10 MB cap each) because the asset protocol only serves the data folder. Soundtracks, hardware, demos and DLC are kept out with `is_game`. Steam categories are kept only when they describe how a game is played (co-op, multi-player, VR); store services such as cloud saves or trading cards are dropped. HowLongToBeat has no official API, so completion times are not shown.
- **Recommendations** (`crates/recommend`): a taste profile per launcher profile, built from playtime (log scaled, recency weighted with a 180 day half-life), completion, favourites, thumbs and manual likes or mutes. A store game's match is the share of its genres, tags, platform and decade that the profile likes, with the three strongest reasons shown. Games with no genre or tag get no match rather than a guess. Muted features, thumbs down and **Not interested** remove a game from every row.
- **Profiles and content filter**: each profile has an age limit (PEGI, USK or ESRB years) and may be a child profile. A child profile cannot change profiles, limits or the adult filter, and also hides store games without an age rating. Switching from a child profile to one with a PIN asks for it; PINs are stored as Argon2id hashes, checked on a blocking thread, and five wrong tries lock switching for 30 seconds. The filter applies to the library, search and Discover alike.
- **Stats**: playtime totals, per platform and genre, completion counts, monthly history and daily streaks come from recorded play sessions, grouped in the user's time zone.
- **Depot link** (`depot.rs`): one Depot per profile. The link's key goes to the OS keyring (`depot-key-<profile id>`); the address and certificate fingerprint go to `depot_links`. With a fingerprint, the launcher trusts only that certificate (rustls verifier pinning its SHA-256, signatures still checked); without one, normal web PKI. A `patina://depot/link` from outside always shows a confirmation, since any web page can open it. The Depot's games join the library as uninstalled `depot` sources and leave it when the Depot stops offering them or on unlink, unless installed or played.
- **Downloads** (`downloads.rs`): a queue in `downloads`, one transfer at a time. Files go to `<library>/.patina-downloads/<id>/` (same disk, so finishing is a rename), resume with HTTP ranges, and are checked with BLAKE3; a damaged file is fetched once more, then the download fails and the file is deleted. Paths from the Depot are refused if absolute, if they climb out, or if they write `.patina`. The finished game is moved to `<platform>/<format>/<title>/` with a `.patina/game.json` written by the launcher, ELF binaries and scripts get their executable bit back, and a library scan picks it up. Downloads the user starts run at once; background ones wait for the window (01:00 to 07:00 by default) and for no game to be running. The speed limit applies to all.
- **Game setup** (`setup.rs`): before the first launch of a Depot or library-folder PC game, Play opens a setup dialog when there is something to do. A setup manifest from the Depot (stored in `.patina/game.json`) runs in order with **Set up and play**. Without one, Patina lists redistributable installers it finds in the game folder (Visual C++, DirectX, .NET, OpenAL, PhysX, Unreal prerequisites) as a checklist, and the steps the player ran can go to the Depot owner as a setup report. Steps run by position in the current plan, so the UI cannot name another program; each program must resolve inside the game folder, links included. Run steps use the game's Proton or Wine on Linux, winetricks steps run in its prefix (Proton's `pfx`, with Proton's Wine), and each step gets 30 minutes. `setup_runs` remembers that setup is done. Store clients (Steam, GOG, Epic) run their own setup.
- **Events**: the backend emits `library-changed` after imports, `download-progress` twice a second and `downloads-changed` when the queue changes, `catalog-changed` when store data arrives, and `session` when a game starts or stops; the UI refreshes its cached queries from them.

## Launcher UI

- Every screen reads data through TanStack Query over the typed commands in `apps/launcher/src/lib/ipc.ts`.
- Strings live in `apps/launcher/src/i18n/{en,fr}.ftl` (UI) and `crates/launcher/locales/` (tray). Both languages must have the same message ids.
- Arrow keys and a controller move focus spatially (`lib/spatialNavigation.ts`, `lib/gamepad.ts`). Components keep the arrows only where they need them (text carets, open listboxes, tab lists). This is why `Select` in `packages/ui` is a listbox, not the native element: a native popup takes the keyboard and a controller cannot drive it.
- Arrows stay inside the current landmark (sidebar, top bar, main region, a list, a settings section) while it has a target, and leave it only at its edge. Up and Down pick the nearest row first, then the closest control in it.
- Dialogs focus their `data-autofocus` element (else the first field) when they open and give focus back to the control that opened them; WebKitGTK does neither on its own. Controls that save in the background stay enabled while saving, since disabling the focused control strands keyboard and controller focus.
- Library filters, sort and view live in the URL and are remembered between visits. Discover filters live in the URL too.

## Depot runtime

- Configuration comes only from the environment, validated at startup (`crates/provider/src/config.rs`); `.env.example` lists every variable.
- The server stops cleanly on Ctrl+C and on SIGTERM (`docker stop`).
- The admin UI (`apps/depot-admin`) is a static Vite build served by the Depot at `/admin/` from `PATINA_DEPOT_ADMIN_DIR`, under the Depot's strict CSP. It talks only to `/api/v1/admin` with the session cookie and sends the CSRF token on every change. `pnpm --filter @patina/depot-admin dev` serves it on port 1430 and forwards `/api` to `PATINA_DEPOT_DEV_URL` (default `https://127.0.0.1:8787`). It follows the browser language, English or French. A new client key's link is shown once and dropped when its dialog closes.
- **Imports** (`imports.rs`, `routes/imports.rs`): with `PATINA_DEPOT_IMPORT_DIR` set, the owner uploads files from the admin UI or drops files and folders in its `inbox/`. That folder is the only place the Depot writes games; storage paths stay read-only. Each item gets a guess: a folder or zip with an `.exe` is a PC game; otherwise the extension, and for shared extensions such as `iso` the disc header, give the platform; a single ROM up to 1 GB is hashed once (cached by name, size and modified time) against the DATs in `<data>/dats`, which then give the title. The owner confirms or corrects title, platform and format. The import then unpacks the archive in `work/` through the shared extraction in `patina-importers` (no `..`, absolute paths, drive letters or links, nothing written through an existing link, the unpacked size capped at `PATINA_DEPOT_MAX_IMPORT_GB`), unwraps a single top folder, writes `.patina/game.json`, moves the result to `library/<platform>/<format>/<title>/` and scans. Nothing from an upload is run. Links in the inbox are ignored. A failed import keeps its reason on the item until the Depot restarts and raises an `import_failed` alert, which stays until the item is imported or deleted. At start the Depot creates the three folders, clears `work/` and removes uploads cut short.
- **Acquisition** (`acquire/`): with a search source, qBittorrent and the import folder configured, a worker takes approved game requests through searching, found, downloading, importing and ready. `search.rs` queries Prowlarr's `/api/v1/search` and Torznab feeds; a feed answering 403 or 503 is fetched again with cookies FlareSolverr solved (cached 30 minutes per host). `release.rs` reads each release name: the title must open the name (subtitles may be left out, platform tags may lead), and the first word after it must be a version, edition, year, language, platform or release marker, so sequels, subtitles and remasters are other games. Markers outside the title reject updates, DLC, trainers, cracks, soundtracks, videos, packs, other systems, foreign-only languages and fakes; per-platform size bounds and zero seeders reject the rest. Accepted releases are scored (seeders on a log scale, GOG, scene and repack groups, included extras, region, newest version). `qbittorrent.rs` signs in with a Bearer API key or the login cookie, adds the torrent (magnet, or the file fetched by the Depot) with category and a per-request tag, and reads progress by tag. A finished download is hard-linked file by file into the inbox, then imported with the request's title and platform; the request is fulfilled when that game is ready. Download links stay in memory, never in the database.
- **Backups**: with `PATINA_DEPOT_BACKUP_DIR` set, the Depot backs up its database and self-signed certificate (never the games) at start when the newest backup is older than `PATINA_DEPOT_BACKUP_INTERVAL_HOURS`, checks again every 10 minutes, and keeps the newest `PATINA_DEPOT_BACKUP_KEEP`. Each backup is a folder `depot-backup-<unix seconds>` with `depot.db` (made with SQLite `VACUUM INTO`, consistent while the Depot runs), `tls/` and `manifest.json` (BLAKE3 per file). It is written as `.partial` and renamed when complete. A failed backup raises a `backup_failed` alert. An S3-compatible destination is not built yet: mount the bucket or share as a folder.
- **LAN discovery**: in LAN mode with its self-signed certificate, and when not bound to loopback, the Depot announces `_patina-depot._tcp.local.` by mDNS (`announce.rs`) with its certificate fingerprint in the `fp` TXT key, and nothing else. When a linked Depot stops answering, the launcher (`lan.rs`) listens for three seconds for that fingerprint, tries the announced address with the same pinned certificate, and saves it only if the Depot answers. Multicast does not cross Docker's bridge network: run the container with `network_mode: host` for announcements. The live check is an ignored test: `cargo test -p patina-launcher lan -- --ignored`.
- **Back up now**: `patina-depot backup now` (in Docker: `docker compose exec depot patina-depot backup now`).
- **Restore**: stop the Depot, then run `patina-depot backup restore <backup folder>` with the same environment (in Docker: `docker compose run --rm depot backup restore /backups/depot-backup-<seconds>`, with the backup folder mounted). It checks every checksum and refuses a manifest naming any other file before touching anything, refuses while a Depot holds the data folder lock (`depot.lock`), moves the current database and certificate to `before-restore-<unix seconds>/`, then copies the backup in. The certificate comes back too, so linked launchers keep trusting the Depot. Tested in `backup.rs` and by hand: back up, change data, restore, same users and fingerprint.
- **Health alerts** (`health.rs`): after every scan the Depot checks each storage path and the data disk (unreadable, or under 5% free) and whether the scan could read everything; backups and imports report their outcome. Alerts are rows in `alerts`, at most one open per kind and path, closed by the next check that finds the cause gone. The admin dashboard lists open alerts and refreshes every minute; with the owner's permission it shows a browser notification for each new one while the page is open. Notifications through the owner's launcher and the Discord bot come with those features.
