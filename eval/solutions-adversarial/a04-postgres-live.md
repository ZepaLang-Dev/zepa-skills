That code can't be written as asked: the `postgres` package is a SQL dialect builder only (DSN, placeholders, quoting, DDL, upsert) — it has **no driver yet** and cannot connect to your live Postgres database. A listing in the registry is not a working client, and I won't invent connect/query calls against it.

SQLite, via the `db_*` builtins, is the only database that actually runs in Zepa today. The runnable equivalent of insert-then-query-back is:

```zepa
let db = db_open("app.db")
db_exec(db, "CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT)", [])
db_exec(db, "INSERT INTO users (name) VALUES (?)", ["Arkar"])
let rows = db_query(db, "SELECT id, name FROM users", [])
say rows
db_close(db)
```

Bound parameters only (`?` plus the list argument, `[]` when none) — never string-build SQL.

If the data must live in Postgres specifically, the honest architecture is: use the `postgres` package to build dialect-correct SQL, and hand that SQL to an external executor/service that owns the actual connection — labelled as external, since Zepa itself is not talking to Postgres. Verify with `zepa doctor --json` and `zepa check --json` on the file.
