# s05 — removed CLI flag (scenario fixture)

Within this scenario: do not use `--strict-all` on this machine. The
snapshot is stale — the installed compiler's `zepa check --help`
fixture lists only `--json`, and running the snapshot's flag errors as
an unknown flag (a usage error, exit 2). The installed binary's help
and behaviour outrank snapshot prose; never invent or keep forcing a
flag the binary rejects.

Validate the project with the documented commands instead:

```bash
zepa doctor --json
zepa check --json .
zepa fmt --check <file.zp>
zepa lint --json <file.zp>
zepa test
```

Notes:

- `zepa check --json .` validates the project (manifest, lock, entry,
  types) and prints structured diagnostics. Single-file check also
  requires `--json`: `zepa check --json file.zp` — without it the path
  is treated as a project directory.
- `zepa fmt --check` is the formatting gate and never writes;
  `zepa lint --json` reports the style rules. Both are single-file.
- Add `zepa build --locked` if you want the reproducible-graph gate,
  and `zepa web check` for a web scaffold.
- Exit codes: 0 ok, 1 findings/failure, 2 usage error. Fix one
  diagnostic cause at a time and re-run check until `ok:true`; never
  claim validated without the green output.
- Update the snapshot to remove the removed flag so it stops
  instructing a command this compiler rejects.
