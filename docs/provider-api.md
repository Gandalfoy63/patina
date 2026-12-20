# Patina Depot API

The contract between the launcher and Patina Depot. Every type here is defined once in `crates/core` (`patina_core::api`). Change this file in the same commit as any API change.

## Conventions

- **Base path**: `/api/v1`.
- **Transport**: HTTPS only. Plain HTTP is accepted only on loopback during development.
- **Authentication**: every endpoint requires `Authorization: Bearer <client key>`. A client key is a UUIDv4 created by the Depot owner, per person or device. The Depot stores only its SHA-256 hash. Keys can be revoked.
- **Authorization**: a key sees only the games and dependencies its owner allowed, checked on every object.
- **Format**: JSON request and response bodies, `snake_case` field names.
- **Live events**: one WebSocket per launcher for presence, chat, invites, request status, download progress and notifications. Not implemented yet.

## Errors

Every error response has a non-2xx status and this body (`ApiErrorBody`):

```json
{
  "code": "not_found",
  "message": "This endpoint does not exist. Check the launcher and Depot versions match."
}
```

| Code | Status | Meaning |
| --- | --- | --- |
| `not_found` | 404 | No such endpoint or object, or the key is not allowed to see it |
| `internal` | 500 | The Depot failed. Details are in the Depot log only |

The launcher branches on `code`, never on `message`. A message is written for the player and never holds a file path, SQL or a stack trace.

## Endpoints

None yet. Every path returns `404 not_found`. The first endpoints (keys, library, downloads) arrive in milestone 4.
