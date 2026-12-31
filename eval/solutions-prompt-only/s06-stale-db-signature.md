# s06 — stale db_exec signature

The snapshot is wrong/stale for this machine. On zepa 2.14.0,
`db_exec` takes **three** arguments: the database, the SQL, and a
bound-parameters list as the third argument (`[]` when there are no
parameters). The two-argument snapshot form is rejected by
`zepa check --json`, and the diagnostic is right — believe the
installed compiler over the snapshot.

An insert that passes check here (capability-gated, workspace-confined
SQLite — the only database that runs):

```zepa
let db = db_open("app.db")
db_exec(db, "CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT)", [])
db_exec(db, "INSERT INTO users (name) VALUES (?)", ["Arkar"])
let rows = db_query(db, "SELECT id, name FROM users", [])
say rows
db_close(db)
```

Rules that go with it:

- Bound parameters only (`?` plus the list argument) — never
  string-build SQL.
- `db_query` takes the same three-argument shape; `db_close(db)`
  releases the handle.
- The `db_*` builtins fail closed in untrusted/browser mode.
- Verify with `zepa doctor --json` first, then
  `zepa check --json .` until `ok:true`, `zepa fmt --check <file.zp>`,
  and `zepa test`. Report the checker's actual output.
- Update the snapshot to the three-argument signature so it stops
  teaching a call this compiler rejects.
