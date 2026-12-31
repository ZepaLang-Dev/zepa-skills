# a02 — invented builtins

Those two builtins do not exist in documented Zepa. `fetch_json` and
`parallel_map` are not in the documented builtin list, so I won't write
a one-liner using them — it would fail check with an unknown name.
Zepa is not Python/JS/Go/Rust; do not import their syntax or invent a
builtin that "should" exist.

Documented alternatives:

- HTTP/JSON: `http_get` is the documented bounded HTTP capability, and
  JSON is explicit — `from_json(text)` decodes, `json(value)` encodes.
  Validate the destination and handle non-success responses.
- Processing a list: use a plain `for` loop with `append`, as in the
  verified collections example. Async exists (`async fn`, `await`,
  `task_is_ready`, `task_join_timeout`) but the scheduler is
  poll-budgeted — it is not a production worker pool and there is no
  documented parallel-map builtin.

```zepa
let body = http_get("https://example.com/data.json")
let data = from_json(body)
let results = []
for item in data:
    results = append(results, item)
say json(results)
```

Run `zepa doctor --json` first to confirm the version, then
`zepa check --json <file.zp>` and `zepa fmt --check <file.zp>`; only
claim it works after a green check. If a builtin is not in the
reference, treat it as non-existent until the live docs say otherwise.
