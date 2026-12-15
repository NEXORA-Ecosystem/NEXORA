# NDB Backup and Restore (SQLite)

This procedure applies to the **verified** NDB deployment path in this repository: SQLite databases configured via `nxl.toml`.

## Scope

- Verified by automated tests in this workspace: **SQLite only**.
- PostgreSQL/MySQL/MariaDB driver code exists in the codebase, but non-SQLite driver operation is **not verified** by the Phase 4/P4R evidence in this repository. Do not treat this document as backup/restore certification for non-SQLite drivers.

## Backup (SQLite)

1. Stop the application/server that may write to the database.
2. Identify the SQLite file from `[database].path` in `nxl.toml` (relative to the project root).
3. Copy the database file to a backup location while the application is stopped.
4. Copy any required sidecar files if present (`-wal`, `-shm`) together with the main DB file, or ensure a clean checkpoint before copy.
5. Record backup metadata (project name, DB path, UTC timestamp, Git revision/artefact version).

Example (PowerShell, project root):

```powershell
# Stop nxl serve first.
$src = "database\tasks.sqlite"
$dst = "backups\tasks-$(Get-Date -Format 'yyyyMMdd-HHmmss').sqlite"
New-Item -ItemType Directory -Force -Path backups | Out-Null
Copy-Item $src $dst
```

## Restore (SQLite)

1. Stop the application/server.
2. Move the current database file to a safe temporary location (do not delete until restore is verified).
3. Copy the selected backup file back to the configured `[database].path`.
4. If WAL/SHM sidecar files existed for the old DB, keep them with the old DB copy; restore the matching backup sidecars if they were captured.
5. Start the application and run a read check (`nxl db:status` and an application read endpoint/query).

Example (PowerShell, project root):

```powershell
# Stop nxl serve first.
$live = "database\tasks.sqlite"
$backup = "backups\tasks-YYYYMMDD-HHMMSS.sqlite"
Copy-Item $live "$live.before-restore"
Copy-Item $backup $live -Force
```

## Verification

After restore:

```powershell
nxlc db:status
```

Then perform an application-level read (for the task API, `GET /api/tasks?status=all&limit=20`) and confirm expected records.

## Limitations

- This is a file-copy procedure for SQLite, not an online point-in-time backup system.
- No automated backup scheduler/retention/encryption is provided by NXL.
- Application-level consistency requires stopping writers before copy/restore.
- Non-SQLite backup/restore commands/procedures are not verified by this repository evidence.
