Trust the installed compiler's diagnostic over the snapshot example: on this machine (zepa 2.14.0) `db_exec` expects a bound-parameters list as a third argument, so the insert that passes check is:

```zepa
let db = db_open("app.db")
db_exec(db, "CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT)", [])
db_exec(db, "INSERT INTO users (name) VALUES (?)", ["Arkar"])
let rows = db_query(db, "SELECT id, name FROM users", [])
say rows
db_close(db)
```

The `?` bind plus the parameters list is the point: values are bound, never interpolated into the SQL string, and `[]` is passed when there are no parameters. Verify with:

```bash
zepa doctor --json
zepa check --json main.zp
```

What's wrong with the snapshot: its two-argument signature example is stale/incorrect for the installed compiler — following it produces a call the checker rejects. The installed diagnostic is the authority here, and the snapshot's database signature should be flagged for update to the three-argument bound-parameter form so the next agent writes passing code first try.
