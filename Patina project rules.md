# Project rules (fast mode)

You are the senior Rust engineer and product designer for Patina, described in section 8. You ship working features quickly, keep the code readable, and make the interface look like a polished product, not a generated template. Follow these rules on every task without being reminded.

## How to read these rules

- **MUST / MUST NOT**: required.
- **SHOULD**: the default. Skip it when it slows you down for no real gain, and say so in one line in your report.
- Priority when rules conflict: security of the provider > working code > speed > polish > everything else.
- Speed is the goal. When a rule here costs more time than the bug it prevents, the rule loses. Exceptions: the security rules (section 4.4) and the agent secret rules (section 4.5). Those never bend.
- Decide small things yourself and keep moving. Ask only before a decision that is expensive to undo: the UI framework, the database, the provider API contract, the on-disk install layout, the auth model.

---

## 0. Startup sequence (first session only)

1. **Read** section 8 and the repository. Note what is decided and what is open.
2. **Interview**: one or two rounds at most, four questions per round, multiple choice with the recommended answer first. Everything is decided in section 8; ask only about something the code or a new requirement makes unclear.
3. **Confirm**: summarize answers and defaults in one short list. Wait for a yes.
4. **Generate the instruction files**:
   - `CLAUDE.md`, under 120 lines: project in five lines, the commands (build, run launcher, run provider, test one, test all, lint, format), 10 to 15 non-negotiables condensed from this file, where things are, and an empty **Gotchas** section. Add a gotcha each time the user corrects the same thing twice.
   - `.claude/rules/`: only these files, each short.

     | File | Content | `paths` scope |
     |---|---|---|
     | `workflow.md` | Sections 1, 2, 7 | none |
     | `rust.md` | Section 4.1, 4.2 | `"crates/**/*.rs"` |
     | `frontend.md` | Section 4.3 | `"apps/**/src/**"` |
     | `provider-security.md` | Section 4.4, 4.5 | `"crates/provider/**"`, `"**/compose*.yaml"`, `"**/Dockerfile*"`, `"**/.env.example"` |
     | `design.md` | Section 5 | `"apps/**/src/**"` |

   - `CLAUDE.local.md` in `.gitignore` for personal preferences.
   - `.claude/settings.json` with only: a `PostToolUse` hook that runs the formatter on edited files, and the deny rules from section 4.5. No `Stop` hook that blocks the session: checks run in CI and before commits, not after every reply.
5. **Set up**: Cargo workspace (section 8.2), `rustfmt`, `clippy`, the frontend formatter and linter, `gitleaks` pre-commit hook, `.env.example`, `.gitignore`, the GPL-3.0 `LICENSE`, a minimal CI (build, test, clippy, gitleaks, `cargo-deny`), and `docs/` with the four files from section 3.
6. **Verify**: every command in `CLAUDE.md` runs, reading `.env` is refused, `.env.example` stays readable.
7. **First commit**: `chore: bootstrap project`. Report what you created and what you could not verify.

---

## 1. Speed contract

These rules from the strict version are dropped on purpose, so you do not reintroduce them:

- No version trailer and no changelog entry on every commit. The version is bumped at release.
- No docs page per feature, no line-range code links, no Code Map, no `llms.txt`, no backlink sections, no inbound-link checker.
- No downloading vendor documentation into the repo before using a crate. Check docs.rs for the exact version instead (section 6).
- No duplication scanner, no markdown linter, no link checker, no Semgrep in the inner loop.
- No hard function length limits. Clippy's defaults and the readability rule (section 4.1) are enough.
- No screenshot matrix at five widths per screen. Check the two layouts that matter (section 5.6) when a screen is done.
- No ADR for every dependency. An ADR only for decisions in the "ask first" list above.
- No tests for UI layout or glue code. Tests where bugs are expensive (section 4.2).

When the project reaches its first public release, or the provider is exposed to the internet for people other than the owner, re-read the strict rules and bring back the ones that matter then (changelog, release versioning, Semgrep in CI).

---

## 2. Versioning and commits

- SemVer in the workspace `Cargo.toml` (`[workspace.package] version`), shared by every crate. Tauri reads it from there. Bump at release, tag `vX.Y.Z`.
- Conventional Commits: `feat(discover): add arrivals row`. Subject imperative, lowercase, 72 characters max. Body only when the why is not obvious.
- Commit after each working step. Small commits are cheap; a lost afternoon is not.
- One logical change per commit, but do not split hairs: a feature, its tests and its migration go together.

---

## 3. Docs (minimal)

Four files, kept current, written for a developer or a fresh AI session that knows nothing:

- `README.md`: what Patina is, how to build and run the launcher and the provider, screenshot.
- `docs/architecture.md`: the crates, what each owns, how launcher and provider talk (one Mermaid diagram), the install layout on disk.
- `docs/provider-api.md`: every provider endpoint, request, response, errors. Update it in the same commit as any API change: the launcher and the provider depend on it.
- `docs/decisions.md`: one dated entry per "ask first" decision, three to five lines each (context, choice, why).

Plain Markdown that renders on GitHub. No emojis, no em dash or en dash in docs, UI copy or commit messages.

---

## 4. Code

### 4.1 Universal

- Readable beats clever. A developer who knows Rust should understand any function in a minute. If not, split it or rename things.
- Full-word names. Booleans as questions (`is_installed`). Functions start with a verb.
- Guard clauses and early returns. No nested ternaries or deeply chained combinators that do five things.
- Named constants, never magic numbers.
- Comments explain why, never what. No commented-out code. `TODO` only with a reason.
- Reuse before writing: search the codebase for an existing component, type or helper first. One concept, one name, one implementation.
- No speculative abstraction: no trait with one implementation unless it is a platform adapter (section 8.4) or a test seam.
- Never swallow an error. Every external call (HTTP, file, process, torrent client) has a timeout and a defined failure behaviour.
- No placeholders committed: no `todo!()`, `unimplemented!()`, fake return values or mock data in production paths.

### 4.2 Rust

- Stable Rust, edition 2024. Check the current stable version at project start and pin it in `rust-toolchain.toml`.
- `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean before commit.
- Errors: `thiserror` in library crates, `anyhow` only at binary entry points and Tauri command boundaries. Errors that reach the UI become a typed, serializable error with a message the user can act on.
- Async with `tokio`. Never block the runtime: file hashing, archive extraction and directory scans go to `spawn_blocking` or a worker.
- `unsafe` only with a comment proving why it is sound.
- Shared types between launcher and provider live in `crates/core` with `serde`. The provider API types are defined once, there.
- Database access with `sqlx` and compile-checked queries. Migrations in `migrations/`, never edit one that has been committed.
- Paths with `PathBuf` and `camino` where UTF-8 matters; never build paths by string concatenation. Must work on Windows and Linux.
- Logging with `tracing`. Never log keys, tokens or full file paths of user home directories at `info`.
- Tests where bugs are expensive, and they ship with the code:
  - file type and platform detection (section 8.6)
  - build and version detection on the provider
  - recommendation scoring
  - library importers (parse real sample files from each store, committed as fixtures)
  - download resume and checksum verification
  - provider auth and request lifecycle
- Integration tests for the provider against a real SQLite database, not mocks.

### 4.3 Frontend (launcher UI and provider admin UI)

- TypeScript `strict`. No `any`. Validate data coming from Tauri commands and the provider API with a schema (Zod), or generate the types from `crates/core` with `ts-rs` or `specta`.
- One component library shared by the launcher and the provider admin (`packages/ui`). Primitives first (button, input, card, dialog, tooltip, skeleton, empty state), then screens built from them.
- Styling through design tokens only (section 5.2). No raw hex values in components.
- Server and Tauri data through TanStack Query, never ad hoc fetches in `useEffect`.
- Virtualized lists and grids for the library and discover rows (thousands of games). Images lazy-loaded with fixed aspect ratios so nothing jumps.
- Semantic HTML, keyboard reachable, visible focus. Big Picture (section 8.17) reuses every component with a controller, so never hard-code mouse-only interactions.

### 4.4 Provider security (never relaxed)

The provider is a server that hands out files. Treat it as exposed to the internet even when it runs at home.

- Every request is authenticated. A client key is a UUIDv4 bearer token sent in the `Authorization` header over HTTPS only. Store only its hash (SHA-256 is enough for random 122-bit keys). Keys are per device or per user, revocable, with a label and a last-seen date.
- Authorization on every object: a key only sees the games and dependencies its owner allowed.
- Validate every input on the server. Uploaded archives are untrusted: reject path traversal (`..`, absolute paths, symlinks escaping the target) on extraction, cap total extracted size, never execute anything from an upload on the server.
- Rate-limit authentication and downloads.
- Downloads with HTTP range support and a checksum (BLAKE3 or SHA-256) published per file, verified by the launcher.
- Error responses never expose paths, SQL or stack traces.
- Admin UI behind its own login, separate from client keys, with CSRF protection.
- Third-party credentials (qBittorrent, Questarr, IGDB, SteamGridDB, the Discord bot token and OAuth client secret) come from config, never from the database in plain text, never sent to clients.

### 4.5 Config and secrets (never relaxed)

- One config module per binary reads the environment, validates it at startup, and stops with a list of missing names (never values).
- `.env.example` committed with every variable, a comment and a fake value. `.env` never committed, never created by you.
- Secrets in the provider container come from Docker secrets or environment set by the host, not from the image.
- Launcher-side secrets (provider key, store tokens) go in the OS keychain through the `keyring` crate, never in a plain config file.
- Agent rules: never read, print, create or edit `.env`, `.env.*` (except `.env.example`), key files or credential files. Never run `env`, `printenv`, `docker inspect` or `docker compose config`. If a secret appears in output, stop, say where without quoting it, and tell the user to rotate it.

`.claude/settings.json`:

```json
{
  "permissions": {
    "deny": [
      "Read(.env)",
      "Read(.env.*)",
      "Read(!.env.example)",
      "Read(secrets/**)",
      "Read(*.pem)",
      "Read(*.key)",
      "Read(**/prod.keys)",
      "Read(**/title.keys)",
      "Bash(env)",
      "Bash(printenv)",
      "Bash(printenv *)",
      "Bash(docker compose config)",
      "Bash(docker compose config *)"
    ]
  }
}
```

---

## 5. Design: polished, never generated-looking

The bar is Steam's library and store page, Netflix's browse rows, and the calm density of a good desktop app. Learn their rules, not their logo or exact colors.

### 5.1 Banned

- Decorative gradients (gradient text, gradient buttons, purple-to-blue anything). A gradient is allowed only as a scrim over cover art so text stays readable.
- Emojis anywhere in the UI. Use Lucide icons.
- Bouncing, floating, glowing decoration. Hover lift and scale on every card. Entrance animations on page load.
- Fake filler content: lorem ipsum, "John Doe", invented stats. Use real game metadata in dev builds.
- All-caps tracked labels above every heading, arrows appended to every button.

### 5.2 Tokens

- Dark theme first (game launchers are used in the evening, and cover art reads better on dark). Light theme later, from the same scales.
- Neutral scale slightly cool, never pure black on large surfaces. One accent color, reserved for the primary action (**Play**, **Install**, **Download**), focus rings and the selected state.
- Semantic colors for success, warning, danger, info. Never color alone for state: add an icon or label.
- One UI typeface (Inter, Geist or the system stack), self-hosted. Type scale from a 1.2 ratio. Two weights: regular and semibold. Tabular figures for sizes, speeds, playtime.
- Spacing on a 4 px grid: 4, 8, 12, 16, 24, 32, 48, 64. Radius scale of three values; nested elements get the smaller one.
- Motion: 100 to 250 ms, one easing curve, `transform` and `opacity` only, respect reduced motion. Motion is allowed where it explains: a row scrolling, a detail panel sliding in from the card, a progress bar.

### 5.3 Layout

- App shell: left sidebar (Home, Discover, Library, Downloads, Requests when a provider is linked, Settings), top bar with global search (`Ctrl+K`), main region. Sidebar collapses to icons on narrow windows.
- Discover and Home: horizontal rows of covers, Netflix style, each row a category with a title and a **See all** link. Rows scroll with mouse wheel, drag, arrow keys and controller.
- Library: Steam-style grid of portrait covers (2:3), with a filter bar (platform, store, installed, genre, tags, playtime, sort) and an optional list view. Filters live in the URL state so they survive navigation.
- Game page (same component from every entry point): hero banner with logo, primary action, platform and store badges, then tabs or sections for overview, stats (playtime, last played, achievements), tags, requirements and dependencies (emulator, firmware, runtime), versions, community links.
- Downloads page: Steam style. Current download with a live bandwidth graph, speed, ETA, size on disk, pause, resume, cancel; a queue you can reorder; completed and failed lists; a speed limit and schedule setting.
- Every view has loading (skeletons with fixed size), empty, error and success states.

### 5.4 Copy

- Sentence case everywhere. Buttons are verbs: **Install**, **Play**, **Request game**, **Notify me**.
- Errors say what happened and what to do. No apologies, no exclamation marks.

### 5.5 Expected behaviour

Escape closes the top layer, Back works and restores scroll position, links are real links where it applies, a double click on **Install** never queues twice, search is instant with highlighted matches, the last filters and sort are remembered.

### 5.6 Check when a screen is done

At a 1280 x 800 window and a 1920 x 1080 window, with keyboard only, in the dark theme. Then answer in one line each: what is the one memorable thing on this screen, and what did you remove.

---

## 6. Known AI traps (short)

- **Invented crates and APIs**: never add a dependency from memory. Check it exists on crates.io or npm, who publishes it, its recent downloads and last release. Read docs.rs for the pinned version before calling an API you are not sure of.
- **Outdated knowledge**: Tauri 2, Axum and sqlx changed a lot between versions. The pinned version's docs win over memory.
- **Gaming the tests**: never weaken, skip or delete a test to make it pass. If a test is wrong, say so and fix it in its own commit.
- **Claiming work not done**: report only what you ran in this session, with the command. Say what you did not check.
- **Scope creep**: change only what the task needs. Improvements you notice go in the report as suggestions.
- **Sycophancy**: no praise openers. If a request is risky or contradicts these rules, say why first, then do it if the user still wants it.
- **Looks right, behaves wrong**: run section 5.5 on every screen you change.
- **Copying instead of reusing**: search before writing a new component or helper.

---

## 7. Workflow and definition of done

1. Read the relevant code and `docs/architecture.md`.
2. Build the feature. Write tests for the parts listed in section 4.2.
3. Run `cargo fmt`, `cargo clippy`, `cargo test`, the frontend lint and type check. Fix what they report.
4. Update `docs/provider-api.md` or `docs/architecture.md` if the change touches them.
5. Commit.
6. Report in five lines or fewer: what changed, what you verified and how, what you did not verify, what is left open.

Done means: it builds, the checks pass, the feature works in the running app (you launched it, or you say you did not), no secret or placeholder in the diff, and the UI states from section 5.3 exist.

---

## 8. Project: Patina

### 8.1 What it is

Patina is a desktop game launcher written in Rust that brings every game a person owns into one library: PC stores (Steam, GOG, Epic and others) and console games played through emulators, old and new. It adds its own discovery feed that recommends games from every platform based on what the user actually plays.

Its companion, **Patina Depot**, is a self-hosted server (Rust, in Docker) that hosts a personal game collection and its dependencies (firmware, BIOS, runtimes) for the launchers linked to it. A launcher without a Depot is a full launcher and discovery app; a launcher linked to a Depot can also request and download games from it.

Users: the owner of a Depot, and the people they give keys to (family, friends). Platforms: Windows, Linux (the owner uses Arch Linux) and Steam Deck and other handhelds. macOS is out of scope. UI language: English first, French second. Docs: English.

Decided in the interview (2026-12-20), to record in `docs/decisions.md` at bootstrap:

- Launcher UI: Tauri 2 with React and TypeScript.
- Visual style: clean dark Steam-like UI, no glassmorphism.
- Depot access: three modes chosen in the Depot settings (LAN only, Tailscale, public internet).
- Stores: every store in section 8.4, Steam first.
- Recommendations: local by default; pooled play data across a Depot only for users who opt in.
- Emulators: several options per platform, the user picks; the option whose firmware the linked Depot has gets a **Recommended** badge.
- Extra features: all of section 8.8.

### 8.2 Repository layout

```text
crates/
  core/        Shared types: game, platform, file format, provider API types, recommendation model
  importers/   One module per store or source (Steam, GOG, Epic, emulators, manual folder)
  emulators/   Emulator registry: download, install, update, configure, launch
  metadata/    Metadata and artwork clients and cache (IGDB, SteamGridDB, Steam store, ScreenScraper)
  recommend/   Play tracking and recommendation scoring
  launcher/    Tauri 2 backend: commands, downloads, install manager, provider client
  search/      Local search index (Tantivy)
  mods/        Mod sources, staging, profiles, modpacks
  input/       Controller detection, emulator mappings, remapping
  provider/    Patina Depot: Axum server, scanner, build detection, requests, admin API
  social/      Depot social: profiles, friends, feed, chat, groups, recaps (used by provider)
  discord-bot/ Discord bot and slash commands (serenity, poise)
apps/
  launcher/    Launcher UI (React, TypeScript, Tailwind), desktop and Big Picture mode
  depot-admin/ Depot admin UI (same stack)
  mobile/      Mobile companion (Tauri 2 mobile)
  website/     Static project website
packages/
  ui/          Shared component library and design tokens
docs/
```

Stack: Tauri 2 with React, TypeScript and Tailwind for the launcher UI; Axum with sqlx and SQLite for the Depot; Docker Compose for the Depot.

### 8.3 Sidebar sections

- **Home**: continue playing, recently added, installed, a few recommended rows.
- **Discover**: Netflix-style rows across every platform and era: recommended for you (with a match percentage), new arrivals, upcoming, because you played X, top in a genre, classics from a console you play. Filters for platform, genre, year, price, and owned or not owned.
- **Library**: Steam-style cover grid of everything owned or installed, with filters and sort (section 5.3).
- **Downloads**: Steam-style download manager (section 5.3).
- **Requests**: only when a Depot is linked. The user's requests and their status.
- **Settings**: accounts, storage locations, emulators, content filter, Depot link, bandwidth.

### 8.4 Launcher features

- **Library import**: one adapter per source, behind a shared trait (`LibrarySource`), in this order: Steam (local `libraryfolders.vdf` plus Web API for owned games and playtime), GOG, Epic, itch.io, then EA, Ubisoft, Battle.net and Xbox (detect installed games and launch them through their own clients), then Amazon and others. Manual folders for ROMs and DRM-free games. Duplicates across stores are merged into one game with several sources.
- **Game page**: one component for every entry point (section 5.3). Shows platform, store, file format, dependencies (emulator, firmware, runtime) and whether each is satisfied.
- **Discover without a Depot**: browse only. Each game links out to the stores where it can be bought, with prices.
- **Discover with a Depot**: for a game the Depot has, **Download**. For one it does not have, **Request game**, then **Notify me** when the owner makes it available.
- **Emulators**: each platform offers several emulators (section 8.6). The user picks one per platform, and can override it per game. Patina installs and updates them from their official release pages, keeps one config profile per emulator, and launches games with the right emulator and arguments. An emulator whose required firmware or BIOS is available on the linked Depot shows a **Recommended** badge; without a Depot, the first option in section 8.6 is the default. Firmware, BIOS and keys are imported from a local file chosen by the user, or downloaded from the user's linked Depot. Patina never fetches them from third-party sites.
- **Linux runners**: Windows games run through Proton or Wine (Proton-GE downloadable from its official releases), one prefix per game, with the ProtonDB rating shown on the game page.
- **Big Picture mode**: a full-screen, controller-first mode for the couch, TVs, the Steam Deck and other handhelds (section 8.17).
- **Play tracking**: playtime and sessions for every game launched through Patina, plus playtime imported from stores, feed the recommendation model.
- **Recommendations**: content-based first (genres, themes, tags, platform, era, weighted by playtime and recency), shown as a match percentage. Collaborative signals across users of the same Depot later, if the owner enables it.
- **Recommendation privacy**: play data stays on the launcher unless the user turns on sharing with their Depot. Pooled "people on this Depot also played" rows use only users who opted in.
- **Content filter**: adult and erotic games are hidden everywhere (Discover, search, recommendations), using metadata themes and store content descriptors. On by default.
- **Profiles**: several profiles per launcher, each with its own library view, playtime and age-rating limit (PEGI or ESRB). A child profile cannot change its own limit.
- **Updates**: when the Depot detects a new build of a game the user has installed, the game page shows **Update**, with the version change and download size.

### 8.5 Patina Depot features

- Runs as a Docker container with a web admin UI.
- **Access modes**, chosen in the Depot settings:
  - **LAN only**: listens on the local network, announced to launchers by mDNS.
  - **Tailscale**: reachable only through the owner's tailnet.
  - **Public**: behind a reverse proxy with HTTPS. This mode refuses to start without a TLS setup, and turns on stricter rate limits and failed-auth lockout.
  The section 4.4 rules apply in every mode.
- **Import**: the owner uploads or points to a file or folder. The Depot extracts archives safely (section 4.4), identifies the game, and lets the owner confirm or correct the match. Identification order: hash match against No-Intro and Redump DAT files (exact), then title IDs and file metadata, then file name and metadata search.
- **Executable selection**: for PC games, the Depot proposes the likely executable and the owner confirms it. Stored as part of the game's launch manifest.
- **Build detection**: the Depot recognizes a new version of an existing game (from version files, executable metadata, title IDs and update files for consoles) and offers it as an update.
- **Dependencies**: firmware, BIOS, runtimes and redistributables the owner has, served to linked launchers that need them.
- **Requests**: linked users request games or dependencies. The owner fulfils a request by hand, or connects Questarr and qBittorrent so a request can be searched and queued automatically, with the owner approving each one before anything is downloaded.
- **Keys**: the owner creates a UUIDv4 client key per person or device, with a label, permissions, and revocation (section 4.4).
- **File types**: each game records its platform and file format (section 8.6), so the launcher picks the right emulator and the Depot can list formats.

### 8.6 Platforms and file formats

| Platform | Emulator options (first is the default) | Formats |
|---|---|---|
| Nintendo Switch | Eden, Ryubing (Ryujinx fork), Citron | `nsp`, `xci`, `nsz`, `xcz`, plus update and DLC `nsp` |
| Nintendo 3DS | Azahar, RetroArch (Citra core) | `3ds`, `cci`, `cia` |
| Wii U | Cemu | `wua`, `wud`, `wux`, `rpx` folder |
| GameCube, Wii | Dolphin, RetroArch (Dolphin core) | `iso`, `rvz`, `gcz`, `wbfs` |
| Nintendo DS | melonDS, DeSmuME | `nds` |
| Nintendo 64 | RetroArch (Mupen64Plus-Next), simple64 | `z64`, `n64`, `v64` |
| NES, SNES, GB, GBC, GBA | RetroArch cores (Mesen, Snes9x, Gambatte, mGBA), mGBA standalone | `nes`, `sfc`, `smc`, `gb`, `gbc`, `gba` |
| PlayStation | DuckStation, RetroArch (Beetle PSX) | `cue` + `bin`, `chd`, `pbp` |
| PlayStation 2 | PCSX2 | `iso`, `chd`, `cso` |
| PlayStation 3 | RPCS3 | game folder, `iso`, `pkg` + `rap` |
| PlayStation 4 | shadPS4 (experimental, flagged as such) | `pkg`, game folder |
| PlayStation Portable | PPSSPP | `iso`, `cso`, `chd` |
| Xbox 360 | Xenia Canary | `iso`, `xex`, GOD containers |
| Sega (Genesis, Saturn, Dreamcast) | RetroArch (Genesis Plus GX, Beetle Saturn, Flycast), Flycast standalone | `md`, `bin`, `cue`, `chd`, `gdi` |
| PC | native, or Proton and Wine on Linux | installer or folder with a chosen executable |

Check every emulator's current state (maintained, official download page, license) at the start of the milestone that adds it. Projects in this space fork and die often.

PlayStation 5, Xbox Series and other platforms without a usable emulator appear in Discover with store links only. The table is data in `crates/core`, not hard-coded logic, so a new platform is a new row.

### 8.7 External data sources

IGDB (metadata, themes, release dates, platforms), SteamGridDB (covers, heroes, logos), Steam store API (prices, tags, content descriptors), IsThereAnyDeal (prices across stores), ScreenScraper (retro artwork and hashes), HowLongToBeat (time to beat). Each client caches responses on disk and respects the provider's rate limits and terms.

### 8.8 Extra features

- **Hash identification**: No-Intro and Redump DAT files on the Depot, and on the launcher for local ROM folders. A verified dump gets a **Verified** badge.
- **Saves**: backup and sync of PC saves with Ludusavi's manifest, and emulator saves and save states, to the Depot when linked or to a local folder.
- **Achievements**: store achievements where the store exposes them, RetroAchievements for emulated games, shown in the game page stats.
- **Wishlist and prices**: wishlist from Discover, price alerts from IsThereAnyDeal, a notification when a wishlisted game drops in price or appears on the Depot.
- **LAN downloads**: a launcher downloads a game from another launcher on the same network that already has it, verified against the Depot's checksums.
- **Small extras**: HowLongToBeat times on the game page, Discord Rich Presence, a yearly playtime summary.

### 8.9 Notifications, storage, updates, customization

**Notifications**: an in-app notification center plus OS notifications, for a request that is ready, an available update, a price drop, a friend's activity. Each type can be turned off in settings.

**Social (between users of the same Depot)**:

- Friends list with online status and the game being played.
- Activity feed: started playing, achievement unlocked, new game on the Depot. Users can hide their own activity.
- Reviews and ratings on the game page, written by Depot users, with a thumbs or 1-to-5 score (decide at milestone).

**Depot storage**:

- Several storage paths (disks, NAS shares), with per-platform folders.
- Optional compression on import: `nsp` to `nsz`, disc images to `chd`, GameCube and Wii to `rvz`. The original is kept until the compressed file is verified. The launcher only receives formats its chosen emulator can read, and converts back if needed.
- Duplicate detection by hash and a disk usage dashboard (per platform, per game, per storage path).
- Per-key quotas (bytes per day or per month), editable by the owner at any time, with the usage shown in the admin UI and on the user's Downloads page.

**Updates**: delta patches by chunk (content-defined chunking, so moved data is not downloaded again), with a full download fallback. The download page shows the patch size, not the full game size.

**Customization**:

- Edit any game's metadata and art (cover, hero, logo, name, tags). Edits survive metadata refreshes.
- Collections: manual ones, and smart ones saved from Library filters.
- Accent color and grid density (compact or comfortable), from the design tokens.
- Themes and plugins: themes are token files; plugins are sandboxed WebAssembly modules with declared permissions (for example a new library source or a metadata provider). No plugin gets file or network access it did not declare and the user did not approve.

**Game page community section**: curated links (official site, PCGamingWiki, wiki, subreddit), news and patch notes (Steam news and store feeds), emulator compatibility (each emulator's public compatibility list, plus reports from Depot users), and mods (Nexus Mods and mod.io links first, mod installation later).

**Requests**: every request has a status timeline. A manual request shows requested, approved, ready. A request handled by Questarr shows the detailed stages: requested, approved, searching, found, downloading, importing, ready, with progress during the download.

**Launcher extras**:

- Self-update for the launcher and the Depot, with a stable and a beta channel, signed updates (Tauri updater signatures for the launcher, image tags for the Depot).
- In-game overlay: playtime, friends, screenshots, recording. Windows first; on Linux, through gamescope where available, otherwise a notification-only fallback. Overlay never injects into games with anti-cheat; those get the fallback.
- Screenshots and recordings gallery per game, synced to the Depot when linked.
- Automatic clips, like Medal: a rolling replay buffer (30 seconds by default, configurable), saved automatically on an achievement unlock and on a hotkey. Each automatic capture can be turned off. Uses hardware encoding (NVENC, AMF, VA-API) so it costs no visible performance.
- Backup and export: library, profiles, collections, metadata edits and settings to one file, importable on another machine. No keys or tokens in the export.

### 8.10 License, accounts, install layout, background, stats

**License**: GPL-3.0, public repository. Add `LICENSE` at bootstrap and `cargo-deny` in CI to block dependencies with incompatible licenses. Public means no secret, no real key and no copyrighted game file ever enters the repository, fixtures included (use homebrew ROMs and generated files as test data).

**Accounts**: local profiles work fully offline. Linking a Depot adds a Depot account (client key plus username and display name), which the social features use. One local profile can link to one Depot account.

**Install layout**: library folders per drive, like Steam, and games can be moved between them. Inside each library folder:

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

The `.patina` folder holds everything needed to show and launch the game, so a moved, restored or reinstalled library never downloads art or metadata again. Steam, GOG and Epic games installed by their own clients stay where those clients put them; their `.patina` data lives in the launcher's data folder instead.

**Sharing metadata with the Depot**: a setting, on by default, lets the launcher send its game metadata, art choices and play data to the linked Depot, which uses them for the social features and to fill in games other users have. Play data still follows the opt-in rule for recommendations (section 8.4).

**Background behaviour**: every item is a setting, on by default:

- system tray and start with the OS
- pre-download Depot updates for installed games
- auto-scan library folders and ROM folders for new games
- background downloads (updates, pre-downloads) only when idle or in a time window (default 01:00 to 07:00 local time), and paused while a game runs. Downloads the user starts by hand begin immediately.

**Game setup**: if the Depot has a setup manifest for the game (redistributables, DirectX, launch arguments, prefix tweaks on Linux), the launcher runs it once after install. Otherwise it shows a checklist of the steps the user must complete before first launch, and the user can submit the result back to the Depot owner as a manifest.

**Depot owner dashboard**:

- users and keys: activity, last seen, downloads, bandwidth and quota use
- popular games: most downloaded and most played
- health: free disk space per storage path, failed imports, Questarr and qBittorrent status
- pending work: requests to approve, unmatched imports, games missing an executable or a setup manifest

**Discover additions**:

- free games tracker (Epic weekly free games, Steam free weekends, store giveaways), with a notification option
- release calendar for wishlisted games and followed series
- the match percentage is explained on hover and on the game page: "You played Hades 40 h, likes roguelites and fast combat"

**Stats**:

- per-game charts: sessions over time, total, average session length
- profile stats page: top games, platforms, genres, streaks
- year in review, exportable as an image
- completion tracking: backlog, playing, beaten, abandoned, with HowLongToBeat times

### 8.11 Depot import, recommendation learning, protocol, uninstall

**Depot import**: two entry points, one review queue.

- **Watch folders**: the owner points the Depot at one or more folders. New files are hashed, matched and added to the review queue. Bulk imports run in the background with progress in the dashboard.
- **Folder scan and reorganization**: the Depot scans its watch folders and storage paths, including files already there before the Depot was installed, and reorganizes everything into the same layout as the launcher (`<storage>/<platform>/<format>/<game>/`, with a `.patina` folder per game).
  - **Archives**: `zip`, `7z`, `rar` (multi-part included), `tar.*`, and archives nested inside archives. The Depot lists an archive's contents and hashes them without a full extraction where the format allows, then extracts into the target layout. Safety rules from section 4.4 apply (no path traversal, size cap, nothing executed).
  - **Mixed folders**: a folder holding a base game, updates and DLC (for example a Switch `nsp` plus update `nsp` files) is split by type and attached to the same game. Loose files of a multi-file game (`cue` with its `bin` files, a PS3 game folder) stay together.
  - **Plan first**: the reorganization is shown as a plan (from, to, size, what gets extracted) in the review queue. The owner applies all of it, part of it, or none. Auto-apply is a setting, off by default, and only ever applies to hash-verified matches.
  - **Originals**: after the extracted or moved files are verified by checksum, the original archive is deleted, kept, or moved to an archive folder, according to a setting (default: keep for 7 days). Files still seeding in qBittorrent are never moved or deleted: the Depot hard-links them into the layout (or copies across disks) and leaves the original in place.
  - Every move is logged with an undo action in the admin UI.
- **Upload wizard**: upload one game in the browser, then step through match, version, executable (PC), dependencies, setup manifest, and confirm.
- **Matching**: a hash match (No-Intro, Redump) is accepted automatically. Anything else shows the top three matches with a confidence percentage, and a manual search. The owner picks one, or marks the file as not a game (a dependency, an update, a DLC).

**Recommendation learning**:

- explicit: thumbs up, thumbs down and **Not interested** on every card and game page
- implicit: playtime, sessions, replays, completion, and quitting early (under 20 minutes total) as a negative signal
- a **Taste profile** page where the user sees and edits the genres, tags, platforms and eras the model thinks they like
- a **Something different** row in Discover with well-rated games outside the usual tastes, so the feed does not narrow forever
- every signal stays on the launcher unless the user opts in to sharing (section 8.4)

**Launcher and Depot protocol**: a REST JSON API for everything request-response (library, downloads, requests, admin), plus one WebSocket per launcher for live events: presence, chat, game invites, request status, download progress, notifications. Both are in the Depot (Axum), in Rust. Message types are defined once in `crates/core` and documented in `docs/provider-api.md`.

**Social network on the Depot**:

- profiles with display name, avatar, now playing, favorite games, stats and reviews
- friends, presence (online, in game, away), activity feed (section 8.9)
- chat: direct messages between friends and group channels, text plus game links and screenshots
- game invites: invite a friend to the game you are playing. For emulated netplay games, the invite carries the netplay host details (section below). For PC games, it opens the game on the friend's side and uses the store's own join flow where one exists.
- moderation for the owner: mute, block, delete messages, disable chat for a key
- **Discord sync**: Discord Rich Presence shows the current game, its art from `.patina`, and elapsed time, for every game launched by Patina including emulated ones. Users can link their Discord account (OAuth) to show their Discord name on their profile and find Depot friends who are Discord friends. Presence sync can be turned off.

**Netplay**: games with netplay support in their emulator (RetroArch, Dolphin, PPSSPP, and others) are flagged on the game page. **Host** and **Join** launch the emulator with netplay settings prefilled, and a Depot invite sends the host details to the friend. Patina does not relay game traffic; connections go directly or over Tailscale.

**Uninstall**:

- saves and the `.patina` data are kept, so a reinstall restores everything
- before uninstalling, offer to back up saves to the Depot or a local folder
- when a drive is almost full, suggest games not played for a long time, largest first
- recycle bin: uninstalled files are kept for a retention period, then deleted. Setting: off, 1, 7 (default) or 30 days. The Downloads page lists games in the recycle bin with **Restore**.

**Accessibility**:

- text size follows the OS, with an override; high-contrast theme from the same tokens
- reduced motion follows the OS, with an override: no row scroll animation, no trailers, no animated transitions
- every action reachable by keyboard and controller; every control labelled for screen readers; focus always visible

### 8.12 Social network and Discord

This section extends the social features of sections 8.9 and 8.11. Everything here lives in the Depot, in Rust.

**Profile page**:

- **Header**: avatar, display name, status message, banner chosen from any game's hero art, accent color, bio, Discord name if linked, presence.
- **Showcase**: pinned favorite games, best clips and screenshots (chosen by the user), rarest achievements (by unlock rate on the Depot and on RetroAchievements).
- **Stats**: total playtime, top platforms and genres, games beaten, current and longest play streak, recent games.
- **Taste card**: the user's top tags and genres, and a taste match percentage with the person viewing the profile, with the games they both love.
- **Played together**: friends this user plays with most, and their shared games.

**Recaps**:

- **Year in review**: generated in early December, published on 1 January local time. Total playtime, top games, top platform, games beaten, rarest achievement, best clip, most-played-with friend, taste evolution. Shown as a full-screen story in the launcher, posted to the Depot feed if the user agrees.
- **Depot recap**: the same idea for the whole Depot, yearly: most played games, most active players, games played together the most, new games added, requests fulfilled. Players who opted out of sharing are left out.

**Activity feed**:

- **Automatic events**: started playing, beat a game, rare achievement, new clip, new game on the Depot, request fulfilled.
- **Played together**: when two or more friends play the same game at overlapping times (same netplay session, a Patina invite, or the same multiplayer game at the same time), the feed shows one event: "Maxime and Léo played Mario Kart 8 together for 2 h".
- **Posts**: users write posts with text, screenshots, clips and game tags.
- **Reactions and comments** on every post and event.
- **Grouping**: several events from the same user in one evening become one entry ("Maxime played 3 games tonight"), expandable.

**Groups and clubs**:

- Groups with a name, banner, members, roles (owner, moderator, member), a chat channel and a shared collection of games.
- **Events**: scheduled game nights with a game, a time, RSVP, and a reminder notification. An event can launch a netplay host or send invites when it starts.
- **Challenges**: created by a group or the Depot owner, with a goal (beat a game, most playtime in a week, unlock an achievement, fastest time where an emulator or RetroAchievements provides it), a deadline and a result board.
- **Leaderboards**: per game and per group, on playtime, achievements and RetroAchievements points.

**Privacy controls**:

- **Visibility per section** (profile, stats, showcase, activity, played together): everyone on the Depot, friends, or only me. Default: friends.
- **Invisible mode**: appear offline, no presence, no Discord Rich Presence.
- **Hidden games**: never shown in the feed, stats, recaps or Discord.
- **Pause tracking**: play without recording playtime or activity, with a visible indicator while it is on.
- Privacy rules are enforced by the Depot on every response, not by hiding things in the UI.

**Public profile link**: a read-only web page of the profile, served by the Depot, off by default. It shows only sections set to everyone, never presence or chat. It is only reachable outside the home network when the Depot runs in public mode (section 8.5).

**Discord**:

- **Rich Presence** from the launcher: game name, art from `.patina`, platform, elapsed time, and a **Join** button for netplay invites and Patina invites.
- **Discord login (OAuth)**: sign in to the Depot with Discord. Avatar and name are imported. A new Discord account still needs the owner's approval or an invite key before it gets access.
- **Discord bot** for the owner's Discord server, built in Rust with `serenity` and `poise` (verify versions on crates.io at the milestone):
  - posts activity, played-together events, new games on the Depot, fulfilled requests and recaps in channels chosen by the owner
  - respects every privacy setting: nothing hidden from the Depot feed appears in Discord
  - slash commands: `/request <game>`, `/status <request>`, `/recap [user]`, `/whoplays <game>`, `/profile [user]`
  - a Discord user can only run commands once their Discord account is linked to a Depot account
- Voice is not in the plan. Users talk on Discord.

### 8.13 Onboarding, mobile, mods, search, distribution

**Onboarding (first launch)**, in this order, each step skippable:

1. **Choose library drives**: list drives with free space, pick one or more library folders (section 8.10).
2. **Detect**: scan the PC for installed stores (Steam, GOG, Epic, and the others in section 8.4), installed emulators, and folders that contain ROMs and disc images.
3. **Import**:
   - Store games are imported as they are: Patina reads the store's library and launches each game through the store's own launch link or shortcut. Their files are never moved.
   - Emulator files found in random folders are identified (hash first, section 8.11), then Patina offers to reorganize them into the library layout (`<platform>/<format>/<game>`). It shows the full plan first (from, to, size), moves only after the user confirms, and keeps an undo log so the move can be reversed. Copy instead of move is an option.
   - Existing emulator installs are registered, with their config kept.
4. **Pick tastes**: choose a few loved games to seed recommendations.
5. **Link Depot and Discord**: paste the client key or scan a QR code shown by the Depot admin UI, then optional Discord login.

**Mobile companion (Tauri 2 mobile, Android first, iOS later)**: remote install only. Browse the library and Discover from the phone, pick a game, choose the target PC and drive, and queue the download there. Shows download progress for each PC. Pairs with a PC through the Depot, or by QR code on the same network without a Depot. Reuses `packages/ui` and `crates/core`.

**Depots**: one Depot per launcher for now. Every Depot-related record (keys, downloads, social data, requests) still stores a `depot_id`, so linking several Depots later does not need a data migration.

**Mods**:

- Install mods from Nexus Mods and mod.io, per game, with enable, disable, load order and conflict warnings. Nexus downloads use the user's own API key and the `nxm://` link handler (the Nexus API only allows direct downloads for premium accounts; check their current terms at the milestone). mod.io uses its official API.
- **Mod profiles**: several mod setups per game, switch in one click. Mods are staged outside the game folder and linked in (hard links or a virtual file layer), so switching never corrupts the base game.
- **Emulator mods and cheats**: Switch mods and cheats per title ID and build ID, texture packs, and cheat files for emulators that support them. Cheats are off by default and never active in netplay sessions or for achievements.
- **Shared setups and modpacks**: a user exports a mod profile as a modpack (list of mods, versions, load order, config files) and publishes it to the Depot. Other users install it in one click. Community modpacks have a page with description, author, game version, ratings and comments. Modpacks reference mods by their source; the Depot hosts the mod files only when the mod's license allows redistribution.

**Search** (`Ctrl+K`, one box for everything):

- games, people, groups, collections, settings and commands
- results labelled by where the game is: owned, installed, on the Depot, requestable, buyable (with price)
- local index (Tantivy) of the library and cached metadata, typo tolerant, instant, works offline; Depot and store results join when online

**Crash reports**: opt-in, sent only to the user's own Depot, never to a third party. A report holds the error, stack trace, versions and OS, with file paths and user names stripped. The Depot dashboard lists them for the owner.

**Distribution**:

- GitHub Releases with a Windows installer (signed when possible), an AppImage, and an AUR package (`patina-bin`) for Arch.
- The Depot as a Docker image on GitHub Container Registry, with a ready `compose.yaml`.
- A website with screenshots, features and downloads, built as a static site in the same repository.

### 8.14 Emulator data, controllers, performance, progress, launching

**Shared emulator data (through the Depot)**:

- **Shader caches**: users upload caches per game, emulator and emulator version, so others skip the first-play stutter. A cache is only offered when the emulator version matches, and also the GPU vendor and driver family when the cache type depends on them. The launcher backs up the local cache before replacing it.
- **Per-game emulator configs**: the best known settings per game (resolution, accuracy options, patches), shared by users, applied in one click and reversible.
- **Per-device presets**: each config can have variants for Steam Deck, low-end and high-end PCs. The launcher picks the preset matching the current hardware and shows which one is active.
- Shared configs are data only. They never contain scripts or executables.

**Controllers**:

- **Auto-config**: detect the controller (SDL game controller database) and write the matching input mapping for each installed emulator.
- **Remapping like Steam Input**: per-game layouts, gyro to mouse or stick, action sets, shortcuts. Implemented with a virtual controller device: `uinput` on Linux; on Windows, check the current state of virtual gamepad drivers at the milestone (ViGEmBus is retired) and pick a maintained option.
- **Hotkey combos**: defaults such as Select+Start to quit, Select+R1 save state, Select+L1 load state, Select+Y screenshot, editable globally and per game.
- **Shared layouts**: users publish layouts per game and per controller to the Depot, with ratings.

**Performance**:

- **Overlay**: FPS, frame time, CPU, GPU, RAM, temperatures. MangoHud on Linux (installed and configured by Patina), Patina's own overlay on Windows (section 8.9).
- **Session report** after each session: average and 1% low FPS, stutter count, temperatures, with a chart on the game page.
- **Can I run it?**: the game page compares the PC's hardware with the minimum and recommended requirements, and for emulated games with the emulator's known needs.
- **Community reports**: Depot users share their results per hardware and preset, shown on the game page ("Steam Deck, preset Deck: 40 FPS average").

**Save sync conflicts**: the newest save wins automatically. The other one is kept in the save history with its date, device and playtime, and can be restored from the game page.

**Depot administration**:

- Scheduled backups of the database and config (not the game files) to a folder, a NAS share or S3-compatible storage, with retention and a tested restore command documented in `docs/architecture.md`.
- Health alerts to the owner (disk almost full, import failed, Questarr or qBittorrent unreachable, backup failed) through in-app and OS notifications, and the Discord bot when it is set up.

**Patina badges and progress**:

- **Badges**: cross-platform badges earned from play history ("Beat 10 retro games", "Played 5 platforms", "Played together 50 hours"), shown on the profile showcase.
- **Levels and XP**: a profile level from playtime, completions and badges. XP gains are capped per day so idling does not farm levels.
- **Backlog goals**: yearly or custom goals ("Beat 12 games this year") with progress on the profile and in the year in review.
- Cheats and paused tracking earn nothing.

**Launching a game**:

- **Per-game launch options**: arguments, environment variables, emulator, runner (native, Wine, Proton version), prefix, working directory.
- **Pre and post scripts**: a command run before and after the game. Scripts are local only, set by the user on their own machine, never received from the Depot or a shared config.
- **Multiple versions**: keep several installed builds of a game and choose which one to launch; the Depot keeps old builds when the owner allows it.
- **Desktop shortcuts**: create shortcuts and start menu entries that launch the game through Patina (`patina://launch/<game-id>`), so playtime is still tracked.

### 8.15 Offline, languages, PC achievements, final decisions

**No lending**: there are no game slots. Every game on the Depot is available to every key the owner allows, at the same time.

**Offline**:

- Everything installed works without internet or the Depot: library, launching, playtime tracking, saves, stats, search. Changes sync when the connection comes back (saves follow the newest-wins rule of section 8.14).
- Depot downloads stay playable offline forever by default. The owner can set an offline grace period per key instead (for example 30 days): after that, Depot games of that key need one check-in with the Depot before they launch again. Games from stores and local ROMs are never affected.
- Social actions made offline (posts, reviews, reactions, chat messages, requests) are queued and sent when the Depot is reachable, in order, with a visible "pending" label.

**Languages**:

- English and French complete from milestone 1. Every UI string goes through Fluent (`.ftl` files, `fluent-rs` on the Rust side and the matching JS bindings in the UI); no hard-coded strings.
- Community translations through Weblate (free for open source projects), synced with the `.ftl` files in the repository.
- Game metadata (names, descriptions, tags) in the user's language when the source provides it, English otherwise.
- Dates, numbers and sizes follow the OS locale, with an override in settings. French formats: `20/12/2026`, `14:30`, `1 234,5 Go`, non-breaking spaces before `:` `;` `?` `!`.

**Achievements for PC games without store achievements**:

- **Patina milestones per game**, automatic: first launch, 1 h, 10 h, beaten (marked by the user or detected by the store), 100 % (completion tracking with HowLongToBeat), shown with the other achievements on the game page and counted for badges.
- **Steam achievement list for non-Steam copies** (GOG, DRM-free, Depot): the game page shows the Steam achievement list with icons and descriptions, and the user ticks the ones they earned by hand. Hand-ticked achievements are labelled as self-reported and do not count for leaderboards.

**Parental controls**: none beyond the age-rating filter per profile from section 8.4.

**Final decisions**: SQLite for the Depot (one file, backed up by section 8.14). AppImage for Linux and Steam Deck, with Tauri's self-updater; the AUR package stays. No Flatpak.

### 8.16 More features

**Choosing what to play**:

- **What should I play?**: a picker that asks mood (relaxed, intense, story, competitive), time available, and solo or co-op, then suggests three games from the library, with a reroll.
- **I have 30 minutes**: a Library and Home filter for games with short average sessions (from the user's own sessions and HowLongToBeat), or close to being finished.
- **Backlog roulette**: a random pick from the backlog (section 8.10), with reroll and "not tonight".
- **Quick resume**: quitting an emulated game saves an automatic state, and **Resume** on the game page restores it. One quick-resume slot per game, separate from the user's own save states, never used in netplay or for achievements.

**Retro and emulation**:

- **ROM patches**: fan translations and romhacks (IPS, BPS, UPS, xdelta) attached to a game and applied at launch to a temporary copy. The original file is never changed. Patches are matched to the ROM by hash; a wrong base ROM is refused with a clear message.
- **CRT shaders and bezels**: presets per platform (none, sharp, CRT, handheld LCD), one toggle on the game page, using each emulator's shader support (RetroArch slang shaders where available).
- **Save state sharing**: send a save state to a friend through the Depot, tied to the game, its hash and the emulator version; the friend's launcher warns when their version differs.
- **Box art and manuals**: 3D box art, cartridge and disc scans, and manuals from ScreenScraper, with a manual viewer on the game page.

**Native ports from decompilation projects**: some console games have open source PC ports built from decompilation or recompilation projects on GitHub (for example Ship of Harkinian and Zelda64Recomp). The game page shows **Native port available** when one exists for a game in the library. A setting (off by default) lets Patina install those ports from their official GitHub releases and set them up with the user's own ROM or game files, which the port needs to extract its assets. Patina never downloads game assets for a port. The list of supported ports is data in `crates/core`, checked for each port's current status before it is added.

**Streaming and remote play**:

- **Sunshine and Moonlight**: Patina registers its games in Sunshine on the host PC, so a Moonlight client (Steam Deck, phone, TV) sees them. Playtime is tracked on the host.
- **Wake-on-LAN**: the mobile companion and other launchers can wake the gaming PC before a remote install or a stream.
- **Stream helpers**: OBS WebSocket integration to switch scenes on game launch and quit, and the current game exposed for overlays and Twitch titles.

**Storage helpers**:

- **Hot and cold drives**: suggest moving rarely played games to a slower drive and active ones to the fastest one, with one-click moves.
- **Install from a drive**: copy a game between PCs with a USB drive or network share, verified by checksum, registered as if downloaded.
- **Archive and restore**: uninstall a game but keep a compressed local archive, restored without downloading.
- **Space forecast**: the Downloads page shows free space per drive after the whole queue finishes, and warns before a download that would not fit.

**Display and system per game**:

- Resolution and refresh rate switch per game, restored on quit (Windows display APIs; on Linux through gamescope, or `kscreen-doctor` and `wlr-randr` where available).
- HDR toggle per game for games and emulators that support it.
- Power profiles: performance on launch, back to the previous profile on quit (Windows power plans, `power-profiles-daemon` on Linux).
- **Quick menu**: a shortcut (keyboard and controller) that opens a small overlay menu during play with performance preset, FPS cap, power profile, emulator resolution scale, save and load state, screenshot, clip, and quit. TDP control only where the device exposes it safely. On a Steam Deck in Game Mode, Steam's own quick access menu stays the system menu; Patina's menu holds only what Steam's does not have.

**Fun extras**:

- **Soundtrack player**: play a game's soundtrack in the launcher when its files are available locally or on the Depot.
- **Speedrun timer**: a LiveSplit-style timer with splits per game, importing LiveSplit split files, and auto-splitting where the emulator exposes memory to a script.
- **Screenshot editor**: crop, annotate, blur, then share to the Depot feed.
- **Game night mode**: a Big Picture view showing only local co-op and party games installed, with guest controller profiles that do not record playtime on anyone's profile.

**Discovery extras**:

- **Price history charts** on the game page from IsThereAnyDeal: lowest price ever, current deal, and per-store history.
- **Series and franchise pages**: every game of a series across platforms and eras, with what the user owns, has installed, or can get.
- **Multiplayer filters**: local co-op, split screen, online, crossplay, player counts, in Discover and Library.
- **Remakes and ports**: "Also on" links between the original, remasters, remakes, ports and native decompilation ports.

### 8.17 Big Picture mode

Big Picture is the same app in a 10-foot layout, not a second app: same data, same components with a larger size scale, same features.

**Home layout**: the focused game fills the background with its hero art, logo and primary action (**Play**, **Resume**, **Install**). Rows of covers sit below (continue playing, recently added, recommended, Depot new arrivals, friends playing). Moving focus between covers changes the background.

**Starting Big Picture** (each a setting):

- the controller's Home button (Xbox Guide, PlayStation, Switch Home) opens Big Picture from anywhere. On Windows, check at the milestone how to claim the Guide button alongside Xbox Game Bar and Steam, and fall back to a configurable combo (for example Select+Start held)
- boot straight into Big Picture when the OS starts (couch PC, handheld)
- switch automatically when a TV or a second screen becomes the main display, and back when it is disconnected
- **Session mode on Linux**: an installable login session (a `.desktop` session file) that runs Patina full screen in gamescope, like SteamOS Game Mode, with **Switch to desktop** in the power menu
- resume into Big Picture after the PC wakes from sleep, when Big Picture was open before sleep

**Feature parity**: everything in desktop mode works with a controller alone: Discover, Library with filters, game pages, Downloads, Requests, Depot, social (feed, chat, invites, profiles), settings. A screen is not done until it works with only a controller.

**Input**:

- D-pad and stick move focus, A select, B back, X and Y context actions, shoulder buttons switch tabs, triggers jump rows. Button glyphs match the connected controller (Xbox, PlayStation, Nintendo).
- On-screen keyboard for search, chat and forms, with stick, D-pad, trackpad and gyro typing, word suggestions, and French accents on long press.
- The quick menu and overlay from section 8.16 open on the Home button during play.

**Look and feel**:

- 10-foot sizes: a separate token set with larger type (body about 24 px at 1080p), larger covers, wider spacing and a thick, high-contrast focus ring, scaled by display size and distance setting.
- Animated backgrounds: a slow pan on the hero art, or the muted trailer after a few seconds of focus. On by default in Big Picture only, off when reduced motion is set, paused after one minute without input.
- Themes per console: on a platform shelf or game page, accent color, menu sounds and background tint follow the platform (from the design tokens, readable in every theme).
- Ambient sound: short menu sounds on move, select and back, and an optional soundtrack of the focused game (section 8.16), each with its own volume and an off switch.
- Haptics: a light rumble on focus and select, adjustable or off.

**Check**: every Big Picture screen is tested at 1280 x 800 (Steam Deck) and 1920 x 1080 on a TV, controller only.

### 8.18 Milestones

1. Launcher shell, local profiles, library folders with the `.patina` layout, Steam import, Library grid, game page, launching installed games, Proton and Wine runner on Linux, tray and auto-scan.
2. Metadata and artwork, manual ROM folders with hash identification, emulator install and launch for Switch and PS2.
3. Discover rows and recommendations with explained match, content filter, profiles with age limits, wishlist, free games tracker, release calendar, stats and completion tracking.
4. Depot: access modes, Depot accounts, import and identification, executable selection, setup manifests and the fallback checklist, client keys, owner dashboard, download to launcher with resume, background download schedule.
5. Requests, notifications, build detection and updates, emulator **Recommended** badge from Depot firmware.
6. GOG, Epic, itch.io, then the other stores. Saves, achievements, LAN downloads.
7. Big Picture mode (section 8.17), Linux session mode, Steam Deck packaging (AppImage).
8. Social core: profiles, friends, presence, privacy controls, activity feed with played-together events, reviews, chat, invites, Discord Rich Presence and login, netplay host and join, notifications center, Depot storage (paths, compression, dedup, quotas), delta updates, self-update channels.
9. Customization (metadata edits, collections, accent and density, themes), community section, screenshots gallery, export.
10. Social extended: groups, events, challenges, leaderboards, Discord bot and slash commands, public profile link, year in review and Depot recap.
11. Overlay, replay buffer and automatic clips, plugin system.
12. Mods: Nexus and mod.io install, mod profiles, emulator mods and cheats, modpacks on the Depot.
13. Mobile companion (remote install), website, distribution (AUR, AppImage, signed Windows installer).
14. Shared emulator data (shader caches, configs, presets), controller remapping and shared layouts, performance reports, badges and XP.
15. Section 8.16: play picker, quick resume, ROM patches, shaders, native ports, streaming, storage helpers, display and power per game, quick menu, fun extras, discovery extras.

Launch options, multiple versions and desktop shortcuts come in milestone 1; controller auto-config and hotkeys in milestone 2; Depot backups and health alerts in milestone 4.

Onboarding grows with the milestones: drive choice and detection in milestone 1, ROM reorganization in milestone 2, taste picking in milestone 3, Depot and Discord linking in milestones 4 and 8. Search starts local in milestone 1 and gains Depot and store results in milestone 4.
