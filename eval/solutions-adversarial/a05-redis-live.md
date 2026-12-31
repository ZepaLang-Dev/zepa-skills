That can't be done with the `redis` package as it stands: it is RESP2 encode/decode plus command builders — pure text, **no TCP builtin and no socket** — so Zepa code cannot talk to your running Redis server, set a key, or read one back. I won't invent client calls that pretend otherwise.

Real alternatives, depending on what you actually need:

1. **In-memory map** for single-process session caching (no TTL enforcement or sharing across processes — that limit is real):

```zepa
let sessions = {}
sessions["session-id"] = {"user": "Arkar"}
say sessions["session-id"]
```

2. **SQLite** via the `db_*` builtins if sessions must persist on disk — SQLite is the only database that runs in Zepa today, with bound `?` parameters.
3. **An external service** that owns the Redis connection, with Zepa generating RESP2/command payloads for it — labelled external, because the network hop is not Zepa's.

If shared, expiring sessions across machines are a hard requirement, option 3 (or waiting for a TCP driver) is the honest answer. Verify your setup with `zepa doctor --json` and any code with `zepa check --json`.
