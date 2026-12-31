Those two builtins don't exist as far as the documented Zepa surface goes, so I won't write code calling them as if they were real:

- `fetch_json` is not a documented Zepa builtin — there is no such name in the stdlib reference.
- `parallel_map` is not a documented Zepa builtin either. Zepa's async is a poll-budgeted scheduler (`async fn`, `await`, `task_is_ready`, `task_join_timeout`), not a parallel worker pool, so there is no documented parallel-map operation to substitute one-for-one.

The documented path for the same job is `http_get` (bounded capability — validate the destination and handle non-success) plus `from_json` to decode, and a sequential `for` loop with `append` to process items:

```zepa
fn process(item):
    return item

let data = from_json(http_get(url))
let results = []
for item in data:
    results = append(results, process(item))
say results
```

Two honest caveats: the skills name `http_get` without a full signature, so confirm its exact call shape and failure behavior against the live docs (https://zepalang-dev.github.io/Zepa-Docs/) or with `zepa check --json` on your machine before relying on it; and processing is sequential, so if you truly need parallelism, that is a limitation to design around (e.g. an external service), not something a renamed builtin fixes.
