# Patina

Patina is a desktop game launcher that brings every game you own into one library: PC stores (Steam, GOG, Epic and others) and console games played through emulators, old and new. Its discovery feed recommends games from every platform based on what you actually play.

**Patina Depot** is its self-hosted companion: a server in Docker that hosts your game collection and its dependencies (firmware, BIOS, runtimes) for the launchers you link to it. Without a Depot, Patina is a full launcher and discovery app.

Runs on Windows, Linux and the Steam Deck. Licensed under GPL-3.0.

The Windows installer includes usvfs from Mod Organizer 2 (GPL-3.0-or-later), unchanged, to show games their mods. Its source is at https://github.com/ModOrganizer2/usvfs (release v0.5.7.2).

![The Patina launcher](docs/images/launcher.png)

## Status

Early development. All 15 milestones are built, from the library and emulators to the Depot, social features, Big Picture, the in-game overlay, mods, the phone companion, distribution, controller remapping, performance reports and the extras (play picker, ROM patches, native ports, streaming and storage helpers, speedrun timer, game night, price history). Much of it is not yet tested on real hardware.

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

## Run a Depot with Docker

```sh
export PATINA_DEPOT_PUBLIC_URL=https://192.168.1.20:8787   # the address launchers use
export PATINA_DEPOT_GAMES=/srv/games                      # your games, mounted read-only
docker compose up -d                                      # from Docker Hub; add --build to build this checkout
docker compose exec depot patina-depot owner set <name>   # type the owner password
```

Open `https://<address>:8787/admin/` and sign in; the root address shows the project website. The certificate is self-signed: launchers pin it through the link you send them, and your browser asks you to accept it once. Put games in the platform and format folders the launcher uses (`pc/native/<game>`, `ps2/iso/<game>`), or upload them on the admin page's Imports screen, which unpacks zip and 7z archives into the `depot-import` volume. Then add people and send each of them a key link from the admin page.

The container runs as a non-root user with a read-only root file system; the database and certificate live in the `depot-data` volume. Never put secrets in `compose.yaml`: TLS files for public mode come from Docker secrets (`PATINA_DEPOT_TLS_CERT_FILE`, `PATINA_DEPOT_TLS_KEY_FILE`).

## Big Picture, the Linux session and the Steam Deck

Big Picture is Patina full screen for a TV or a handheld, driven by a controller. Open it from the TV button in the top bar, the controller's Home button, or `patina --big-picture`.

- **Linux session**: install gamescope, then Settings > Big Picture > **Install session**. The login screen then offers a Patina session; **Switch to desktop** in its power menu goes back to your desktop.
- **Steam Deck**: download the AppImage in Desktop Mode, make it executable, start it, then Settings > Big Picture > **Add to the app menu**. In Steam choose **Add a non-Steam game**, pick **Patina Big Picture**, and start it from Game Mode.

## Releases

`scripts/release.sh 0.2.0` sets the version in the root `Cargo.toml`, runs every check below, builds the installer for this platform (AppImage on Linux, NSIS setup on Windows) into `release/v0.2.0/` with a `SHA256SUMS` file, then commits and tags `v0.2.0`. It never pushes. `git push origin main v0.2.0` starts the release workflow, which builds Linux and Windows and attaches both installers to a draft GitHub release; publishing the draft is a manual step.

`scripts/release.sh --build-only` checks and builds the current version without committing or tagging.

A tag with a suffix (`v0.3.0-beta.1`) is a beta. Publishing a draft moves the update channels to it: the beta channel gets every release, the stable channel only releases without a suffix. The Depot image goes to `ghcr.io/<owner>/patina-depot`, and to Docker Hub as `<username>/patina-depot` when the repository variable `DOCKERHUB_USERNAME` and the secret `DOCKERHUB_TOKEN` are set, with its version and the `beta` tag, plus `stable` and `latest` for a stable release; set `PATINA_DEPOT_TAG` to the tag you follow (`latest` by default) and run `docker compose pull && docker compose up -d`.

### Windows signing (SignPath Foundation)

Once SignPath Foundation approves the project, add the GitHub.com trusted build system to the SignPath project, paste `packaging/signpath/artifact-configuration.xml` as its artifact configuration, and set the repository variables `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG` and `SIGNPATH_SIGNING_POLICY_SLUG` and the secret `SIGNPATH_API_TOKEN`. The release workflow then has the draft's installer signed, signs it again for the updater and replaces it before you publish. Without them the job is skipped and the installer stays unsigned. The program inside the installer is not signed on its own.

### AUR package

Linux releases also carry a deb, which the AUR package `patina-bin` repackages (`packaging/aur/PKGBUILD.in`, rendered by `scripts/aur-package.sh`). Publishing a stable release renders the package from the release's deb and pushes it to the AUR when the repository secret `AUR_SSH_PRIVATE_KEY` (the SSH key of the AUR account that maintains `patina-bin`) and the variable `AUR_MAINTAINER` are set. Create the `patina-bin` package on the AUR once with that account. A package install never updates itself: pacman does.

### Updater key (once)

Launchers only install updates signed with the project's key. Make it on your own machine, never in the repository:

```sh
pnpm tauri signer generate -w ~/.tauri/patina-updater.key
```

Store the private key file's content as the repository secret `TAURI_SIGNING_PRIVATE_KEY` (and its password as `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`), and the public key it prints as the repository variable `PATINA_UPDATER_PUBKEY`. A build made without them works but cannot update itself. Losing the private key means users must install the next version by hand.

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
