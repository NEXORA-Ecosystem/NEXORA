# NEXORA Task Management API

Programme B Phase 3 reference application. It demonstrates a real SQLite-backed
JSON API whose business logic is written entirely in NXL handlers and served by
the existing NEXORA HTTP server and CLI.

## What it demonstrates

- NXL-authored handlers for create, list, retrieve, update and delete.
- JSON request bodies and JSON responses with explicit status codes and headers.
- Route parameters (`/api/tasks/:id`) and query parameters (`status`, `limit`).
- A real NDB migration and parameterised SQL queries; no request data is
  concatenated into SQL.
- Structured validation and error responses.
- Atomic update/delete using explicit SQL transaction control through the
  existing `std.db.execute` builtin.
- Persistence in `database/tasks.sqlite` across CLI/server restarts.

## Setup and execution

Run all commands from this project directory.

Using a source checkout:

```powershell
cd examples/task-management-api
cargo run --manifest-path ../../compiler/Cargo.toml -- db:create
cargo run --manifest-path ../../compiler/Cargo.toml -- db:migrate
cargo run --manifest-path ../../compiler/Cargo.toml -- db:status
cargo run --manifest-path ../../compiler/Cargo.toml -- serve
```

Using an installed `nxlc` binary:

```powershell
cd examples/task-management-api
nxlc db:create
nxlc db:migrate
nxlc db:status
nxlc serve
```

The default bind address is `127.0.0.1:8080`, configured in `[web]`.

`db:create` creates the SQLite file, `db:migrate` applies
`database/migrations/0001_create_tasks.sql`, and `db:status` reports the applied
batch. A second `db:migrate` reports `nothing to migrate`.

## Endpoints

| Operation | Method and path | Handler |
|---|---|---|
| Create | `POST /api/tasks` | `handlers/create.nxl` |
| List | `GET /api/tasks?status=all&limit=20` | `handlers/list.nxl` |
| Retrieve | `GET /api/tasks/:id` | `handlers/get_one.nxl` |
| Update | `POST /api/tasks/:id/update` | `handlers/update.nxl` |
| Delete | `POST /api/tasks/:id/delete` | `handlers/delete.nxl` |

The current router supports only `GET` and `POST` routes; `PUT` and `DELETE`
routes are rejected by `web.rs`. Update and delete are therefore exposed as
`POST` action endpoints instead of changing the framework. This keeps the
demonstration inside the authorised application scope.

### Create

```powershell
curl -i -X POST http://127.0.0.1:8080/api/tasks `
  -H "Content-Type: application/json" `
  -d '{"title":"Write Phase 3 report","description":"Capture evidence","completed":false}'
```

Expected status: `201`. Response body contains `id`, `title` and `description`;
the response includes `content-type: application/json; charset=utf-8` and
`X-Task-Id`.

### List with query parameters

```powershell
curl -i "http://127.0.0.1:8080/api/tasks?status=open&limit=5"
```

`status` accepts `all`, `open` or `done`; `limit` accepts an integer from 1 to
100. The response includes `X-Status-Filter`, proving the query parameter
reached the handler. Invalid values return `400` with a JSON `error` body.

### Retrieve with a route parameter

```powershell
curl -i http://127.0.0.1:8080/api/tasks/1
```

A missing task returns `404` with `{"error":"no such task"}`. A successful
response includes `X-Task-Id`.

### Update

```powershell
curl -i -X POST http://127.0.0.1:8080/api/tasks/1/update `
  -H "Content-Type: application/json" `
  -d '{"title":"Write Phase 3 report","description":"Evidence captured","completed":true}'
```

The update and its `task_events` audit row are committed in one SQL
transaction. A missing task causes a rollback and a `404` response.

### Delete

```powershell
curl -i -X POST http://127.0.0.1:8080/api/tasks/1/delete
```

The delete and its `task_events` audit row are committed in one SQL
transaction. A missing task causes a rollback and a `404` response.

## Data and error conventions

NDB returns every cell as a string, so JSON id, timestamp and `completed`
values appear as strings such as `"1"`, `"0"` and `"1"`. This matches the
existing `examples/api` behaviour and avoids mixed-type map literals.

Validation failures return `400` with a JSON `error` body. Missing records
return `404`. Unexpected handler or database failures return a generic `500`
JSON error body; raw database messages are not returned to clients.

The Phase 2 risks (DB errors inside handlers, handler path escape, cache
eviction, handler timeout/cancellation, JS/Rust backend parity) remain tracked
in the Programme B Phase 4R reports. This demonstration narrows DB-error
exposure by catching errors and returning structured responses, but it does not
close framework-wide risks or certify production readiness.

For the verified SQLite backup/restore procedure used by this workspace, see
docs/23-ndb-backup-restore.md (SQLite-only evidence).

