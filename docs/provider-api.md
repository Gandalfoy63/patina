# Patina Depot API

The contract between the launcher, the admin UI and Patina Depot. Every type here is defined once in `crates/core` (`patina_core::api` and `patina_core::manifest`). Change this file in the same commit as any API change.

## Conventions

- **Base path**: `/api/v1`.
- **Transport**: HTTPS only. The Depot serves TLS itself, with the owner's certificate or a self-signed one it generates once (`<data>/tls`). A launcher pins a self-signed certificate by the SHA-256 fingerprint from its link. Behind a trusted reverse proxy (the `trusted_proxy` setting or `PATINA_DEPOT_TRUSTED_PROXY`) the Depot serves plain HTTP to that proxy alone and reads the client address from the last `X-Forwarded-For` entry.
- **Access modes**: every request is checked against the client address first. `lan` accepts private, link-local and loopback addresses; `tailscale` accepts 100.64.0.0/10, fd7a:115c:a1e0::/48 and loopback; `public` accepts any address but needs a real certificate or proxy. Others get `403 forbidden`.
- **Launcher authentication**: `Authorization: Bearer <client key>`. A client key is a canonical, hyphenated UUIDv4 created by the owner, per person and device. The Depot stores only its SHA-256 hash. Keys can be revoked, and a disabled user's keys stop working.
- **Admin authentication**: the `patina_admin` session cookie (`HttpOnly`, `Secure`, `SameSite=Strict`), set by signing in. Sessions end after 12 hours unused, on sign-out, or when the owner password is reset. Every request other than `GET`, `HEAD` and `OPTIONS` sends the session's CSRF token in `X-CSRF-Token`.
- **Authorization**: a key sees only games that are `ready`, present, fully hashed, and allowed for its user (all games, or a chosen list). Anything else is `404 not_found`, exactly like a game that does not exist.
- **Rate limits**: wrong owner passwords lock sign-in for an address for 15 minutes after 10 failures. Unknown client keys lock an address after 10 failures in 15 minutes for 15 minutes on a public Depot, and after 30 failures for 1 minute otherwise. File requests are limited per key to 30000 a minute (6000 before 0.1.9); a launcher waits for `Retry-After` and goes on.
- **Format**: JSON bodies up to 64 KiB, `snake_case` field names. Times are Unix seconds.
- **Live events**: one WebSocket per launcher for presence, chat, invites, request status, download progress and notifications. Not implemented yet.

## Errors

Every error response has a non-2xx status and this body (`ApiErrorBody`):

```json
{
  "code": "not_found",
  "message": "This does not exist, or your key may not see it. Check the launcher and Depot versions match."
}
```

| Code | Status | Meaning |
| --- | --- | --- |
| `not_found` | 404 | No such endpoint or object, or the key may not see it |
| `unauthorized` | 401 | No key or session, or one that is unknown, revoked or expired; wrong owner password |
| `forbidden` | 403 | Missing or wrong CSRF token, or an address outside the access mode |
| `invalid_input` | 422 | A body or parameter is not valid; the message says which |
| `conflict` | 409 | Clashes with existing data, such as a taken username |
| `rate_limited` | 429 | Too many attempts; wait for `Retry-After` seconds |
| `quota_reached` | 403 | The key used its download allowance; new file requests wait until older downloads leave the window |
| `sharing_allowance_reached` | 403 | The person used the space the owner allows for shared emulator data (`PATINA_DEPOT_SHARED_UPLOAD_GB`) |
| `storage_full` | 507 | The Depot's data disk is almost full; uploads wait until the owner frees space |
| `internal` | 500 | The Depot failed. Details are in the Depot log only |

The launcher branches on `code`, never on `message`. A message is written for a person and never holds a file path, SQL or a stack trace. A body over 64 KiB gets a plain `413`.

## Linking a launcher

The owner creates a user, then a key for each of their devices. The key is shown once, as a link:

```text
patina://depot/link?url=https%3A%2F%2Fdepot.example%3A8787&key=<uuid>&fingerprint=<sha256 hex>
```

`fingerprint` is present only for a self-signed certificate. The launcher stores the key in the OS keyring, pins the fingerprint, then calls `GET /me`.

### Signing in with Discord

When the owner sets `PATINA_DEPOT_DISCORD_CLIENT_ID`, `PATINA_DEPOT_DISCORD_CLIENT_SECRET` and `PATINA_DEPOT_PUBLIC_URL`, a launcher can get its key by signing in with Discord. These endpoints take no key; each address may start 20 sign-ins or fail 20 trades in 15 minutes. Types are in `crates/core/src/discord.rs`. Verifiers, challenges, states and codes are 64 lowercase hex digits; the Depot stores states and codes as SHA-256 only.

| Endpoint | Body | Response |
| --- | --- | --- |
| `GET /auth/discord` | | `DiscordLoginInfo` (`is_available`) |
| `GET /auth/discord/start?challenge=&label=` | | `303` to Discord. `challenge` is the SHA-256 of a verifier the launcher keeps; `label` names the new key. `404` when Discord is not set up |
| `GET /auth/discord/callback?state=&code=` | | Discord sends the browser here; `303` to `patina://depot/login?url=<depot>&status=<DiscordLoginStatus>`, with `&code=` when `signed_in`. A sign-in lasts 10 minutes and works once. An account no person has goes to the owner (`pending`); a disabled person gets `refused` |
| `POST /auth/discord/exchange` | `DiscordExchange` (`code`, `verifier`) | `201 DiscordKey`: a new client key, shown once. One try per code, within 5 minutes; `401` for a wrong verifier, an old or used code, or a disabled person |

The launcher ignores a login link it did not start, and only the launcher that holds the verifier can use the code.

## Launcher endpoints (client key)

| Method and path | Body | Response |
| --- | --- | --- |
| `GET /me` | | `MeResponse`: username, display name, Depot name and version, and `quota` (`QuotaUsage`) when the owner set a download allowance on this key |
| `GET /games` | | `DepotGame[]` the key may see, by title: one entry per game, describing its newest build (`build_id`, `version`, size) |
| `GET /games/pending` | | `PendingGame[]`: ready games the key may have whose files are still being checked, so `/games` does not list them yet: `id`, `title`, `platform`, `size_bytes` and `checked_bytes`. A game with another build that is ready is not in it. Depots before 0.1.7 answer `404` |
| `GET /games/{id}?build=<build id>` | | `DepotGameDetail`: the build (the newest unless `build` names another), its files with size and BLAKE3, launch manifest, setup manifest, and every build the key may download (`DepotBuild[]`, newest first) |
| `GET /games/{id}/file?path=<relative path>&build=<build id>` | | The file of that build, the newest when `build` is absent. Supports `Range` (206) for resume. `X-Patina-BLAKE3` holds the whole file's checksum, which the launcher verifies. Launchers always send `build`, so a new build arriving during a download never mixes files. `403 quota_reached` once the key's allowance is used up; a file that started is served whole |
| `GET /games/{id}/chunks?path=<relative path>&build=<build id>` | | `FileChunks`: the file's BLAKE3 and its content-defined chunks in order (`length`, `blake3`), for files of 8 MiB or more. FastCDC with 256 KiB minimum, 1 MiB average and 4 MiB maximum chunks (`crates/core/src/chunks.rs`). `404` for a smaller file or one not chunked yet: download it whole. A launcher updating a build fetches the chunks it lacks with `Range: bytes=<start>-<end>` on the file endpoint |
| `GET /games/{id}/soundtrack?build=<build id>` | | `DepotSoundtrack`: `build_id` and the audio files (mp3, flac, ogg, opus, m4a, wav) of the build's first soundtrack folder (a folder named `soundtrack`, `ost`, `original soundtrack`, `music`, or ending in ` soundtrack` or ` ost`), sorted by path, at most 500, each a `DepotTrack` with `path`, `title` (the file name without its track number) and `size_bytes`. Empty when there is none. Same visibility as the game; tracks stream with `/games/{id}/file` and `Range` |
| `GET /games/{id}/art/{kind}` | | The picture found for the game: `cover`, `hero` or `logo`. `404` without one, or for a game the key cannot see |
| `GET /games/{id}/metadata` | | `DepotGameMetadata`: `details` (`GameDetails`, every part optional) and `art`, which pictures `/games/{id}/art/{kind}` has. The owner's own values come over the found ones. Empty parts for a game not described yet; `404` for a game the key cannot see. See [Metadata](#metadata) |
| `POST /games/{id}/setup-reports` | `SetupReportRequest` | `201`. The steps a player completed from the fallback checklist, for the owner. At most 20 open reports per user |
| `GET /tools` | | `DepotTool[]`: the owner's tools that are ready to download |
| `GET /tools/{id}` | | `DepotToolDetail`: the tool and its files with size and BLAKE3 |
| `GET /tools/{id}/file?path=<relative path>` | | The file, as for a game file: `Range`, `X-Patina-BLAKE3`, same rate limit |
| `GET /system-files` | | `DepotSystemFile[]`: system files (`switch_keys`, `switch_firmware`, `ps2_bios`) the key may download, one per kind |
| `GET /system-files/{id}` | | `DepotSystemFileDetail`: the entry and its files with size and BLAKE3 |
| `GET /system-files/{id}/file?path=<relative path>` | | The file, as for a game file: `Range` and `X-Patina-BLAKE3` |

System files follow game access: a key sees them when its user can see every game, or was given a ready game of the same platform. Entries with a missing folder or a file still being hashed are hidden.

Only paths recorded by a scan are served, and only when they still resolve to a regular file inside the game folder. Links are never listed or served.

## Live events

`GET /events` with the client key upgrades to a WebSocket. The Depot sends `LiveEvent` messages as JSON text, tagged by `type`, and a ping every 30 seconds; a launcher that hears nothing for 90 seconds reconnects. Launchers send nothing but pongs and closes (4 KiB at most). A key holds at most 4 connections and the Depot 512; beyond that the upgrade is refused with `429`. The key is checked again at each ping, so a revoked key or a disabled person is disconnected within 30 seconds.

| `type` | Fields | Sent to |
| --- | --- | --- |
| `request_changed` | `request_id`, `title`, `status` | The request's followers, when the owner approves, declines or fulfils it |
| `library_changed` | | Everyone, when hashing finishes new files, a build is deleted, a game is edited, access changes or a request is fulfilled. The launcher syncs `GET /games` |
| `alert` | `kind` (`AlertKind`) | People the owner set `receives_alerts` for, when a health alert opens. Never the path or name it concerns |
| `social_changed` | | Everyone, when presence, a profile or privacy changes; the two people, when a friendship or request changes. The launcher refetches `GET /social/people` |
| `friend_request_received` | `user_id` | The person asked, when someone sends them a friend request |
| `feed_changed` | | Everyone, when an entry, reaction, comment or review is added or removed. The launcher refetches the feed and reviews |
| `chat_changed` | `user_id`, `is_new_message` | Both people of a conversation, when a message is sent, read or deleted, or one blocks the other. `user_id` is the other person; `is_new_message` is true for the recipient of a new message |
| `invite_received` | `invite_id` | The person invited, when a friend invites them to a game. The launcher reads it through `GET /social/invites` |
| `save_states_changed` | `is_new` | The recipient when a friend sends a save state (`is_new`), and the other person when one is removed. Launchers refetch `GET /save-states` |
| `remote_installs_changed` | | The person, when one of their remote installs is asked for, moves on or is cancelled. Launchers fetch `GET /remote-installs/queue`; phones refetch `GET /remote-installs` |

A connection that falls behind gets `library_changed` in place of what it missed. Events say nothing a person could not already see through the REST endpoints.

## Saves

Each person's launchers keep save snapshots on the Depot, so saves follow them between computers. A key sees only its own person's snapshots, for any game, hosted or not. A snapshot is a zip made by `patina-saves`: every save file under its portable path (`<winAppData>/Game/save.dat`) and a `patina-save.json` index. The Depot checks the size, the SHA-256 and the index, and never extracts it.

| Endpoint | Body | Response |
| --- | --- | --- |
| `GET /saves?game_key=` | | `SaveSnapshot[]`, newest save first. `game_key` is the game across stores and computers: the platform folder, a colon, then the title's lowercase words (`pc:hollow knight`) |
| `POST /saves?game_key=&saved_at=&device_name=&playtime_minutes=&file_count=` | the archive, with `x-patina-sha256` | `201` and the `SaveSnapshot`; `200` with the stored one when the same archive was already sent. `422` for a wrong checksum, an archive that is not a snapshot, invalid details, or more than 1 GB. The 20 newest snapshots per person and game are kept |
| `GET /saves/{id}/file` | | The archive, with `x-patina-sha256`. `404` for another person's snapshot |

Uploads and downloads share the download rate limit. Archives live in `<data>/saves/<user id>/`, removed with the person.

## LAN downloads

A launcher can download a build from another launcher on the same network that has it installed. The Depot is the directory and vouches for every downloader (see `docs/decisions.md`). All four endpoints take a client key.

| Endpoint | Body | Response |
| --- | --- | --- |
| `PUT /lan/peer` | `LanRegistration`: `addresses` (1 to 8 private IPv4, unique local or link-local IPv6 addresses), `port` (1024 or more), `fingerprint` (SHA-256 of the sharer's certificate, 64 lowercase hex), `scope` (`own_devices` or `depot_people`), `build_ids` (at most 5000) | `204`. Builds this key's person may not download are dropped. Sent again every minute while sharing; a peer silent for three minutes is left out |
| `DELETE /lan/peer` | | `204`. Stops sharing and ends its tickets |
| `GET /lan/peers?build_id=` | | `LanPeer[]` (at most 4): addresses, port, fingerprint, and a `ticket` for that peer valid ten minutes (`expires_at`). Only peers whose scope allows this person, never this key. `404` when this person may not download the build |
| `POST /lan/tickets/check` | `{ "ticket" }` | `LanTicketGrant`: `build_id`, `expires_at`. `404` unless the ticket was made for this key as the peer, has not expired, and its downloader may still download the build |

The downloader connects to `https://<address>:<port>/lan/v1/builds/<build id>/file?path=<path>` with `Authorization: Bearer <ticket>`, pins the fingerprint, and checks each file against the build's BLAKE3 checksums from `GET /games/{id}`. `GET /lan/peers` and `POST /lan/tickets/check` share the download rate limit. Tickets are stored as SHA-256 hashes.

## Social

People on the same Depot form its **community**; friends are made by request (`docs/decisions.md`, social core). Each person sets who sees each section of their profile: `community`, `friends` (the default) or `me`. The Depot builds every answer for its viewer, so what a section hides never leaves the Depot. Types are in `crates/core/src/social.rs`. Disabled people are left out everywhere.

| Endpoint | Body | Response |
| --- | --- | --- |
| `GET /social/me` | | `MyProfile`: own profile, privacy settings and hidden game keys |
| `PUT /social/me` | `ProfileUpdate` (`status_message` up to 120 characters on one line, `bio` up to 1000) | `204` |
| `PUT /social/privacy` | `PrivacySettings` (`profile`, `stats`, `activity`, `played_together`, `is_invisible`) | `204` |
| `PUT /social/hidden-games` | `HiddenGameUpdate` (`game_key`, `is_hidden`), at most 2000 hidden | `204` |
| `PUT /social/presence` | `PresenceReport` (`state`: `online`, `away` or `playing`; `game` only when playing) | `204` |
| `GET /social/people` | | `People`: `friends` (in game first), `incoming` and `outgoing` requests, `community` |
| `GET /social/people/{user_id}` | | `PersonProfile`, `404` for an unknown or disabled person. `stats` and `progression` follow the `stats` section |
| `PUT /social/me/avatar` | The picture: JPEG, PNG or WebP, up to 256 KB | `204`. `422` for another type, `413` when larger |
| `DELETE /social/me/avatar` | | `204` |
| `GET /social/people/{user_id}/avatar` | | The picture, for those who may see the profile section; else `404`. `Person.avatar_changed_at` changes with it |
| `PUT /social/me/retroachievements` | `RetroUserUpdate` (`user`, empty to stop sharing) | `204`. `422` for a name RetroAchievements does not know. No password or key: emulators submit the unlocks |
| `GET /social/people/{user_id}/retroachievements` | | `RetroProfile` or `null`: points and the unlocks of the last 30 days, read with the Depot's key, for those who may see the stats section |
| `PUT /social/progression` | `ProgressionSummary` (`level`, which must match `xp` on the curve in `crates/core/src/progression.rs`; `badges` of known ids, each tier once; at most 20 `goals` with a `target` from 1 to 100000 and `starts_at` before `ends_at`) | `204`; replaces the person's last summary |
| `GET /social/progression/together` | | `TogetherMinutes`: the viewer's minutes in played-together entries, for the launcher's badge |
| `POST /social/friends/{user_id}` | | `Friendship`: sends a request, or accepts theirs. `422` for oneself, at most 100 waiting requests |
| `DELETE /social/friends/{user_id}` | | `204`: removes the friendship, cancels or declines a request |

- **Presence**: a launcher reports every 60 seconds and on each change. A report older than 180 seconds means offline. Invisible mode and an `activity` section hidden from the viewer show no presence at all; a hidden game shows as `online` with no game.
- **Play sessions**: when a person stops or switches games, the Depot records the session (one minute or longer; a launcher that stopped reporting ends its session where it was last heard from). Profile stats (`stats` section) are the totals and the 10 most recent games of these sessions, without hidden games.

### Feed and reviews

The feed is stored once and built for each viewer on every read, so a later privacy change or hidden game changes past entries too. Types are in `crates/core/src/feed.rs`.

| Endpoint | Body | Response |
| --- | --- | --- |
| `GET /social/feed?before_time=&before_id=&kind=` | | `FeedPage`: up to 30 `Activity` entries, newest first, and `next_before` for the next page. `kind=new_game` keeps only the games that arrived |
| `POST /social/posts` | `NewPost` (`body` up to 2000 characters, optional `game`, `visibility` `community` or `friends`) | The `Activity` |
| `DELETE /social/activity/{id}` | | `204`: deletes the viewer's own entry, or takes them out of a played-together one. `403` for someone else's |
| `PUT /social/activity/{id}/reactions` | `ReactionUpdate` (`like`, `gg`, `wow` or `laugh`, `is_on`) | `204` |
| `GET /social/activity/{id}/comments` | | `Comment[]`, oldest first, at most 200 |
| `POST /social/activity/{id}/comments` | `NewComment` (up to 500 characters) | `201`. `409` past 200 comments |
| `DELETE /social/comments/{id}` | | `204` for the comment's author or the entry's author, else `403` |
| `GET /social/reviews?game_key=` | | `GameReviews`: thumbs up and down counts, the newest 200 reviews, the viewer's own apart |
| `PUT /social/reviews` | `ReviewUpdate` (`game`, `is_positive`, `body` up to 4000 characters or empty) | `204`; one review per person and game |
| `DELETE /social/reviews?game_key=` | | `204` |
| `GET /social/compatibility?game_key=` | | `GameCompatibility`: the newest 200 compatibility reports (`author`, `emulator_id`, `rating`, `note`, `updated_at`), the viewer's own in `mine` |
| `PUT /social/compatibility` | `CompatReportUpdate` (`game`, `emulator_id` of lowercase letters, digits and dashes, `rating` one of `perfect`, `playable`, `in_game`, `menus`, `broken`, `note` up to 500 characters or empty) | `204`; one report per person, game and emulator |
| `DELETE /social/compatibility?game_key=&emulator_id=` | | `204` |
| `GET /social/performance?game_key=` | | `GamePerformance`: `groups` of the newest 1000 reports by `device` (`steam_deck`, `low_end`, `high_end`), `gpu`, `emulator_id` and `settings_preset` (the shared settings variant in use, or `null`), each with `report_count`, the median `average_fps` and `low_fps` (the slowest 1 % of frames) and `updated_at`, most reports first; `my_report_count` for the viewer |
| `POST /social/performance` | `NewPerformanceReport` (`game_key`, `device`, `cpu` and `gpu` names up to 100 characters, `emulator_id` or `null`, `settings_preset` or `null`, `average_fps` and `low_fps` above 0 and at most 1000 with `low_fps` not above `average_fps`, `stutter_count`, `duration_seconds` from 60 to a week) | `204`; each person keeps their latest 10 per game |
| `DELETE /social/performance?game_key=` | | `204`; removes the viewer's reports for the game |
| `GET /screenshots?game_key=` | | `DepotScreenshot[]` of the caller's person only (`id`, `game_key`, `taken_at`, `size_bytes`, `format` png, jpeg or webp, SHA-256 `checksum`), newest 500; `game_key` optional |
| `POST /screenshots?game_key=&taken_at=` | the picture, raw, with `x-patina-sha256` | `201 DepotScreenshot`, or `200` with the stored one when the person already has this checksum. PNG, JPEG or WebP by its first bytes, 40 MiB at most, 4 GiB per person (`quota_reached` beyond); counts against the download rate limit |
| `GET /screenshots/{id}/file` | | The picture with its own `Content-Type` and `X-Content-Type-Options: nosniff`; `404` for anyone else's |
| `DELETE /screenshots/{id}` | | `204`; `404` for anyone else's |

An entry, its reactions and its comments are `404` to a viewer who may not see the entry.

- **Played**: one entry per person, game and evening (sessions less than 3 hours apart add up), started by a session of 5 minutes or more. Shown to whom the author's `activity` section allows.
- **Played together**: friends whose sessions on the same game overlap 10 minutes or more share one entry, with no author. Each person shows to whom their `played_together` section allows; with fewer than two shown, the entry is left out, and each person's own played entry shows instead.
- **New game**: one entry per game family once it can be downloaded, shown to those who may download it. The first run dates entries when the games were added.
- **Request fulfilled**: the requester's entry, shown by their `activity` section to those who may download the game.
- **Posts** show to `community` or `friends`. Reviews are for everyone on the Depot.
- Hidden games and invisible mode make no played entries, and a game hidden later leaves the feed.

## Chat

Direct messages between friends. Types are in `crates/core/src/chat.rs`. The owner never reads conversations: only messages a recipient reported.

| Endpoint | Body | Response |
| --- | --- | --- |
| `GET /chat/status` | | `ChatStatus`: unread total, and `limit` (`key_disabled` or `muted`, with `muted_until`) when the owner stops this key sending |
| `GET /chat/conversations` | | `Conversation[]`: friends and anyone with messages, latest message first, with unread counts, `can_send` and `is_blocked` |
| `GET /chat/conversations/{user_id}?before_id=` | | `ChatPage`: up to 50 messages, oldest first, and `next_before` for older ones |
| `POST /chat/conversations/{user_id}` | `NewChatMessage` (`body` up to 2000 characters, optional `game`) | `201` and the `ChatMessage`. `409` unless they are friends and neither blocked the other, or when the owner muted the person or turned chat off for the key. `429` past 30 messages a minute |
| `PUT /chat/conversations/{user_id}/read` | | `204`: their messages so far are read |
| `DELETE /chat/messages/{id}` | | `204`: the sender empties the message, which keeps its place as deleted. `403` for the recipient |
| `POST /chat/messages/{id}/report` | | `204`: the recipient reports it to the owner. `404` for anyone else |
| `PUT /chat/blocks/{user_id}` | `BlockUpdate` (`is_blocked`) | `204`. Blocking stops messages both ways |

## Progress and leaderboards

Launchers report progress for leaderboards, challenges and recaps. Types are in `crates/core/src/progress.rs`. Only unlocks from store-tracked lists (Steam, RetroAchievements) are sent, never self-reported ones, and nothing while tracking is paused. Reports merge: a game keeps its earliest unlock and beaten dates, so a launcher splits a large library into several reports of at most 48 KiB (`split_report`), splitting one game's unlocks when needed.

| Endpoint | Body | Response |
| --- | --- | --- |
| `PUT /social/progress` | `ProgressReport` (`games`: `game`, `achievements_total`, `unlocked` with `source`, `api_name`, `title`, `unlocked_at` and RetroAchievements `points` up to 1000, `beaten_at`) | `204`. `422` for more unlocks than achievements, or an invalid entry. An unlock dated in the future counts from now |
| `GET /social/leaderboard?game_key=&metric=&period=` | | `Leaderboard` for one game across the Depot |

`metric` is `playtime` (minutes from the play sessions the Depot saw), `achievements` (unlocks) or `retro_points`; `period` is `week` (7 days), `month` (30 days) or `all`. Entries are best first, 50 at most, and equal values share a rank. A person appears only when their stats visibility allows the viewer, and their hidden games never count.

## Challenges

A goal, a window of up to 90 days and a result board. Types are in `crates/core/src/challenges.rs`. Goals (`ChallengeGoal`, tagged by `kind`): `beat_game` (beaten inside the window, earliest first), `most_playtime` (minutes the Depot saw inside the window, one game or any, most first) and `unlock_achievement` (a store-tracked achievement unlocked inside the window, earliest first). Results come from reported progress and play sessions on every read; a person appears only when their stats visibility allows the viewer, and hidden games never count. The Depot has 20 open challenges at most; ended ones stay listed 14 days. Fastest time is not offered: no emulator or RetroAchievements data Patina reads gives run times.

| Endpoint | Body | Response |
| --- | --- | --- |
| `GET /social/challenges` | | `Challenge[]` the owner set, ending soonest first |
| `GET /admin/challenges` | | `DepotChallenge[]`: the owner's Depot-wide challenges, without results |
| `GET /admin/challenges/games` | | `PresenceGame[]`: ready Depot games keyed as launchers name them, for goals |
| `POST /admin/challenges` | `NewChallenge` (`title` of one line up to 100 characters, `goal`, `starts_at` no more than a day ago, `ends_at` in the future) | `201`. `422` for an invalid goal or window, `409` past 20 open challenges |
| `DELETE /admin/challenges/{id}` | | `204` |

Live event: `challenges_changed` to everyone.

## Recaps

Yearly recaps, types in `crates/core/src/recap.rs`. A year is open from 1 December of that year (UTC) and after; earlier years and years before 2020 answer `422`. Years run in UTC.

| Endpoint | Body | Response |
| --- | --- | --- |
| `GET /social/recap?year=` | | `PersonalRecap`: the friend the viewer played with longest in played-together entries (only when that friend's played-together section is visible to the viewer and neither hides the game), and the year's unlock fewest people on the Depot have, among games at least two people reported progress for |
| `GET /social/depot-recap?year=` | | `DepotRecap`: total minutes and players, the five most played games and most active people, the five games most played together, new games added and requests fulfilled. Only people whose stats section is set to `community` count, by name or in totals; a played-together entry counts only when everyone in it does; hidden games never count |

## Discord bot

Not an HTTP API: the bot runs inside the Depot when `PATINA_DEPOT_DISCORD_BOT_TOKEN` (or `_FILE`) is set, signs in to Discord's gateway with the `GUILDS` intent only, and registers its slash commands globally. Commands answer only people whose Discord account the owner linked (`users.discord_id`), always as ephemeral replies, in the person's Discord language (English or French), with what that person may see on the Depot:

| Command | Answer |
| --- | --- |
| `/request game [platform]` | Creates or joins a request, as `POST /requests` would; PC by default |
| `/status [request]` | The person's followed requests and their status |
| `/recap [user]` | The Depot's latest open year, or that person's year when their stats are visible to the caller |
| `/whoplays game` | People whose stats the caller may see who played a game by that title, hidden games left out |
| `/profile [user]` | Name, then status and bio, stats and recent games as the caller may see them |

Every minute the bot posts new feed entries to the channels the owner chose, once each (a cursor in `settings`; a new bot starts from now). A channel may hold people who are not friends, so a post shows only what the whole community may see: sessions of people whose activity is `community`, played-together entries whose people all opened that section to `community`, and new games and fulfilled requests only for games every active account may download (a fulfilled request also needs its author's activity open). Sessions wait 15 minutes after they stop growing. On 1 January the bot posts the Depot's recap of the year before. Posts never mention anyone, escape markdown and stay under 2000 characters.

## Public profile pages

A read-only web page of a person's profile, off by default, shared by a secret link (owner's choice in `docs/decisions.md`). Types are in `crates/core/src/social.rs`. The link holds 64 hex digits (256 random bits); the Depot stores only their SHA-256, so the launcher shows the link once. The page is served at the Depot's root, not under `/api/v1`, and is the one route a visitor reaches without a client key; the access-mode check still applies, so it opens from outside the home network only on a public Depot.

| Endpoint | Body | Response |
| --- | --- | --- |
| `GET /social/public-link` | | `PublicLinkStatus` (`is_on`, `created_at`) |
| `PUT /social/public-link` | | `PublicLink` (`path`: `/p/` and the token). Turns the page on, or replaces the link: the old one stops working |
| `DELETE /social/public-link` | | `204`: the page is off |
| `GET /p/{token}` (no key) | | `200` HTML in English or French from `Accept-Language`: the name and member date, the status and bio when the profile section is set to `community`, and playtime, games played, games beaten and recent games when stats are. Never presence, chat or hidden games. No scripts, no cookies, `Cache-Control: no-store`, `noindex`. `404` for an unknown or malformed token. `429` past 120 views in 15 minutes from one address, found or not |
| `GET /p/style.css` (no key) | | The page's stylesheet, built from the raw scales in `packages/ui/src/tokens.css` |

## Modpacks

Mod profiles people share (`patina_core::modpacks`). Everyone with a client key reads them, as with reviews; only the author changes or deletes one. A modpack lists mods by source (`modio` with the mod.io game id, or `nexus` with the Nexus domain), mod id, optional file id, name, version and whether it is on, in load order, plus text config files relative to the game folder (no `..`, absolute paths or backslashes; at most 50 files, 256 KiB each, 2 MiB in all). The Depot never stores mod files: each launcher downloads them from the source.

| Method | Path | Body | Returns |
| --- | --- | --- | --- |
| GET | `/api/v1/modpacks?game_key=` | | `ModpackSummary[]`, best rated first, at most 100 |
| POST | `/api/v1/modpacks` | `NewModpack` | 201 `ModpackSummary`; 409 past 50 modpacks per person |
| GET | `/api/v1/modpacks/{id}` | | `Modpack` (summary, mods, config files) |
| PUT | `/api/v1/modpacks/{id}` | `NewModpack` | `ModpackSummary`; 403 for anyone but the author |
| DELETE | `/api/v1/modpacks/{id}` | | 204; 403 for anyone but the author |
| PUT | `/api/v1/modpacks/{id}/rating` | `{ "is_positive": true \| false \| null }` | `ModpackSummary`; `null` takes the rating back |
| GET | `/api/v1/modpacks/{id}/comments` | | `Comment[]`, oldest first, at most 200 |
| POST | `/api/v1/modpacks/{id}/comments` | `NewComment` | 201; 409 past 200 comments |
| DELETE | `/api/v1/modpacks/comments/{id}` | | 204; the comment's or the modpack's author only |

Each `ModpackSummary` says `is_mine` for the viewer. Modpacks of disabled people are not found. An invalid modpack or comment is 422.

## Shared emulator data

Shader caches and per-game emulator settings people share (`patina_core::emulator_data`, section 8.14). Everyone with a client key reads them, like modpacks; only the uploader or author removes or changes theirs, and anyone else gets 404. Items of disabled people are not found. Both are data only: the Depot never opens a cache, and settings are checked key and value pairs that cannot break out of their line.

A shader cache is the emulator's per-game cache folder as a zip, for one emulator, emulator version and game serial (a Switch title id or a disc serial). A cache that only works with the GPU family that built it carries `gpu_vendor` (`nvidia`, `amd`, `intel`, `other`) and `gpu_driver` (such as `nvidia`, `amdgpu`, `i915`); a portable cache carries neither. There is no size limit per cache. An upload is refused with `sharing_allowance_reached` past the person's allowance when the owner set `PATINA_DEPOT_SHARED_UPLOAD_GB`, and with `storage_full` when the data disk would drop under 5 % free.

| Method | Path | Body | Returns |
| --- | --- | --- | --- |
| POST | `/api/v1/shader-caches?emulator_id=&emulator_version=&serial=[&gpu_vendor=&gpu_driver=]` | the archive, raw, with `x-patina-blake3` (lowercase hex) | 201 `ShaderCache`; 422 when the sum does not match or a field is not valid; 409 when the person already shared this cache. Counts against the download rate limit |
| GET | `/api/v1/shader-caches?emulator_id=&emulator_version=&serial=&gpu_vendor=&gpu_driver=` | | `ShaderCache[]` that fit this computer: the same emulator version, and for driver-specific caches the same vendor and driver. Newest first, at most 50 |
| GET | `/api/v1/shader-caches/{id}/file` | | The archive, with `Range` support and its sum in `x-patina-blake3`, which the launcher verifies. Counts against the download rate limit |
| DELETE | `/api/v1/shader-caches/{id}` | | 204 |
| GET | `/api/v1/emulator-configs?emulator_id=&serial=` | | `EmulatorConfig[]`, best rated first, at most 100 |
| POST | `/api/v1/emulator-configs` | `NewEmulatorConfig`: a title (100 characters), notes (2000), and 1 to 4 `variants`, one per `preset` (`steam_deck`, `low_end`, `high_end`, or `null` for any hardware), each with 1 to 200 settings (`section`, empty for RetroArch, `key` and `value`, one line, no `=`, brackets, quotes, `#` or `;` in names, no quotes or control characters in values) | 201 `EmulatorConfig`; 409 past 200 per person |
| PUT | `/api/v1/emulator-configs/{id}` | `NewEmulatorConfig` with the same emulator and serial | `EmulatorConfig` |
| DELETE | `/api/v1/emulator-configs/{id}` | | 204 |
| PUT | `/api/v1/emulator-configs/{id}/rating` | `{ "is_positive": true \| false \| null }` | `EmulatorConfig`; `null` takes the rating back |

## Shared save states

A person sends a save state to a friend (`patina_core::save_states`, section 8.16). Only friends send to each other: anyone else, and a friend who is disabled, is not found. Only the sender and the recipient see, download or remove a state. The state is tied to the game (`game_key`), the CRC-32 of the ROM it was made with and the emulator version, so the recipient's launcher warns when its own differ. The file is data only, never opened by the Depot. It counts in the sender's allowance with shader caches (`PATINA_DEPOT_SHARED_UPLOAD_GB`), stops at `storage_full` the same way, and has no size limit of its own. A recipient holds at most 100 states.

| Method | Path | Body | Returns |
| --- | --- | --- | --- |
| POST | `/api/v1/save-states?recipient_id=&game_key=&title=&rom_crc32=&emulator_id=&emulator_version=[&note=]` | the state file, raw, with `x-patina-blake3`. Title 120 characters, note 200, `rom_crc32` 8 lowercase hex digits | 201 `SharedSaveState`; 404 for anyone but a friend; 409 when the friend has 100 waiting; 422 when the sum does not match or a field is not valid. Counts against the download rate limit. The recipient gets `save_states_changed` with `is_new` |
| GET | `/api/v1/save-states` | | `SharedSaveState[]` sent or received, newest first, at most 200, with `is_sent_by_me` |
| GET | `/api/v1/save-states/{id}/file` | | The file, with `Range` support and its sum in `x-patina-blake3`, which the launcher verifies. Counts against the download rate limit |
| DELETE | `/api/v1/save-states/{id}` | | 204, for the sender or the recipient; the other one gets `save_states_changed` |

## Box art, scans and manuals

Artwork from ScreenScraper for a ROM the launcher has (`patina_core::scans`, section 8.16). The owner sets a ScreenScraper developer id and password and their own account in the Depot config (`PATINA_DEPOT_SCREENSCRAPER_*`); without all four the lookup answers `not_configured`. The Depot makes every ScreenScraper request, one at a time, and never sends the account values to launchers: media URLs are stored without them and only ScreenScraper's HTTPS hosts are fetched. Answers are kept 90 days (7 for an unknown file), so a game file costs one ScreenScraper request.

| Method | Path | Body | Returns |
| --- | --- | --- | --- |
| GET | `/api/v1/scans?platform=&rom_crc32=&size_bytes=&file_name=[&serial=]` | | `ScanLookup`, tagged by `state`: `not_configured`, `not_found`, `unavailable` with a `reason` (`quota_reached`, `closed`, `refused`), or `found` with the `title` and `media` (`ScanMedia`: `id`, `kind`, `region`, `format` `png`, `jpg` or `pdf`). 422 for a platform without ROMs, a CRC-32 that is not 8 lowercase hex digits, or a file name with a path or control characters. Counts against the download rate limit |
| GET | `/api/v1/scans/media/{id}/file` | | The image or PDF manual, with `Range` support, its content type and its sum in `x-patina-blake3`, which the launcher verifies. The Depot fetches it from ScreenScraper the first time and checks it starts like its format. 404 when ScreenScraper has no such file; 409 when ScreenScraper is not answering; `storage_full` when the disk is low. Counts against the download rate limit |

## Price history

Prices from IsThereAnyDeal (`patina_core::prices`, section 8.16). The owner sets an IsThereAnyDeal API key in the Depot config (`PATINA_DEPOT_ITAD_API_KEY` or `_FILE`); without it the lookup answers `not_configured`. The Depot makes every IsThereAnyDeal request, one at a time and spaced, with the key in the `ITAD-API-Key` header, and never sends it to launchers. An answer is kept per game and country, 12 hours when found and 7 days when unknown; failures are not kept.

| Method | Path | Body | Returns |
| --- | --- | --- | --- |
| GET | `/api/v1/prices?country=[&steam_app_id=][&title=]` | | `PriceHistory`, tagged by `status`: `not_configured`, `not_found`, `unavailable` (IsThereAnyDeal refused or did not answer; try later), or `found` with `title`, `page_url` (the game's IsThereAnyDeal page, to credit it), `history` (`PricePoint`: `timestamp`, `shop_id`, `shop_name`, `price_cents`, `regular_cents`, `currency`, `cut`; newest first, two years at most, 500 at most), `lowest` (the lowest price ever, or null) and `fetched_at`. A Steam app id wins over a title; a title must match IsThereAnyDeal's exactly. 422 for a country that is not two uppercase letters, a zero app id, an empty, overlong (200) or control-character title, or neither. Counts against the download rate limit |

## Outside lookups

Lookups at IGDB, SteamGridDB, Steam, RetroAchievements and mod.io with the owner's keys (`patina_core::sources`, section 8.7). The owner sets each key in the Depot config (`PATINA_DEPOT_IGDB_CLIENT_ID` and `_CLIENT_SECRET`, `PATINA_DEPOT_STEAMGRIDDB_API_KEY`, `PATINA_DEPOT_STEAM_API_KEY`, `PATINA_DEPOT_RETROACHIEVEMENTS_API_KEY`, `PATINA_DEPOT_MODIO_API_KEY`; the secrets also as `_FILE`). The Depot makes every request and passes the service's answer on, never a key. The list of lookups is closed: a client cannot name an address, a path or a query of its own. Any client key may ask, since the answers are public data and not Depot games. Steam shows the owner of its key their own private game details, so people with a client key could look those up by the owner's Steam id.

| Method | Path | Body | Returns |
| --- | --- | --- | --- |
| GET | `/api/v1/sources` | | `DepotSources`: `igdb`, `steamgriddb`, `steam`, `retroachievements` and `modio`, true when the Depot has that key. Depots before 0.1.1 answer 404 |
| POST | `/api/v1/sources/lookup` | `SourceRequest`, tagged by `kind`: `igdb_game` (`title`, `platform`), `igdb_series` (`name`), `igdb_details` (`title`, `platform`), `igdb_by_id` (`id`), `steam_grid_search` (`title`), `steam_grid_images` (`art`, `game`), `steam_schema` (`app_id`, `language`), `steam_unlocks` (`steam_id`, `app_id`), `steam_owned` and `steam_player` (`steam_id`), `retro_hashes` (`console_id`), `retro_progress` (`user`, `game_id`), `retro_user` (`user`), `modio_games` (`query`), `modio_game` (`game_id`), `modio_mods` (`game_id`, `query` or null), `modio_mod` (`game_id`, `mod_id`), `modio_file` (`game_id`, `mod_id`, `file_id`) | `SourceAnswer`, tagged by `status`: `not_configured`, `not_found`, `private` (the Steam profile's game details), `refused` (the service refused the key), `unavailable` (try later), or `found` with `body`, the service's JSON as text. 422 for an unknown kind, an empty, overlong (200) or control-character text, or an account id in the wrong form. 400 lookups per minute and key, then 429 |

Found answers are kept under a hash of the request: 7 days for details, artwork, achievement lists and ROM hashes, 1 day for mod.io games, 1 hour for mod lists and names, 5 minutes for owned games and RetroAchievements progress. Steam unlocks and mod files are never kept.

## Controller layouts

People share a game's remapping per kind of controller (`patina_core::controller`, section 8.14). Everyone with a key reads and rates them; only the author changes or removes theirs. A layout is data only: buttons, keys from a fixed list, mouse buttons and action set switches, checked by `ControllerLayout::problem` before it is stored.

| Method | Path | Body | Returns |
| --- | --- | --- | --- |
| GET | `/api/v1/controller-layouts?game_key=&family=` | | `SharedLayout[]`, best rated first, at most 100; leave `family` out for every kind (`xbox`, `play_station`, `nintendo`, `steam_deck`, `other`) |
| POST | `/api/v1/controller-layouts` | `NewSharedLayout`: `game_key`, `family`, a title (80 characters), notes (1000) and a `layout` of 1 to 4 action sets, each with a name (40 characters), bindings with each button once, and gyro settings (sensitivity 10 to 500) | 201 `SharedLayout`; 409 past 200 per person |
| PUT | `/api/v1/controller-layouts/{id}` | `NewSharedLayout` with the same game | `SharedLayout` |
| DELETE | `/api/v1/controller-layouts/{id}` | | 204 |
| PUT | `/api/v1/controller-layouts/{id}/rating` | `{ "is_positive": true \| false \| null }` | `SharedLayout` |

## Remote installs

A person's devices (a phone, another PC) queue installs of Depot games on that person's own PCs (`patina_core::remote`, `docs/decisions.md`). Launchers report themselves; nobody sees or drives another person's PCs, and another person's or a revoked key's device is not found.

| Method | Path | Body | Returns |
| --- | --- | --- | --- |
| PUT | `/api/v1/devices/me` | `DeviceReport` (`name`, `platform` `windows`, `linux` or `steam_deck`, at most 16 `drives` with a launcher-chosen `id`, a `label` that is never a full path, and `free_bytes`, and at most 4 `mac_addresses` as lowercase `aa:bb:cc:dd:ee:ff`, for Wake-on-LAN) | 204 |
| DELETE | `/api/v1/devices/me` | | 204: this launcher no longer offers itself |
| GET | `/api/v1/devices` | | `Device[]`: the person's PCs with keys still valid, `last_seen_at` from the key, `is_this_device`, and `can_wake` when the Depot sends Wake-on-LAN and the PC reported an adapter. MAC addresses are never returned |
| POST | `/api/v1/devices/{key_id}/wake` | | 202 once a magic packet per reported adapter went to UDP port 9 of `PATINA_DEPOT_WAKE_ON_LAN_BROADCAST`. Only the person's own PCs: anyone else's is 404. 409 when `PATINA_DEPOT_WAKE_ON_LAN` is not `true` or the PC reported no adapter. Counts against the download rate limit |
| POST | `/api/v1/remote-installs` | `NewRemoteInstall` (`device_key_id`, `game_id` the family id, `drive_id`) | 201 `RemoteInstall` with the newest build's title and size; 404 for a PC or game the person cannot see; 422 for an unknown drive; 409 when that PC already installs the game or 50 installs are waiting |
| GET | `/api/v1/remote-installs` | | `RemoteInstall[]`, newest first, at most 100 kept |
| GET | `/api/v1/remote-installs/queue` | | This PC's queued and downloading installs |
| PUT | `/api/v1/remote-installs/{id}` | `RemoteInstallUpdate` (`state`, `progress_bytes` up to `total_bytes`, `error` up to 300 characters) | 204; 403 for any key but the target PC's; 409 once it ended. States go `queued`, `downloading`, then `installed`, `failed` or `cancelled` |
| DELETE | `/api/v1/remote-installs/{id}` | | 204: cancels a waiting or running install, or clears one that ended |

## Game invites

A person invites up to 8 friends to a game, optionally with where they host netplay. The Depot only passes the invite: the game goes straight between the two computers, on their network or a VPN. Types are in `crates/core/src/netplay.rs`. An invite waits 30 minutes.

| Endpoint | Body | Response |
| --- | --- | --- |
| `GET /social/invites` | | `GameInvite[]` waiting for this person, newest first. Invites from someone no longer a friend, or blocked either way, are left out |
| `POST /social/invites` | `NewInvite` (`to_user_ids`, `game`, optional `netplay` with an IP `address` and a `port` of at least 1024) | `201`. `422` for an address that is loopback, link-local, multicast or otherwise unreachable. `404` for an unknown or disabled person, `409` unless every one is a friend not blocked either way. `429` past 30 invites in 10 minutes. A new invite for the same game replaces the waiting one |
| `DELETE /social/invites/{id}` | | `204`: the recipient accepts or declines, or the sender cancels. `404` for anyone else |

## Requests

People ask the owner for a game or a system file. Everyone asking for the same thing follows one request: the same kind and platform, and the same catalog key (`steam:620`) or the same title ignoring case and spacing. A follower sees how many people follow, never who. A status timeline records each step: `requested`, `approved`, `ready` for a request the owner fulfils by hand; `searching`, `found`, `downloading` and `importing` come between `approved` and `ready` when the Depot fetches the game itself. `declined` and `cancelled` close a request. Fulfilling a game request gives every follower access to the game. A person follows at most 25 open requests.

| Method and path | Body | Response |
| --- | --- | --- |
| `GET /requests` | | `DepotRequest[]` the key's user follows, latest change first, each with its timeline. `game_id` is set once ready |
| `POST /requests` | `CreateRequest` | `201` and the `DepotRequest`: a new request, or the open one for the same thing, now followed. Asking again changes nothing. `409` when the person can already download a ready game of that name, or follows 25 open requests |
| `GET /requests/open?catalog_key=<key>` | | `OpenRequest` or `null`: the open request for a catalog game, whoever made it, so the launcher offers **Notify me** |
| `DELETE /requests/{id}` | | `204`; the person stops following. A request nobody follows any more, and not yet ready, is cancelled. `404` for a request the key's user does not follow |

Owner endpoints, under `/admin`:

| Method and path | Body | Response |
| --- | --- | --- |
| `GET /requests` | | `AdminRequest[]`, latest change first, with followers (name, whether they asked first, their note) and timeline |
| `POST /requests/magnet` | `AddMagnet` (`magnet`, `title`, `platform`) | `201`. Starts a request nobody follows with this magnet link in qBittorrent, then imports it like any request. The link is never stored. `409` without qBittorrent, `422` for anything but one magnet link |
| `POST /requests/{id}/approve` | | `204`. `409` unless the request is `requested` |
| `POST /requests/{id}/decline` | `DeclineRequest` | `204`. The optional reason (300 characters) is shown to followers. `409` for a closed request |
| `POST /requests/{id}/fulfil` | `FulfilRequest` | `204`. A game request names the game (a build id or game id); every follower who does not see every game is given it. A system file request needs none. `409` for a closed request |
| `GET /acquisition` | | `AcquisitionStatus`: whether searching and downloading is set up, each search source (Prowlarr or Torznab, by host name, never its address or key) and qBittorrent, with whether they answered last time |
| `GET /requests/{id}/releases` | | `ReleaseCandidate[]` from the last search, accepted first by score: title, source, size, seeders, date, score, `ReleaseRejection[]` and whether it was sent to qBittorrent |
| `POST /requests/{id}/search` | | `202`. Searches now. An approved game request starts searching; `409` for other statuses or when acquisition is not set up |
| `POST /requests/{id}/grab` | `GrabRelease` | `202`. Sends the owner's pick to qBittorrent, rejected or not. `409` when the request is not `searching`, when the Depot restarted since the search (search again), or when qBittorrent refuses it |

### Searching and downloading

qBittorrent and an import folder are enough for magnet links the owner adds. With a search source too (Prowlarr, or Torznab feeds optionally behind FlareSolverr), qBittorrent and an import folder configured, approving a game request moves it to `searching`. Every source is searched in the PC (4000) or console (1000) category; each release is read and rejected when it is another game (sequel, subtitle, remaster), another platform, an update, DLC, trainer, crack, soundtrack, video, pack, another operating system, only in other languages, suspicious, of an impossible size, without seeders or blocked. The best accepted release (seeders, trusted groups, included DLC, newest version) goes to qBittorrent in the Depot's category, tagged `patina-request-<id>`: `found`, then `downloading` with `progress`. A failed or vanished torrent blocks that release and searches again. With nothing accepted, the request stays `searching` with the `no_match` note and is searched again every 6 hours. A finished download is hard-linked into the import inbox (copied across disks; seeding files are never moved) and imported with the request's title and platform: `importing`, with the `waiting_for_review` note until the game is ready, then `ready`. A failed import stays in the inbox with the `import_failed` note. `AdminRequest.acquisition_note` carries these notes. Download links are kept in memory only, as they can carry keys. System file requests are never searched. Unreachable sources and qBittorrent raise `search_unavailable` and `downloader_unavailable` alerts.

## Admin endpoints (owner session)

Under `/api/v1/admin`.

| Method and path | Body | Response |
| --- | --- | --- |
| `POST /session` | `LoginRequest` | `AdminSession` and the cookie |
| `GET /session` | | `AdminSession` (to recover the CSRF token after a reload) |
| `DELETE /session` | | `204`, cookie removed |
| `GET /users` | | `DepotUser[]` with their keys and game access |
| `POST /users` | `CreateUserRequest` | `201 DepotUser`; `409` when the username is taken (case does not matter) |
| `PATCH /users/{id}` | `UpdateUserRequest` | `DepotUser`. Disabling stops every key of the user. `receives_alerts` sends them health alerts over live events. `mute_chat_hours` stops their messages for up to 720 hours; 0 unmutes |
| `DELETE /users/{id}` | | `204`, with their keys |
| `PUT /users/{id}/access` | `UserAccessRequest` | `DepotUser`. Game ids are games (`family_id`), so access covers every build; unknown ids are ignored |
| `PATCH /keys/{id}` | `UpdateKeyRequest` (`can_chat`) | `204`. Turns chat off or on for one key |
| `GET /chat/reports` | | `ChatReport[]`: open reports with the message, who sent it to whom, oldest first |
| `DELETE /chat/reports/{id}` | | `204`: dismisses the report |
| `DELETE /chat/messages/{id}` | | `204`: empties the message and resolves its reports |
| `PUT /keys/{id}/quota` | `KeyQuotaUpdate` (`quota`: `bytes` from 1 MiB to 1 PiB and `period` `day` or `month`, or `null`) | `204`. Applies to the next file request. Allowances count the key's Depot downloads over the last 24 hours or 30 days; LAN downloads between launchers do not count. `ClientKeySummary` carries `quota` and `used_bytes` (over the quota window, or 30 days without one) |
| `GET /storage` | | `StorageReport`: per storage path the games and bytes kept there with free space, bytes per platform, the 25 largest games, and identical files of 1 MiB or more kept more than once (by BLAKE3), most space first, with the space the extra copies take |
| `GET /discord` | | `DiscordAdmin`: whether Discord sign-in is set up, the redirect to add in the Discord developer portal, and accounts waiting, oldest first |
| `POST /discord/requests/{id}/approve` | `ApproveDiscordRequest` (`user_id` or `username`) | `204`. Links the account to a person without one, or creates a person with its Discord name. `409` for a taken username or a person already linked. The account signs in again to get a key |
| `DELETE /discord/requests/{id}` | | `204`: declines; signing in again asks again |
| `DELETE /users/{id}/discord` | | `204`: Discord no longer signs the person in. Their keys stay |
| `GET /discord/bot` | | `DiscordBotStatus`: whether a bot token is configured, whether the bot is signed in to Discord now, and its `DiscordBotSettings` |
| `PUT /discord/bot` | `DiscordBotSettings` (`language`: `en` or `fr`; `activity_channel`, `played_together_channel`, `new_games_channel`, `requests_channel`, `recaps_channel`: a Discord channel id or empty) | `204`. `422` when a channel is not 1 to 20 digits. Read before each post |
| `POST /users/{id}/keys` | `CreateKeyRequest` | `201 CreatedKey`: the key once, and its link |
| `DELETE /keys/{id}` | | `204`, key revoked |
| `GET /settings` | | `DepotSettings` |
| `PUT /settings` | `UpdateSettingsRequest` | `DepotSettings`. A new access mode applies at the next start. `409` for `public` while the saved settings and the environment give neither a certificate nor a trusted proxy |
| `GET /library` | | `LibraryStatus`: scan state, files left to hash, storage health, read failures |
| `POST /library/scan` | | `202`; scans every storage path, then hashes new and changed files |
| `GET /games` | | `AdminGame[]`, one per build, review first, with `family_id`, `build_count` and `is_current_build` |
| `PATCH /games/{id}` | `UpdateGameRequest` | `AdminGame`. The executable must be one of the build's files; a PC game needs one before it is `ready`. A title applies to every build of the game; a typed version is never replaced by a scan. The status `hidden` takes every build off the Depot for everyone, new ones included, without touching files; any other status shows them again |
| `GET /games/{id}/contents` | | `GameContents`: `items`, the parts in the game's folder (`base`, `update`, `dlc`, `licence`, `other`) with path, title id, version, size and how many files are checked; `released`, what is missing next to the list of Switch releases (`missing_update`, named `missing_dlc`, `unnamed_dlc`, `checked_at`), `null` when the game is not in the list; `can_compare`; and `online`, whether a PC game holds an online fix (`online_fix`) or a LAN emulator (`local_network`). Told by file names only. `AdminGame.contents` holds the short form |
| `DELETE /games/{id}` | `?scope=build` (default) or `?scope=game` | `204`. Deletes from storage, then the record. `build` takes a previous build: `409` for the current build or a game's only build. `game` takes the game with every build, its access, pictures and metadata, and cancels queued remote installs of it. A game that has a folder of its own loses the whole folder, files no scan recorded included; in a folder shared with other games only its recorded files go. Links are removed, never followed. `409` while the library is scanned, when files could not be deleted, or when the folder is not there and no scan marked the game missing (its disk may be away): the record then stays. For a missing game only the record goes. The deletion goes on when the request is dropped |
| `GET /games/{id}/executables` | | `ExecutableCandidate[]`, likeliest first |
| `GET /system-files` | | `AdminSystemFile[]`: every system file entry found, with its folder, size, file count, and whether it is hashed or missing |
| `GET /tools` | | `DepotTool[]`: every entry of the tools folder that is not a system file, by name |
| `GET /games/{id}/art/{kind}` | | The picture found for a game: `cover`, `hero` or `logo`, as `AdminGame.art` says. `404` without one |
| `GET /imports` | | `ImportInbox`: whether imports are on, the size limit, whether a tools and a finished downloads folder are set, items (`ImportItem`: `origin` `inbox` or `finished`, `matches` with the games of that name that outside services know (`RecognisedGame`), name, size, folder or archive, `ImportGuess` of title, platform, format, version and system file kind, and `waiting`, `importing` or `failed` with a reason), the platforms with their formats, and the system file kinds with their platform (`ImportSystemKind`) |
| `PUT /imports/files/{name}` | The raw file | `201`. Streams to the inbox under a hidden name, renamed when complete. `422` over the size limit or for a name with a slash, a leading dot or a character Windows refuses; `409` when the name is taken or imports are off |
| `POST /imports/files/{name}/import` | `ImportRequest` | `202`. Unpacks (zip, 7z, RAR) or moves the item into `<released>/<platform>/<format>/<title>/` (`<title> v<version>/` with a version) with a `.patina/game.json`, then scans. The game waits in review. With `system_kind` set (its platform must match), the content replaces `<platform>/system/<kind>/` in the tools folder, or in the released games without one, with no manifest. With `is_tool` it goes to the tools folder as it is. The original leaves only when the import is in place. A failure shows on the item and raises an `import_failed` alert |
| `POST /imports/finished/{name}/import` | `ImportRequest` | `202`. The same for an item of the finished downloads folder. Its torrent leaves qBittorrent first, without its files. The Depot does this by itself for a game whose name and platform are certain; films and series are never listed |
| `GET /folders?path=` | | `FolderListing`: one level of the shares tree, folder names only, never a file's name. `path` is relative to the tree. Links are neither listed nor followed. `409` when the share does not answer within 20 seconds, or no shares folder is set |
| `GET /disks` | | `ImportDisks`: the folders the Depot imports from by itself, with their activity and counts, whether a scan is asked for (`is_scan_requested`), how many items the owner chose that are on their way (`asked_for`), and `leftovers`: hidden folders of interrupted moves in the library that no move of this database knows, which are never removed. A failed activity, item or move has a `code` (`DiskProblem`) beside its English `reason` |
| `POST /disks` | `AddDisk` | `201`. The scan and the automatic import start by themselves. `409` when the folder is, is inside or holds the import, tools, finished downloads, backup or data folder or another disk, or is inside the library; a folder around the library is fine, and the library is left out |
| `PATCH /disks/{name}` | `DiskChanges` | `204`. Move or copy, automatic or paused, folders left out. `is_automatic: true` also ends a stop. What waits in a folder left out leaves the plan at once |
| `DELETE /disks/{name}` | | `204`. Forgets the disk and its plan; touches no file and keeps the history. `409` while one of its games is being moved |
| `POST /disks/{name}/scan` | | `202`. Looks through it now, also when paused, and at every open question again |
| `POST /disks/{name}/stop` | | `204`. Ends the scan, and the import after the item that is going in. Answers are kept. An automatic disk goes on by itself six hours later, or at once with `is_automatic: true` or a scan |
| `GET /disks/{name}/items?status=&search=&cursor=` | | `DiskItems`, 100 at a time, with `folders`: how many of the whole list lie in each folder at the top of the disk. `is_answered` says that the owner answered an item. `status` is `ready`, `needs_answer`, `duplicate`, `left_alone`, `importing`, `imported` or `failed` |
| `PATCH /disks/{name}/items/{id}` | `DiskAnswer` | `204`. An import answer goes in next, also on a paused or stopped disk. `409` for console data and unfinished files, whatever the answer |
| `POST /disks/{name}/answers` | `DiskAnswers` | `DiskAnswersResult`. Up to 500 answers at once, and the plan worked out once. An item that is gone, on its way or never importable is in `refused` and does not stop the others |
| `POST /disks/{name}/import` | `DiskImport` | `202`. Brings ready items in from a paused or stopped disk; no ids means all that is ready. A failed item is tried again when its id is given, with the answer it had. `409` when nothing of it is ready or failed |
| `GET /disk-history?disk=&search=&cursor=` | | `DiskMoves`, the latest first, 100 at a time, `search` in titles and paths: what went where, also of disks that were forgotten |
| `POST /disk-history/{id}/undo` | | `202`. Puts the files back on the disk; for a copy or an unpacked archive, removes the library's copy. `409` when the disk or the library is away, the archive or the unpacked files changed since, something is in the way on either side, or the game got more files since. The item then stays on the disk until the owner answers |
| `DELETE /imports/files/{name}` | | `204`; the item leaves the inbox and its alert closes |
| `GET /setup-reports` | | `SetupReport[]` waiting for the owner |
| `POST /setup-reports/{id}` | | `204`; the report becomes the game's setup and other open reports for it close |
| `DELETE /setup-reports/{id}` | | `204`; dismissed |
| `GET /dashboard` | | `Dashboard`: users with last seen, downloads and bytes over 30 days, popular games, pending work (including requests to approve and open chat reports), library status, open health alerts (`HealthAlert`: `disk_low`, `storage_unavailable`, `scan_failed`, `backup_failed`, `import_failed`, `search_unavailable`, `downloader_unavailable`, with the path, inbox name or host concerned) and the backup schedule (`BackupStatus`) |

### Metadata

The Depot describes every game of the library by itself, one at a time, after each scan and import and for the games that were there before. Types are in `crates/core/src/metadata.rs`. Steam's public pages need no key; IGDB and SteamGridDB are asked when the owner set their keys.

| Method and path | Body | Response |
| --- | --- | --- |
| `GET /metadata` | | `MetadataStatus`: whether lookups run now, how many games there are, are described, have a cover, were not recognised or wait for a service that did not answer, the first 100 unrecognised games by title (`UnrecognisedGame`, whose `id` is a build as in `AdminGame.id`), whether an IGDB key is set (`has_igdb`), the services that refuse the owner's key (`refused`), how far the lookups under way are (`looked_up` of `to_look_up`), whether the owner asked for some that have not begun (`is_requested`), until when a pause lasts after a service did not answer (`paused_until`), and when the last lookups ended |
| `POST /metadata/scan` | `MetadataScan` (`is_whole`) | `202`. Looks up what is missing now, or every game again with `is_whole`. Ends a pause. The owner's choices and own values stay |
| `GET /games/{id}/metadata?search=` | | `AdminGameMetadata`: the state (`waiting`, `recognised`, `unrecognised`, `failed`), whether the owner chose the match, `found` with the game's id at each service, `own`, `shown` (`own` over `found`), `art`, the close matches (`MetadataMatch`, same names first), and when the game was and will be looked up. With `search`, `matches` are for that name instead and nothing is kept; `409` when no service answers |
| `PUT /games/{id}/metadata` | `UpdateGameMetadata` | `AdminGameMetadata`. `choice` is a `match` (`service`, `id`, `title`), `nothing` (no data, no pictures, no more lookups) or `automatic`. A chosen match is described before the answer, pictures included; after 45 seconds the answer comes with the state `waiting` and the Depot goes on by itself. `own` replaces every own value; a missing one shows the found one. `422` for a service without a key, a text that is too long (titles 200 characters, descriptions 5000 per language, 20 names per list) or a date that is not a day written `2020-09-17` |

- A game is recognised only by one exact name on its platform. Roman numerals and digits, accents and punctuation do not matter; a sequel, an edition or a subtitle does. When two games share the name (`Resident Evil 4` of 2005 and 2023), a year in the game's title or folder name, or the `steam_appid.txt` of a PC game, says which one it is. Without one the game stays unrecognised, with both as matches.
- IGDB says which platforms a game came out on, so it decides when its key is set. Without it Steam speaks for PC games and for consoles that share their games with the PC (Switch, Wii U, GameCube, Dreamcast, PS2 to PS5, Xbox 360, Xbox Series): never with a game released after the console's time, one with few reviews, or a name known to have been reused. Handhelds and older consoles need an IGDB or SteamGridDB key.
- Texts and genres are in English and French when Steam has them; IGDB's are in English. Release dates come from IGDB first, then Steam.
- A lookup a service did not answer is tried again after 5 minutes, then twice as long each time, up to a day, and keeps what was found before. After three in a row all lookups pause for 5 minutes. An unrecognised game is looked up again after 7 days, when its title changes, and when a new service gets a key.
- Pictures come only from the services' image hosts, at most 12 MiB each, are known by their first bytes (JPEG, PNG, WebP) and stay in the Depot's data folder under `art/`.

### Settings, restart, diagnostics and setup

Under `/api/v1/admin`, owner only like the endpoints above, except `GET /owner`. Types are in `crates/core/src/depot_settings.rs`. Labels, help, messages, checks and steps come in the language of `Accept-Language`, English or French.

A secret goes one way. No answer, error, log line or report holds one: a secret field has `value: null` with `is_set`, `source` and `is_unreadable`. A body the Depot cannot read answers `422` without repeating it. An error whose message is written for the page carries `Content-Language` (`en` or `fr`, from `Accept-Language`); every other message is in English.

| Method and path | Body | Response |
| --- | --- | --- |
| `GET /owner` | | `OwnerStatus` (`has_owner`). No session needed: the sign-in page shows how to create the owner account. Nothing else about the owner is said |
| `GET /settings/values` | | `SettingsView`: every setting (`SettingField`), the container's own settings, shown only (`LayoutField`), what each service is for and how to get its key (`SettingServiceInfo`), the redirect address to add in the Discord developer portal, and whether a change waits for a restart |
| `PUT /settings/values` | `UpdateSettingValues` (`changes`: `name` and `value`; `null` or blank clears) | `SettingsView`. All changes are saved or none. `422 SettingsErrorBody` with a `SettingProblem` per field: `missing`, `invalid`, `conflict` or `type_again`, and what is expected. `type_again`: a saved secret would go to another address than the one it was saved for (scheme, host and port), so it has to be in the same body. The import folder cannot be or contain the data, backup or a storage folder. A problem that was there before and that the change does not touch does not stop it. `409` for a secret when the settings key is missing or damaged |
| `DELETE /settings/values/{name}` | | `SettingsView`: the environment's value applies again. `404` for an unknown name, `422` like `PUT` when another setting needs this one |
| `GET /settings/proxies` | | `ProxiesView`: addresses on private networks that passed on a request for someone else since the process started (up to 4, newest first), also those the Depot refused or that sent plain http to its https port, and the one this request came through. A help to choose `trusted_proxy`, never trusted by itself |
| `POST /settings/services/{service}/test` | `TestServiceRequest` (`values`: typed values used for this test only, over the saved ones; `{}` tests what is saved; only settings of that service) | `ServiceTestResult`: `works`, `refused`, `unreachable`, `not_configured` or `unexpected`, one sentence that says what to do, and the service's version when it tells it. `422 SettingsErrorBody` for typed values that are not valid. 20 tests a minute, then `429` |
| `GET /run` | | `DepotRun`: this start's number and time, version, whether a change waits for a restart, the downloads, uploads and imports running now, and `confirm_before` |
| `POST /restart` | `RestartRequest` (`even_if_busy`) | `202`. `409` while a download, an upload or an import runs, unless `even_if_busy`. A restart waits for running imports and for a release on its way to qBittorrent, refuses new ones with `409`, then closes connections within 10 seconds. It is done when `GET /run` answers with a higher `number`. The session stays valid |
| `GET /diagnostics` | | `DiagnosticsReport`: the last run of the checks, made now if there is none since the start. The worst first |
| `POST /diagnostics` | | `DiagnosticsReport`: runs the checks again. 6 a minute, then `429` |
| `GET /diagnostics/report` | | `DiagnosticsText`: the last run and 20 log lines as text to paste, without secrets, people's names, IP addresses or the public address |
| `GET /diagnostics/log?level=&search=` | | `LogLine[]`: up to 200 recent warnings and errors, newest first, kept in memory only. `level` is `warning` or `error` |
| `GET /setup` | | `SetupChecklist`: the steps for a new Depot, from the saved settings, whether a storage or import folder is set (`has_storage_folder`), and whether the owner hid it. Backups count once the Depot can write to the folder or a backup is in it |
| `PUT /setup` | `UpdateSetup` (`is_hidden`) | `SetupChecklist` |

Settings by group. A value saved here wins over the environment variable `PATINA_DEPOT_<NAME>` (`log_level` is `PATINA_DEPOT_LOG`); lists are one entry per line.

| Group | Settings (kind) |
| --- | --- |
| `general` | `public_url` (`web_address`) |
| `access` | `trusted_proxy` (`ip_address`) |
| `library` | `storage_paths` (`folder_list`), `shares_dir` (`folder`), `shared_upload_gb` (`number`) |
| `imports` | `import_dir` (`folder`), `released_dir`, `tools_dir`, `finished_dir` (`folder`), `max_import_gb` (`number`), `prowlarr_url` (`web_address`), `prowlarr_api_key` (`secret`), `torznab_urls` (`secret_list`), `flaresolverr_url` (`web_address`), `qbittorrent_url` (`web_address`), `qbittorrent_api_key` (`secret`), `qbittorrent_username` (`text`), `qbittorrent_password` (`secret`), `qbittorrent_category` (`text`), `downloads_path_map` (`path_map`) |
| `metadata` | `igdb_client_id` (`text`), `igdb_client_secret`, `steamgriddb_api_key`, `steam_api_key`, `retroachievements_api_key`, `modio_api_key` (`secret`), `screenscraper_dev_id` (`text`), `screenscraper_dev_password` (`secret`), `screenscraper_user` (`text`), `screenscraper_password` (`secret`), `itad_api_key` (`secret`) |
| `discord` | `discord_client_id` (`text`), `discord_client_secret`, `discord_bot_token` (`secret`) |
| `backups` | `backup_dir` (`folder`), `backup_interval_hours`, `backup_keep` (`number`) |
| `advanced` | `log_level` (`log_level`), `wake_on_lan` (`switch`), `wake_on_lan_broadcast` (`ip_address`) |

Services: `igdb`, `steamgriddb`, `steam`, `retroachievements`, `modio`, `itad`, `screenscraper`, `prowlarr`, `torznab`, `flaresolverr`, `qbittorrent`, `discord`.

After a restart with another access mode or trusted proxy, `confirm_before` says until when the owner has to use the admin page. Any request with the owner's session, or a sign-in, confirms. Otherwise the Depot puts those settings back and restarts. With a trusted proxy, a request that does not come through it answers `403` with a message that says so.

## Library

- Storage paths (`PATINA_DEPOT_STORAGE_PATHS`) use the launcher layout: `<storage>/<platform>/<format>/<game>/`. A scan finds folders with a `.patina/game.json`, PC games as one folder each under `pc/<store>/`, and ROMs and disc images anywhere else, grouped the way the launcher groups them.
- DAT files (No-Intro, Redump) in `<data>/dats` verify ROMs by SHA-1. A verified ROM or a game with a manifest is `ready` at once; anything guessed from a name waits in review.
- System files live in `<storage>/<platform>/system/<kind>/` (`switch/system/keys`, `switch/system/firmware`, `ps2/system/bios`). They are scanned and hashed like games but are never games: nothing under a platform's `system` folder is taken for a ROM.
- Builds (docs/decisions.md, 2026-12-21): each folder is one build. A newly found folder is a later build of a game when it has the same manifest id, or the same platform, format and name without its version (`Patina Quest v1.3`, `Patina Racer (USA) (Rev 1).gba`) and a version that game does not have yet; the same version again is a copy and is skipped. Versions come from the manifest, a version tag in the name, a `version.txt` file, then the version stamped in the likeliest Windows executable. A build found by name takes the game's title, executable, arguments and setup, and waits in review. Launchers get the newest build that is ready and hashed (highest version, then latest added); the others stay downloadable until the owner deletes them. Imports take an optional version and go to a folder beside the first build.
- Games no longer found are marked missing, never deleted. A changed file loses its checksum, and the game is hidden from launchers until it is hashed again.
