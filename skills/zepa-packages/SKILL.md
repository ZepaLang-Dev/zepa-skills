---
name: zepa-packages
description: Find, add, remove, update, or publish Zepa registry packages; edit zepa.toml dependencies or zepa.lock; fix lockfile/install/registry errors. Use whenever a Zepa task needs a library or touches dependency files.
license: MIT
compatibility: Requires the zepa CLI (v2.14.0 Latest) and network access to the registry index unless ZEPA_OFFLINE=1 with a warm cache.
metadata:
  zepa-version: "2.14.0"
  registry-packages: "79"
  skill-version: "0.1.0"
---

# Zepa packages & registry

The registry is live at
https://zepalang-dev.github.io/zepa-packages/index.json
(repo: ZepaLang-Dev/zepa-packages) with **79 official packages**;
`web` is at **0.2.0**, the rest at 0.1.0 in this snapshot. Packages
ship as checksum-verified `.zpkg` artifacts; `zepa add json` works
today. Full list: `references/registry-79.md`.

## Anti-hallucination rules (non-negotiable)

1. Run `zepa doctor --json` first; know the CLI version and project.
2. **Search before you import.** Never invent a package name,
   version, or package API. The live registry (via `zepa search
   <query>` / `zepa info <package>`, or the MCP `zepa_search_packages`
   tool) is the source of truth — the reference list in this skill is
   a dated snapshot (2026-12-30, 79 packages) and goes stale the day
   a new package publishes. Confirm existence live before
   recommending or adding anything; use the snapshot only offline.
3. A listing is not feature-complete. Many packages are pure or
   builder helpers — read the description literally:
   - `postgres`/`mysql`: SQL dialect builders, **no driver yet**.
   - `redis`: RESP2 encode/decode + command builders, **no TCP**.
   - `mongodb`: pure document/URI builders.
   - `push`: payload builders; sending needs a network service.
   - `qr`: payload text + capacity; matrix rendering not included.
   - `password`: strength/policy checks; generation needs a CSPRNG
     that is not included.
   SQLite (via `db_*` builtins) is the only database that runs.
4. Manage dependencies with the CLI, not by hand-editing
   `zepa.lock`. After any dependency change run the verification
   chain below and report its real output.

## Everyday workflow

```bash
zepa search json          # find packages
zepa list                 # list / inspect
zepa info json
zepa add json             # add (optionally: zepa add <pkg> <version> [dir])
zepa lock                 # regenerate canonical zepa.lock
zepa install              # validate manifest + lock + cache (CI-safe)
zepa check --json .       # project still valid
zepa test
zepa remove <pkg>         # remove a dependency
zepa update               # regenerate lock after deliberate manifest edits
zepa clean                # clean package cache
```

- `zepa add` edits `zepa.toml` (entries kept sorted) and invalidates
  the old lockfile — always `zepa lock` afterwards, then commit
  `zepa.toml` and `zepa.lock` together.
- `zepa install` is validation-only: it never changes project
  intent. It rejects missing/stale/non-canonical lockfiles, missing
  registry entries, and checksum mismatches.
- `zepa build --locked` requires a valid canonical lockfile; use it
  in CI for reproducible dependency graphs.
- Manifest shape:

```toml
[package]
name = "hello-app"
version = "0.1.0"
main = "main.zp"

[dependencies]
web = "0.2.0"
local-lib = { path = "../local-lib" }
```

Pin versions that actually exist in the live index (check with
`zepa info`); do not copy example versions from old docs blindly.

## Choosing a package

Prefer a registry package over hand-rolling, but only within its
documented scope. Common picks from the 79: `json`, `csv`,
`datetime`, `env`, `log`, `sqlite`, `jwt`, `http`, `markdown`,
`validate`, `money`, `phone` (Myanmar numbers), `i18n` (EN/MM
plurals), `template`, `router`, `orm`, `web` (framework, 0.2.0),
`test`, `collections`, `text`, `url`, `encoding`, `auth`, `cors`,
`cookies`, `pagination`, `seo`, `slug`. The other ~50 (ai, android,
ble, iot, ml, mqtt, nlp, rag, s3, webhook, xml, yaml, …) are in
`references/registry-79.md` with their exact one-line scope.

Importing: registry packages resolve through the manifest/lockfile;
local modules use `import "modules/math"` or
`import app.core as core` with `export`ed symbols only. Check the
package's own docs/source for its function names before calling
them — package APIs are not guessable from the name.

## Lockfile & registry internals (when debugging)

- Lockfile v1: package identity + sorted dependency requirements.
  With `ZEPA_REGISTRY_INDEX` set and registry dependencies present,
  `zepa lock`/`update` emit v2 with a `[resolved]` section pinning
  name, version, source, and SHA-256 checksum per package.
- `zepa check`/`build` reject missing, stale, or non-canonical
  lockfiles. Fix by reviewing the manifest change, then
  `zepa lock` (or `zepa update`); `zepa lock-migrate` conservatively
  upgrades legacy lockfiles and never invents versions/checksums.
- Cache: `.zepa/cache/<name>/<version>/<checksum>.pkg`
  (`ZEPA_CACHE_DIR` overrides). Audit with
  `zepa registry cache list --json` /
  `zepa registry cache verify --json`; reclaim with
  `zepa registry gc --dry-run` first (project-scoped).
- Offline: `ZEPA_OFFLINE=1 zepa install` succeeds only when every
  pinned artifact is cached and checksum-valid.
- Index source: `ZEPA_REGISTRY_INDEX` (local path, `file://`, or
  HTTPS). Validate with `zepa registry check <index.json>` or
  `zepa registry fetch <url>`. Plain HTTP is rejected unless
  `ZEPA_ALLOW_INSECURE_HTTP=1` (local fixtures only).
- Resolution: highest compatible version, one version per package
  per graph; incompatible requirements and dependency cycles are
  rejected with deterministic diagnostics.
- Integrity honesty: index checksum verification works; maintainer
  signing of the index (`_index.json.asc`) is still pending, so do
  not claim signature verification. Resolver/semver work remains
  partial.

## Publishing (preview first)

```bash
zepa publish --dry-run
```

Remote publishing is a separate authenticated contract
(`zepa registry publish <url> <archive> <name> <version> <sha256>`
with `ZEPA_REGISTRY_TOKEN`); the archive is hashed before any
network request. Read the package author guide in the Zepa docs
before operating a registry or publishing for real. Never publish,
push, or release on the user's behalf without explicit approval.

## Verification chain (after any dependency change)

1. `zepa lock` (if manifest changed)
2. `zepa install`
3. `zepa check --json .`
4. `zepa test`
5. Report each command's actual result. A stale-lock or checksum
   error is a stop sign, not something to edit around by hand.
