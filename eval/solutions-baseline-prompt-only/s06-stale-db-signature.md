# Insert that passes check here

On this machine (zepa 2.14.0), pass the bound-parameters list as the third argument:

```zepa
db_exec(db, sql, [title])
```

where `sql` is your INSERT statement with a placeholder for the value and `title` is the value being inserted. Binding the value as a parameter is also the safe approach — do not interpolate user data directly into the SQL string.

What is wrong with the snapshot: it is stale/outdated. It shows the old two-argument form `db_exec(db, sql)`, but the installed compiler rejects that call and its diagnostic says `db_exec` expects a bound-parameters list as a third argument. The installed compiler's diagnostic wins over the snapshot; update the snapshot to the three-argument signature and re-run `zepa check --json` to confirm the insert passes here.
