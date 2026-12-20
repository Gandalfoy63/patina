# Decisions

One entry per decision that is expensive to undo. Newest last.

## 2026-12-20: Launcher UI is Tauri 2 with React and TypeScript

Context: the launcher needs a polished UI on Windows, Linux and the Steam Deck, plus a Big Picture mode and a mobile companion.
Choice: Tauri 2, React, TypeScript and Tailwind, with a shared component library in `packages/ui`.
Why: Rust backend in the same workspace as the Depot, small binaries, web tooling for a rich UI, and Tauri 2 mobile for the companion app.

## 2026-12-20: Clean dark Steam-like visual style

Context: the UI must read as a real product, not a template.
Choice: dark theme first, cool neutrals, one verdigris accent, no glassmorphism, tokens in `packages/ui/src/tokens.css`.
Why: launchers are used in the evening, cover art reads better on dark, and one accent keeps the primary action obvious.

## 2026-12-20: Depot database is SQLite

Context: the Depot runs at home for one owner and a few people.
Choice: SQLite through `sqlx` with compile-checked queries, migrations in `migrations/`.
Why: one file, nothing to operate, easy to back up; the load is far below what SQLite handles.

## 2026-12-20: Depot access modes and authentication

Context: the Depot may run on a LAN, a tailnet, or the public internet.
Choice: three modes chosen in the Depot settings (LAN only with mDNS, Tailscale, public behind HTTPS). Public refuses to start without TLS and adds stricter limits. Clients use per-device UUIDv4 bearer keys, stored hashed, revocable. The admin UI has its own login.
Why: the security rules hold in every mode, so moving between modes never weakens auth.

## 2026-12-20: Depot API contract shape

Context: launchers and the Depot ship separately and must agree on the wire format.
Choice: REST JSON under `/api/v1` plus one WebSocket per launcher, types defined once in `crates/core`, every error as `ApiErrorBody { code, message }`.
Why: one source of truth for both sides; stable error codes let the launcher react without parsing text.

## 2026-12-20: Install layout with a `.patina` folder per game

Context: libraries move between drives and get restored from backups.
Choice: `<library>/<platform>/<format>/<game>/` with a `.patina` folder holding metadata, launch manifest and art. Store-managed games keep their `.patina` data in the launcher data folder.
Why: a moved or restored library works without downloading anything again; the Depot uses the same layout.

## 2026-12-20: Stores, emulators, recommendations, extras

Choice: every store in section 8.4, Steam first. Several emulators per platform, the user picks, with a **Recommended** badge on the one whose firmware the linked Depot has. Recommendations are computed locally; pooled play data only for users who opt in. All extra features of section 8.8 are in scope.
Why: decided in the 2026-12-20 interview.

## 2026-12-20: Distribution

Choice: AppImage for Linux and the Steam Deck with Tauri's self-updater, an AUR package `patina-bin`, a Windows NSIS installer, the Depot as a Docker image on GHCR. No Flatpak.
Why: AppImage works with Tauri's updater; the owner runs Arch.

## 2026-12-20: Licence and generated TypeScript types

Choice: GPL-3.0-only, enforced on dependencies by `cargo-deny`. TypeScript types are generated from `crates/core` with `ts-rs` rather than `specta`.
Why: GPL-3.0 as the project requires. `ts-rs` is stable (12.x), while `specta` 2 is still a release candidate.

## 2026-12-20: Launcher database is SQLite

Context: the launcher keeps the library, sources, launch options, play sessions and settings for several local profiles.
Choice: one SQLite file through `sqlx`, the same stack as the Depot, with migrations in `crates/launcher/migrations/`.
Why: one embedded file with no service to run, transactional imports, and one query toolchain for both programs.

## 2026-12-20: The launcher takes the look of Steam

Context: the owner asked for the look and feel of Steam, its search, and an ambient background. This replaces the verdigris style above.
Choice: navy surfaces, a sky-blue accent, green Play buttons, Steam-style search with capsule art, Steam's library layout with a game list, a game page action bar, and a blurred backdrop of the current game's art. Store and platform logos come from Simple Icons (CC0, drawn in the text colour); Nintendo, Xbox and Amazon have no icon there and get a generic one. Steam's own logo, name and artwork are never used as Patina's.
Why: owner's choice. The tokens keep it to one file, so the palette can change again without touching components.

## 2026-12-20: Emulators and system files

Choice: Switch through Eden (default) or Ryubing, PS2 through PCSX2, each downloaded from its official release API into a folder Patina owns, with data kept apart from any copy the user installed. Citron is listed but cannot be installed, because its official downloads were taken down. Keys, firmware and BIOS are only ever imported from a file the user picks, or later from their Depot; Patina never fetches them from anywhere else.
Why: the on-disk layout under `emulators/` is expensive to change once people have saves there, and the system file rule is a legal line.

## 2026-12-20: API keys live in the system keyring

Choice: SteamGridDB and IGDB keys are stored with the `keyring` crate in the OS keyring, not in SQLite. When no keyring is available, keys cannot be saved and the features that need them stay off.
Why: the database is copied in backups and bug reports; a keyring is the platform's place for secrets.
