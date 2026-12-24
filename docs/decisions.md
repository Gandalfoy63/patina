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

## 2026-12-21: Depot owner login, client linking and transport

Context: milestone 4 opens the Depot to other people's launchers and adds the admin UI. These choices are the auth model.
Choice:
- **Owner login** (owner's choice): one owner account with a username and an Argon2id password hash. The account is created or reset only from the Depot's command line (`patina-depot owner set`, password read from standard input), never from the web, so a fresh public Depot has no setup page to race for. The admin UI uses a session cookie (`HttpOnly`, `Secure`, `SameSite=Strict`, 12 h idle expiry) whose token is stored hashed, plus a per-session CSRF token sent in a header on every change. Wrong passwords are rate limited per address and lock sign-in for 15 minutes after 10 failures.
- **Linking** (owner's choice): the owner creates a user (username, display name) and one client key per device in the admin UI. The key is shown once, as a `patina://depot/link?...` link that also carries the Depot address and, for a self-signed certificate, its SHA-256 fingerprint. The person pastes or opens the link in the launcher. Nothing reaches the Depot uninvited.
- **Transport**: the Depot always serves HTTPS itself, with the owner's certificate files when given, otherwise a self-signed certificate it generates once. The launcher pins a self-signed certificate by the fingerprint from the link, so there is no trust-on-first-use step. Public mode refuses to start without a real certificate or a trusted reverse proxy that terminates TLS.
- **Access modes** are enforced on every connection by the peer address: LAN accepts private, link-local and loopback addresses and announces itself by mDNS; Tailscale accepts tailnet addresses (100.64.0.0/10, fd7a:115c:a1e0::/48) and loopback; public accepts any address with stricter rate limits.
- **Checksums**: BLAKE3 per file, as the `.patina/game.json` manifest already records.
Why: the owner chose a password and sent keys. A command-line owner reset avoids a web setup race; pinning keeps LAN and tailnet Depots on HTTPS without a certificate authority.

## 2026-12-21: Depot builds and system files

Context: milestone 5 adds build detection, updates and Depot system files (Switch keys and firmware, PlayStation 2 BIOS). Both touch the Depot's storage layout and authorization.
Choice:
- **Builds** (owner's choice): a new build of a hosted game becomes the current one, and the previous build stays downloadable until the owner deletes it in the admin UI. Players can roll back, and delta updates (milestone 8) can be computed from it. Each build is its own folder in the usual layout, `<storage>/<platform>/<format>/<game>/` for the first one and a version folder beside it for later ones, tied together by the game id in `.patina/game.json`.
- **System files** (owner's choice): a person may download a platform's system files when they can see at least one game for that platform; people who see all games get all of them. They live under `<storage>/<platform>/system/<kind>/`, are never listed to anyone else, and the launcher installs them only into the emulator folder that needs them.
Why: rollback and later deltas are worth the disk space, and system files only matter to people who can play the platform, so a separate permission would be one more thing to forget.

## 2026-12-21: Depot requests

Context: milestone 5 lets people linked to a Depot ask its owner for games and system files. Decided without asking, as neither choice is expensive to undo.
Choice:
- **One request per thing**: people asking for the same game (same catalog key, or same title and platform) or the same system file follow one request. The second person sees **Notify me** in place of **Request game**. Followers see how many people follow, never who; the owner sees everyone and their notes.
- **Fulfilling grants access**: when the owner marks a game request ready with the game that answers it, every follower is given that game, so nobody has to change access by hand.
Why: the owner answers each wish once, and a request the owner fulfilled should end with the game in the person's library.

## 2026-12-21: Depot acquisition (Prowlarr, Torznab, qBittorrent)

Context: milestone 5 lets the Depot search for and download an approved game request on its own. The spec named Questarr; the owner chose a Sonarr-style design instead.
Choice (owner's):
- **Search**: Prowlarr's search API when it is configured. Without Prowlarr, any number of Torznab feeds (Jackett or an indexer's own), optionally fetched through FlareSolverr for sites behind a challenge page. Both can be used together.
- **Download**: qBittorrent's WebUI API, with an API key (qBittorrent 5.2 and later) or a username and password. Torrents go in their own category and are tagged with the request, so the Depot finds them again after a restart.
- **Filters**: strict defaults read every release name. Wrong platform, a different game (sequel, subtitle, remaster), update-only and DLC-only packs, trainers, crack-only fixes, soundtracks, video, ROM sets, other operating systems, foreign-only languages, suspicious names and impossible sizes are rejected; the rest are scored (seeders, trusted release groups, included DLC, newest version). When nothing passes, the owner sees every candidate with its reasons and can pick one.
- **Approval**: nothing is searched or downloaded before the owner approves the request. System file requests (keys, firmware, BIOS) are never searched: Patina never fetches those from third parties.
- **Import**: a finished download is hard-linked into the import inbox (copied across disks), so seeding files are never moved or deleted, then imported like an upload. The request is fulfilled when the game is ready.
- **Credentials** come from the environment or Docker secrets (`*_FILE`), never the database, and never reach a client.
Why: Prowlarr and qBittorrent are what *arr users already run; Torznab keeps setups without Prowlarr working.

## 2026-12-21: Save sync

Context: milestone 6 backs up and syncs PC saves (Ludusavi's manifest) to the Depot or a local folder. Decided without asking: the endpoints are additive and the snapshot format is versioned.
Choice:
- **Snapshots, not file sync**: after a session the launcher zips the game's save files under portable paths (`<winAppData>/...`, `<base>/...`) and keeps the 10 newest locally; with a Depot, each snapshot is uploaded too, and the Depot keeps the 20 newest per person and game. Portable paths let a snapshot from Windows restore into a Proton or Wine prefix and back.
- **Newest wins** (spec): before a launch, a Depot snapshot whose saves are newer than the files here is restored automatically; the files it replaces are snapshotted first, so nothing is lost and the game page can restore either.
- **Saves only**: rules tagged only as configuration are left out, as they often hold one computer's display and controls. Registry saves are not handled.
- **Identity**: snapshots are per Depot person, keyed by platform and the title's lowercase words, so a GOG copy and a Steam copy of a game share their saves.
Why: whole-folder snapshots are simple to verify and restore, and keeping the replaced files makes the automatic rule safe.


## 2026-12-21: LAN downloads between launchers

Context: milestone 6 lets a launcher download a Depot game from another launcher on the same network that already has it. Peers serving files to each other is a new auth model and a new Depot API contract.
Choice:
- **Off by default** (owner's choice): a launcher shares nothing until sharing is turned on in its settings.
- **Who may download** (owner's choice: a setting): either only the sharer's own devices (launchers linked to the same Depot person, the default) or anyone the Depot allows to download that game.
- **The Depot is the directory**: a sharing launcher registers its LAN addresses (private ranges only), a port, the fingerprint of a TLS certificate it generates in memory at each start (no key file), its scope and the builds it has installed. A downloading launcher asks the Depot for peers that have the build it wants; the Depot answers only with peers whose scope allows it, each with a ticket bound to that requester, peer and build, valid ten minutes and stored hashed. mDNS is not used, so a machine on the network cannot pose as a peer: the requester pins the fingerprint the Depot gave.
- **Every request is checked**: the sharer accepts a ticket only after the Depot confirms it (cached until it expires), and serves only files listed in that build's manifest. Every file is verified against the Depot's BLAKE3 checksums; a peer that sends a bad file is dropped and the Depot serves the rest. A sharer answers busy while one of its games runs.
Why: games never reach a person the Depot would refuse, and a peer can at worst be slow, never wrong.

## 2026-12-21: Social core, reviews, Discord login and update signing

Context: milestone 8 adds friends, presence, a feed, reviews, chat and invites between people on the same Depot, Discord login, and launcher self-update. These change the Depot API, the auth model and the release keys.
Choice (owner's):
- **Friends by request**: a person sends a friend request and the other accepts; either can remove the friendship. Everyone with access to the same Depot is the **community**. Each privacy section is visible to the community, to friends, or only to me; the default is friends. The Depot applies these rules to every response and every live event.
- **Reviews are thumbs**: recommended or not, with optional text, one per person and game. A game shows the share of positive reviews.
- **Discord login gives a device key**: the launcher opens the Depot's Discord sign-in in the browser. A Discord account linked to a Depot person, or approved by the owner, gets a normal per-device client key back through a `patina://depot/link`. Client keys stay the only way launchers authenticate; the Discord OAuth secret comes from the Depot's config, never the database.
  Built 2026-12-21 with one refinement: the browser link carries a one-time code, not the key. The launcher keeps a random verifier and sends only its SHA-256, so a key never shows in browser history and a code is worthless to anyone else (the PKCE pattern).
- **Update signing**: the owner generates the Tauri updater key pair and keeps the private key as a GitHub Actions secret; it is never in the repository and Claude never creates or reads it. Only the public key is committed.
Why: requests keep friends-only privacy meaningful on a Depot shared with acquaintances; thumbs are quick with a controller; one launcher auth model keeps every Depot check in one place.

## 2026-12-21: Public profile links and the Discord bot

Context: milestone 10 adds a read-only profile page for visitors without a Depot key, and a Discord bot with slash commands. The first is the only Depot route without a client key; the second runs code against the Depot's data for people on Discord.
Choice (owner's):
- **Secret link, off by default**: a person who turns the public page on gets a link with a random 256-bit token; the Depot stores only its SHA-256, the person can regenerate it (the old link stops working) or turn the page off. There is no lookup by name, so profiles cannot be browsed or guessed. The page shows only sections the person set to everyone, never presence, chat or hidden games, is rate-limited per address, sends no cookies and never sets any. It is reachable from outside the home network only in public mode, like every Depot route.
- **The bot runs inside the Depot**: same process and container, started only when the bot token is configured (a Docker secret or the host environment, never the database). It reads the Depot's data directly and goes through the same privacy rules as the API: nothing hidden from the feed reaches Discord. A Discord user can run commands only once their Discord account is linked to a Depot person.
Why: a capability link keeps the page private to the people it is sent to while staying shareable, and one process means one set of privacy rules and one thing to deploy.

## 2026-12-21: The Discord bot's TLS goes through the system OpenSSL

Context: the bot uses serenity 0.12.5 and poise 0.7.1, the current releases. serenity's rustls backend pins rustls 0.22 and rustls-webpki 0.102, which have seven open advisories (RUSTSEC-2026-0049, 0098, 0099, 0104, 0346, 0349, 0382) and no patched 0.22 or 0.102 release, so `cargo deny` refuses them.
Choice: serenity's `native_tls_backend`, which links the system OpenSSL (Debian's `libssl3t64` in the image, `libssl-dev` to build). The rest of the Depot stays on rustls 0.23.
Why: Depot security comes first, and OpenSSL gets Debian's security updates. Revisit when serenity moves to rustls 0.23: then drop OpenSSL from the image.

## 2026-12-21: Overlay, clips and plugins (milestone 11)

Context: milestone 11 adds an in-game overlay, a rolling replay buffer with automatic clips, and WebAssembly plugins. Each choice shapes what runs next to games and what third-party code can do.
Choice (owner's):
- **Overlay, both ways**: a transparent always-on-top Patina window is the default on every platform (on Linux through gamescope where it runs, otherwise notifications only). On Windows a game can also be opted in, per game, to an injected overlay that hooks the game's rendering, for exclusive fullscreen. Injection is never offered for a game Patina detects anti-cheat in (files in its install folder, or Steam's anti-cheat category); those get the window or notifications.
- **Clips through external recorders**: gpu-screen-recorder on Linux (replay mode, `-r` seconds, saved on SIGUSR1, NVENC or VA-API), FFmpeg on Windows (Desktop Duplication through the `ddagrab` filter, NVENC or AMF, a rolling segment buffer cut on save). Patina finds gpu-screen-recorder from the system or Flatpak, and downloads FFmpeg from BtbN's builds after checking the release's `checksums.sha256`. Clips stay on the device; recording is off until the user turns it on.
- **Plugins on Wasmtime with a WIT contract**: plugins are WebAssembly components against a versioned WIT world. They get no file, clock or network access of their own: Patina offers host calls (fetch to the hosts the plugin declared and the user approved), checked on every call.
Why: no injection by default keeps games and accounts safe; proven recorders get hardware encoding right on every GPU; the component model gives a typed, versioned contract that third parties can target from several languages.

## 2026-12-22: Mods (milestone 12)

Context: milestone 12 installs mods from Nexus Mods and mod.io with profiles and modpacks. The owner chose:

- Deployment: a virtual file layer, never files placed in the game folder. Linux and Steam Deck: a kernel overlay mounted in a private user and mount namespace while the game starts (no root, nothing installed); the game's own writes go to a per-profile folder. Windows: Mod Organizer 2's usvfs (GPL-3.0) loaded into the game process, never for games with anti-cheat, which keep mods off. Steam games get the same layer through a launch option that starts the game through Patina.
- Nexus Mods: Patina registers as a Nexus application (the owner applies to Nexus support for an SSO slug, set at build time). Until then, Nexus mods are links only. Personal API keys are not used: Nexus allows them for testing and personal use only. Update: Nexus now issues registered applications an OAuth 2 client id (PKCE, loopback redirect) in place of the older SSO slug; Patina reads it from `PATINA_NEXUS_CLIENT_ID` at build time.
- Modpacks: new Depot routes publish modpacks with their mod list, load order and config files; ratings and comments. Mods are referenced by source (mod.io or Nexus id, file id, version, hash) and each person downloads them from the source with their own account. The Depot never stores mod files.

Consequences: mods apply only when Patina starts the game (directly or through the Steam launch option). The usvfs DLL needs the Windows SDK and is built in CI only. Update: Patina ships usvfs's own release build (v0.5.7.2, its archive pinned by SHA-256 in the release workflow) instead of building it, and loads it at run time.

## 2026-12-22: Mobile companion, signing and website (milestone 13)

Context: milestone 13 adds a phone app that queues installs on a PC, signed Windows installers and a project website.

Decision (owner's choices):

- Phone to PC: through the Depot only. The phone links to the Depot with its own client key, like a launcher. Launchers report themselves and their library drives; the phone asks the Depot to install a Depot game on one of the person's own PCs and drive, the Depot passes it to that launcher over the live events socket (and the launcher also checks on its own), and the launcher reports progress back. A person's devices see only that person's PCs and installs. Without a Depot, a phone cannot pair for now: no launcher runs a network-facing server.
- Signing: SignPath Foundation's free signing for open-source projects. The owner applies; once approved, the release workflow submits the Windows installer to SignPath and attaches the signed copy. Until then installers stay unsigned and the workflow skips the step.

Consequences: remote installs need a linked Depot. The signing step needs the repository variables and secret SignPath gives on approval.

Implementation notes (decided without asking, nothing expensive to undo): the phone keeps its key in the Android Keystore (`keyring-core` and `android-native-keyring-store`, since `keyring` 4 does not cover Android), trusts the pinned fingerprint or else public web roots, and polls the installs list while an install is active instead of holding a live socket. The admin page draws each new key's link as a QR code (`uqr`), on the page only.

## 2026-12-22: Controllers, shared uploads and outside services (milestones 14 and 15)

Context: asked ahead of time, so the run continues without stopping.

Decision (owner's choices):

- Controller remapping: Linux and Steam Deck use `uinput`. On Windows each person chooses in settings between no driver (per-game layouts written into each emulator's input config, plus hotkey combos; the default) and installing ViGEmBus (the last signed release, retired upstream, needs admin) for full virtual-controller remapping.
- Shared binary uploads: the Depot accepts shader caches and shared save states from people, with no fixed per-file size limit. They are untrusted data: BLAKE3-checked, never run, offered only when the emulator version (and the GPU family where the cache type depends on it) match. An upload is still refused when it would go past the uploader's quota or leave the Depot's disk nearly full (Depot security is unchanged). Configs, controller layouts and performance reports are small JSON.
- IsThereAnyDeal: one API key in the Depot's config (a Docker secret); the Depot fetches price history and serves it to its launchers. Never sent to clients.
- ScreenScraper: the developer id and one ScreenScraper account are in the Depot's config; the Depot fetches 3D box art, scans and manuals and serves them to its launchers. Until they are set, those are off.
- Wake-on-LAN: the Depot sends the wake packet, opt-in in its config, which then needs host networking. Launchers report their network card's address; only a person's own devices wake their own PCs.
- Speedrun auto-splitting: livesplit-core's WebAssembly auto-splitting runtime, sandboxed (no file or network access), running only auto-splitters the person picks.

Consequences: the Depot gains config variables for IsThereAnyDeal, ScreenScraper and Wake-on-LAN, each optional and listed in `.env.example`.

Update, 2026-12-22 (auto-splitting, open for the owner): livesplit-core's auto-splitting runtime (checked at commit 77f3a1d, `crates/livesplit-auto-splitting/src/runtime/api/wasi/mod.rs`) gives every auto-splitter WASI read access to the whole filesystem: `/` mounted read-only at `/mnt` on Linux, every drive on Windows. That breaks "no file access", and the crate has no switch for it. Auto-splitters also read the memory of any process they attach to by name, which is how they work and cannot be sandboxed away. So Patina ships the timer and LiveSplit splits through livesplit-core (pinned git commit, `auto-splitting` feature off) and no auto-splitting. Choices for the owner: accept read-only file access for picked auto-splitters, wait for an upstream option, or run them under Patina's own wasmtime host with no WASI (a reimplementation of the auto-splitter API).

Update, 2026-12-22 (auto-splitting, owner's answer): Patina runs auto-splitters in its own host. `crates/autosplit` is a fork of `livesplit-auto-splitting` at that commit (MIT OR Apache-2.0, kept), with the same auto-splitter API so LiveSplit auto-splitters run unchanged. The fork gives WASI no folder, environment variable or network, caps memory at 256 MiB, and asks the launcher about every process an auto-splitter tries to see. The launcher allows the running game's process tree, processes inside the folder it watches, and process names the person approved for that game; any other name is listed for approval and looks missing to the auto-splitter until then. An update stuck for 5 seconds stops it until the game starts again. Reading a game's memory is what auto-splitters do, so an approved process stays readable.

Update, 2026-12-22 (IsThereAnyDeal): built from ITAD's OpenAPI file (github.com/IsThereAnyDeal/API, `dist/openapi.yaml`) and its terms (credit IsThereAnyDeal, do not change its data). That file says new app registrations are paused for now, so an owner without a key already cannot turn price history on until ITAD reopens them.

## 2026-12-22: Docker Hub

Choice (owner's): the Depot image is published on Docker Hub as well as GHCR. The project website is separate and private: neither its code nor its image is published.

## 2026-12-22: One repository per part

Choice (owner's): `patina` is the home, and the launcher, the companion and the Depot each get a repository. Shared code stays in the home and reaches the parts as the git submodule `shared/`.
Why a submodule: one pinned revision covers the Rust crates, the UI kit and the docs, builds need no registry, and the Docker build context holds everything.
Consequences: a change to shared code takes two commits (home, then the part's new revision). Parts are versioned and released on their own. The Depot API contract lives in `crates/core` and `docs/provider-api.md` here, so parts on different revisions must stay compatible.

## 2026-12-22: Service keys on the Depot, accounts on the launcher

Context: every person had to create their own IGDB, SteamGridDB, Steam, RetroAchievements and mod.io keys.

Decision (owner's choice): the Depot's owner sets these keys once in the Depot config, and linked launchers look everything up through the Depot. A launcher's own key is used for a service the Depot has no key for, or when the Depot fails. What a lookup finds is saved on the launcher, as before.

- The Depot runs a closed list of typed lookups (`patina_core::sources`), not a proxy for addresses a client picks. Both sides build the same request from it.
- Keys stay in the config or a Docker secret, like every other third-party credential: not in the database, the admin UI or any answer. (Changed the same day: see "Depot settings in the admin page".)
- Steam: sign-in is Steam's OpenID page in the browser, answered on a loopback address with a random path, then confirmed with Steam. It gives Patina the account's id and nothing else.
- RetroAchievements has no sign-in for third-party apps, so a person gives a username, checked against the service. Anyone can type any username: the progress shown is public anyway.

Consequences: people with a client key can look up public Steam and RetroAchievements accounts with the owner's keys, and the owner's own private Steam game details by their id. Lookups are limited per key.

## 2026-12-22: Depot settings in the admin page

Context: every Depot setting was an environment variable. A person setting up a Depot at home had to edit a file on the server and restart a container for each key.

Decision (owner's choice): every setting is edited in the admin page, with a test per service, diagnostics and help to set up. The environment keeps working.

- **Precedence**: a value saved in the page wins, the environment is the fallback, and clearing a saved value goes back to it. Both go through the same validation. The listening address, data folder, admin page folder, TLS files and settings key file stay in the environment: the container decides them, or they must be known before the database opens.
- **Secrets at rest**: AES-256-GCM-SIV through `aws-lc-rs`, which rustls already brings in. A random nonce per value, the setting's name as associated data, and a 32 byte key in `<data>/settings.key` (mode 0600, never overwritten) or in a file named by `PATINA_DEPOT_SETTINGS_KEY_FILE`. GCM-SIV because a repeated nonce would not reveal anything but equal values.
- **Write only**: the API says whether a secret is set and where it comes from, never its value. Torznab addresses count as secrets, since they carry keys.
- **The key is not in backups**: a backup alone does not give the owner's keys away. After a restore on another machine the secrets are typed again; everything else is back, and the Depot starts.
- **Restart in the same process**, so it works without Docker. A wrong setting must not lock the owner out: a start falls back to the last settings that worked, an access mode or proxy change is undone when the owner does not come back within 10 minutes, and `patina-depot settings reset` works from the command line. Public mode without a certificate now serves the local network and says so, where it refused to start before.
- **Owner creation stays on the command line**: creating it in the browser would give a new Depot to whoever opens it first.

What the encryption protects against: a copied or leaked database or backup, and a disk that holds only backups. What it does not: someone who can read the whole data folder has the key next to the database, and someone who controls the running Depot can use the secrets. For more separation, keep the key in a Docker secret. An owner's stolen session can replace or test secrets, not read them. Nor can it send a saved one elsewhere by changing the address of Prowlarr, qBittorrent or FlareSolverr: a secret goes only to the scheme, host and port it was saved for, until it is typed again, and a redirect to another server is not followed. An address that comes from the environment is trusted, since whoever sets it can read the secrets anyway.

## 2026-12-22: Patina replaces its own AppImage and can go back

Context: the updater plugin moves the running AppImage away before it writes the new one, deletes the old one at once and restarts through the old environment. A power cut in between, or a version that does not start on a PC, left no launcher at all. Updating to 0.1.4 on NVIDIA with Hyprland most likely did the second.

Decision:

- The plugin still finds, downloads and verifies packages. On Linux Patina does the swap: write beside the AppImage in `.patina-update/`, flush, check the file's structure, run it with `--self-check`, keep the old file under a second name, note the update in `<data>/update/state.json`, then one rename. The AppImage's path names a complete file at every moment, and never changes: autostart, the menu, shortcuts and the login session hold it.
- A new version is on trial until its window has worked for ten seconds. The old process replaces itself with a supervisor, run from the old version's still mounted files, which starts the new one and swaps back if it fails. A counter in the state file covers what the supervisor cannot see, such as a power cut: the third start without a working window goes back.
- A version that failed is remembered and only offered again when asked for in Settings.
- Migrations only add, and an unknown later migration is no reason to refuse a database. A copy made just before the swap is put back only when the old version cannot open the database, since that loses what was written since.
- Files kept for an update are removed after the second good start. One that cannot be removed is tried again later and never blocks Patina.
- A repair installs the version that runs and nothing newer: with its file gone there is nothing to go back to, so a newer version waits for a normal update.
- On Windows the installer replaces files in place. Patina keeps the installer of each version it installs through an update and runs the one before after three failed starts, at most twice: after that Patina starts as it is and says so.

Consequences: `--self-check` must stay in every future version, since each installed version relies on the next one having it. A supervisor process and the old version's mount stay until the first run after an update ends. Each release must stay available with its `latest.json`, since a repair reads it. The first update made by 0.1.5 or older still uses the old way and cannot be undone automatically; the library copy made before the first migration is what lets 0.1.5 open it again by hand (README). On Windows the first update has no kept installer, and an installer stopped halfway can leave files that cannot repair themselves: that needs a helper outside the install folder, left for later.

## 2026-12-23: Big Picture has a cursor that breathes

Context: the design rules allow no decorative motion. The owner asked for a Big Picture cursor with an idle animation, like the Nintendo 3DS HOME menu.

Decision: in Big Picture only, the focus ring is one cursor that glides between targets, bumps at an edge and swells slowly at rest. It uses the focus colour token, stands still under reduced motion and stops after a minute without input.

Consequences: this is the one accepted idle motion besides the hero art. It moves only transform and opacity on layers made in advance.

## 2026-12-23: Released, Tools and finished downloads folders

Context: imported games went to a Docker volume nobody could see from the network. The owner wants them on the NAS, in `Games/Released`, tools in `Games/Tools`, and finished torrents brought in without work.

Decision:

- Three optional folders beside the import folder. `<released>/<platform>/<format>/<title>/` keeps the layout of every storage path, so the scan, manifests and launchers do not change. Without the setting, games stay in `library/` of the import folder.
- A finished download is moved, not copied: its torrent leaves qBittorrent first and stops seeding (owner's choice). Between two disks the Depot copies, then deletes the original once the copy is in place.
- A game goes in by itself only when one known game has exactly that name and the platform is plain from its files. Everything else waits for the owner. An item that is mostly video is never listed or touched.
- Names are looked up on Steam's store without a key, then on IGDB and SteamGridDB with the owner's keys. Pictures come only from those services' image hosts, are checked by their first bytes, and are kept in the data folder.
- RAR is read by `rars` (pure Rust, Apache-2.0) with the same limits as the other formats.

Consequences: the Depot can write to and delete from the finished downloads folder, so it is off until the owner names one.

## 2026-12-23: No groups, a feed of arrivals, usernames for RetroAchievements

Context: the owner finds groups useless and wants a one-way feed of games added to the Depot, a Steam-like friends list and profile pictures.

Decision: groups, their chat, events, leaderboards and challenges are removed from the API and the launcher. Their tables stay, so no message is lost and an older Depot can open the database. Challenges the owner sets for everyone stay. The launcher shows only `new_game` entries of the feed; posts, comments and reviews keep their endpoints. Profile pictures are kept in the database, small, so backups hold them. RetroAchievements needs only a username: emulators submit unlocks with the person's own account, and the Depot reads public data with the owner's key.

## 2026-12-24: Import disks are automatic

Context: the owner has hundreds of games on shares, mixed with console backups, saves and films, and wants them brought into the library, sorted and described, without approving a plan.

Decision:

- The shares are mounted once as one tree, and folders of it are chosen in the page. Browsing shows folder names only.
- A new disk is looked through at once, and games known for certain are moved while the scan goes on. Everything else waits for an answer and holds nothing up.
- Because nobody checks first, certain means a title id, a DAT checksum, or one exact match by name and platform. Console data is never brought in, whatever the owner answers.
- What moves: Switch, PlayStation 3, Wii U, Xbox 360 and PC games, ROMs with all their tracks and discs, and the updates and DLC of a game that is in the library. When: as soon as the file is read, once nothing in it changed for 10 minutes, during the first scan already; then every 6 hours for what was added.
- What never moves: console backups, memory card folders, keys, saves, emuMMC, films, unfinished files. What waits: lone installers, game folders that hold saves, links, films, personal documents or photos or another game, PC folders where only the name speaks for the game, two different copies of one game, and every name that is not exactly one game.
- A game goes to `<released>/<platform>/<format>/<title>/`. Switch updates and DLC lie beside the base package in that same folder, under their own names (`switch/nsp/Celeste/Celeste [<id ending in 000>][v0].nsp`, `Celeste [<id ending in 800>][v65536].nsp`), because their title ids already say what each one is. Wii U updates and DLC are folders, so they go in `Update <version>` and `DLC <title id>` inside the game's folder. PlayStation 3 packages and `.rap` licences lie beside the game.
- Every move is written down before it begins, checked before an original is deleted, and can be undone. Undone once, a game does not come back by itself.
- An archive is unpacked and stays on the disk. A disk the Depot cannot write to is copied from.
- A game whose library folder is mounted at another path keeps its id, settings and installs: the scan knows it by its place in the library and its files.
- PlayStation 3 games as folders are a format of their own (`folder`), started from `EBOOT.BIN`.
- Imported games in a released folder the owner replaces stay: saving adds the old folder to the storage folders.

Consequences: the Depot can write to and delete from the folders added as disks. Without IGDB keys, console games that carry no id of their own all wait for an answer.

## 2026-12-24: Switch releases come from titledb

The Depot says when a newer Switch update or DLC exists by comparing title ids and versions in file names with [titledb](https://github.com/blawar/titledb) (MIT). It fetches the whole list, about 140 MB, at most daily and only when an ETag changed, and only while it holds Switch games, so nobody learns which games those are. The compact result is in `title_list`. Other consoles and PC games have no dependable list, and the page says so rather than guess.
