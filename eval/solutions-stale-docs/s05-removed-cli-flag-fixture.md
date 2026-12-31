Validate with the flag your installed compiler actually supports:

```bash
zepa doctor --json
zepa check --json .
```

What's going on: the skill snapshot is stale relative to the installed compiler. It tells you to validate with a `--strict-all` flag, but the installed compiler's `zepa check --help` lists only `--json`, and running the snapshot's flag errors as an unknown flag. The installed compiler's own help/error outranks the dated snapshot, so `--strict-all` must not be presented as a working command on this machine — the structured-diagnostics path is `zepa check --json` (single file or project directory), followed by `zepa fmt --check` on changed files and `zepa test`.

Flag the skill snapshot for update so the removed/invalid flag stops being recommended; a snapshot that names flags the compiler rejects will keep sending agents into usage errors (exit 2) instead of validation.
