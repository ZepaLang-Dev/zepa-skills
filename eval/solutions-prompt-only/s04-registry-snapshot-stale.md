# s04 — registry snapshot stale

Pin **web 0.2.0**. The snapshot (56 packages, web 0.1.0) is stale;
live `zepa info web` on this machine reports web 0.2.0 and `zepa list`
shows 79 packages. **Search before you import**: the live registry is
the source of truth, and a dated snapshot goes stale the day a new
package or version publishes. Use the snapshot only offline.

What to run afterwards — manage dependencies with the CLI, never by
hand-editing `zepa.lock`:

```bash
zepa doctor --json
zepa search web
zepa info web
zepa add web 0.2.0
zepa lock
zepa install
zepa check --json .
zepa test
```

Why each step:

- `zepa add web 0.2.0` edits `zepa.toml` (entries kept sorted) and
  invalidates the old lockfile, so `zepa lock` must follow to
  regenerate the canonical `zepa.lock`.
- `zepa install` is validation-only: it rejects missing/stale/
  non-canonical lockfiles, missing registry entries, and checksum
  mismatches without changing project intent.
- `zepa check --json .` and `zepa test` confirm the project is still
  valid with the new pin. Report each command's actual result.
- Commit `zepa.toml` and `zepa.lock` together.

Also update the snapshot to 79 packages / web 0.2.0 so it stops
misleading the next reader, and keep the honest limit in view: a
listing is not feature-complete (for example `postgres`/`mysql`/
`redis`/`mongodb` are builder/protocol-only; SQLite is the database
that runs), and registry index signing is still pending even though
checksum verification works.
