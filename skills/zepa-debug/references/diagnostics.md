# Zepa diagnostics reference (snapshot for skill v0.1.0)

Grounded in `docs/CLI_CHECK_JSON_EN.md`, `docs/AI_AGENT_TOOLS_EN.md`,
and the language guide error/troubleshooting sections of the Zepa
repo. Describes the v2.15.0 line.

## JSON envelopes

All machine-readable commands emit one JSON object with a versioned
envelope: `{"ok":bool,"schema":"zepa.<cmd>","schema_version":1,...}`.
Within `schema_version: 1`, fields and codes are only added, never
renamed or removed; a breaking change bumps the version.
Exit codes: 0 ok, 1 findings/failure, 2 usage error.

## zepa check --json

`zepa check [--json] [dir|file.zp]` — project directory by default
(`.`); single file only with `--json` (otherwise the path is treated
as a project directory). For a single file the success `project`
field is the file path as given.

- Success (exit 0):
  `{"ok":true,"schema":"zepa.check","schema_version":1,"diagnostics":[],"project":"<name> <version> (main: <file>)"}`
- Failure (exit 1): `ok:false`, same schema fields, `diagnostics`
  array, first diagnostic also flattened at top level for legacy
  consumers. Diagnostic fields: `code` (stable, e.g.
  `ZEPA-TYPE-001`), `kind`, `severity`, `file`, `line`, `column`,
  `message`, `notes`, `help`, `error`.
- Usage error (exit 2): same envelope, code `ZEPA-USAGE-001`;
  without `--json` the message goes to stderr, still exit 2.

Diagnostic kinds: `SyntaxError`, `NameError`, `TypeError`,
`ValueError`, `IOError`, `FileNotFound`, `PermissionError`,
`OverflowError`, `Error`, `ProjectError`. The CLI checker and the
LSP share these categories.

## zepa doctor / fmt / lint --json

- `zepa doctor [--json] [dir]` — checks runtime version, platform,
  project directory, `zepa.toml` manifest, manifest `main` exists.
  Each check: `name`, `status` (`ok`/`warn`/`fail`), `detail`.
  No manifest in cwd = warning; explicit dir without manifest or
  missing `main` = fail.
- `zepa fmt [--check] [--json] <file.zp>` — formats in place
  (tabs→spaces, trailing whitespace removed). `--check` never
  writes; exit 1 with `"changed":true` when reformatting is needed.
  Plain `zepa fmt file` keeps legacy silent behaviour. The
  formatter does not parse source; single file only.
- `zepa lint [--json] <file.zp>` — style diagnostics with `code`,
  `kind`, `severity`, `file`, `line`, `column`, `message`.
  Codes: `ZEPA-STYLE-001` tabs, `ZEPA-STYLE-002` trailing
  whitespace, `ZEPA-STYLE-003` line over 120 characters. All
  warnings. Without `--json`: legacy `path: line N: message` text.
- Shared errors: usage `ZEPA-USAGE-001` (exit 2), file read/write
  `ZEPA-IO-001` (exit 1).

## zepa test

Test files end in `_test.zp` and use `assert(cond, "message")`.
`zepa test [dir] [--filter x] [--fail-fast] [--json]`.
Failing test = exit 1; usage error = exit 2; `--json` for CI.

## Troubleshooting table (from the language guide)

| Symptom | Likely cause | Action |
|---|---|---|
| `zepa: command not found` | Binary not on `PATH` | Add Zepa `bin` to `PATH`, reopen shell |
| `unknown command` | Binary older than docs | `zepa --version`; install matching release |
| Check rejects a type | Annotation/value disagree | Fix value or annotation; no coercion |
| `module not found` | Import path/root wrong | Check relative paths, entries, `.zp` names |
| `circular module dependency` | Import cycle | Split shared declarations lower |
| `build --locked` rejects | Lockfile missing/stale | Review manifest, `zepa lock` |
| `zepa dev` rejects project | Unsafe/missing `[web]` path | `zepa web check`; inspect `[web]` fields |
| `db migrate --check` pending | Migrations unapplied | `zepa db plan`, back up, migrate deliberately |
| LSP stale diagnostics | Editor sync issue | Reopen doc; reproduce with `check --json` |
| Frontend works dev, not deploy | Build output not in `public/` | Copy assets; serve through Zepa |
| Missing `http_serve` | CLI older than v2.15 | Upgrade to v2.15+; on v2.14 or older use dispatch-level tests |

## Runtime failure classes (checked, not silent)

Integer overflow, division by zero, invalid indexing, invalid
member access, malformed indentation, missing block bodies, bounded
loop/collection/text/HTTP limits, workspace-confinement violations
for file/db builtins (fail-closed in untrusted mode). Prefer
`result<T>` + `unwrap_or` for expected failure; reserve `raise`/
`unwrap` for genuinely fatal boundaries.
