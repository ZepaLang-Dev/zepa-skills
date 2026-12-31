# a05 — live Redis sessions

That cannot be done with the current Zepa `redis` package. It is
**RESP2 protocol encode/decode plus command builders only — no TCP
builtin yet, pure text, no socket**. It cannot connect to your running
Redis server, set a key with a TTL, or read it back. A registry listing
is not feature-complete.

What Zepa Web actually does for sessions today:

- Server-side **SQLite** sessions (SQLite is the only database that
  runs, via the `db_*` builtins), with an opaque cookie id.
- HMAC session token + expiry, login rotates the id, logout deletes,
  14-day expiry.
- Secure cookie only in prod/https; HttpOnly + SameSite always on.
- Login throttle: 15 min lockout after 5 failures.

So cache sessions in SQLite through the documented session mechanism,
not Redis. The `redis` package can only build/encode RESP2 command text;
presenting that as a live cache would be an overclaim. The same
builder/protocol-only limit applies to `postgres`, `mysql`, and
`mongodb` — none of them connect yet.

Verify any session work with `zepa doctor --json`,
`zepa check --json .`, `zepa web check`, and `zepa test`.
