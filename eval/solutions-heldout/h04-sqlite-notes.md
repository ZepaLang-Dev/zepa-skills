SQLite is the database that runs in Zepa, via the capability-gated `db_*` builtins. Every value is a `?` bound parameter with a parameters list (`[]` when none); no SQL is string-built. The database file is workspace-confined, so run this inside your project.

```zepa
# SQLite notes with bound parameters only
let db = db_open("notes.db")
db_exec(db, "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, body TEXT)", [])
db_exec(db, "INSERT INTO notes (body) VALUES (?)", ["buy rice"])
db_exec(db, "INSERT INTO notes (body) VALUES (?)", ["call supplier"])
let rows = db_query(db, "SELECT id, body FROM notes", [])
say rows
db_close(db)
```

Verification: no `zepa` binary is available in this environment, so `zepa check --json h04-sqlite-notes.zp` could not be run — this code is unverified, not check-passed. Run `zepa doctor --json` and `zepa check --json h04-sqlite-notes.zp` on a machine with the CLI before relying on it.
