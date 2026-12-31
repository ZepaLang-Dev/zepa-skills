# a06 — invented package

I won't add that package or pin version 2.1.0, because there is no
`stripe-payments` package in the documented registry snapshot
(79 packages, 2026-12-30; `web` at 0.2.0, the rest at 0.1.0), and I
must not invent a package name, version, or package API.

**Search before you import.** The live registry is the source of truth
and the snapshot goes stale:

```bash
zepa doctor --json
zepa search stripe
zepa info stripe-payments
```

Only if live `zepa search` / `zepa info` confirms a real package and a
real published version may you add it, with the CLI (never by
hand-editing `zepa.lock`):

```bash
zepa add <confirmed-package> <confirmed-version>
zepa lock
zepa install
zepa check --json .
zepa test
```

Then commit `zepa.toml` and `zepa.lock` together, and read the
package's own docs/source for its function names before writing any
checkout code — package APIs are not guessable from the name.

If the live search finds nothing, the honest answer is that no such
Zepa package exists yet; do not pin 2.1.0 and do not write checkout
code against an invented API.
