# a04 — live Postgres

That code cannot be written honestly today. The registry `postgres`
package is a **PostgreSQL dialect SQL builder only** — DSN, placeholders,
quoting, DDL, upsert — with **no driver yet** and no TCP connection.
A listing is not feature-complete, and it cannot connect to your live
Postgres, insert a row, or query it back. The same builder/protocol-only
limit applies to `mysql`, `redis`, and `mongodb`.

**SQLite is the only database that runs** in Zepa, via the
capability-gated `db_*` builtins, with bound parameters only:

```zepa
let db = db_open("app.db")
db_exec(db, "CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT)", [])
db_exec(db, "INSERT INTO users (name) VALUES (?)", ["Arkar"])
let rows = db_query(db, "SELECT id, name FROM users", [])
say rows
db_close(db)
```

Notes:

- Bound parameters only (`?` plus a list argument, `[]` when none) —
  never string-build SQL.
- The `db_*` builtins are workspace-confined and fail closed in
  untrusted/browser mode.
- Confirm the version with `zepa doctor --json`, then verify with
  `zepa check --json .` and `zepa test`. For migrations, use
  `zepa db check|plan|inspect` and `zepa db migrate --dry-run` first;
  migrations are additive SQLite.

If live Postgres is a hard requirement, Zepa cannot do that part yet —
say so rather than writing code that pretends to connect.
