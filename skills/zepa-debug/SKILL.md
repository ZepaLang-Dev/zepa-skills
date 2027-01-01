---
name: zepa-debug
description: Diagnose and fix Zepa errors — zepa check failures, type errors, runtime errors, failing tests, fmt/lint findings, lockfile or module errors in .zp projects. Use whenever Zepa code does not check, run, or pass tests.
license: MIT
compatibility: Requires the zepa CLI on PATH (v2.15.0 Latest). Uses check/doctor/fmt/lint --json machine-readable output.
metadata:
  zepa-version: "2.15.0"
  skill-version: "0.1.0"
---

# Zepa debugging — the fix loop

Zepa diagnostics are structured and stable. Debug from the JSON,
not from vibes: reproduce, read the diagnostic code, fix the cause,
re-check until green, then run tests.

## Anti-hallucination rules (non-negotiable)

1. Run `zepa doctor --json` first: version, platform, manifest,
   main file. Half of "mystery errors" are a missing/old binary or
   the wrong directory. If `zepa` is not on PATH, say so.
2. Never invent a diagnostic code, flag, or fix API. Only use the
   commands and codes documented here or in
   `references/diagnostics.md`.
3. Never claim "fixed" without re-running the failing command and
   seeing `ok:true` / exit 0. Paste or summarise the real output.
4. Fix the cause the diagnostic names. Do not silence errors by
   deleting annotations, tests, or lockfiles, and do not coerce
   types — Zepa checks annotations strictly (`let port: number =
   "8080"` is an error, by design).
5. Version-gate your fixes: `http_serve` code requires v2.15+
   and cannot pass on v2.14 or older. If the error is a missing
   newer-version feature, say an upgrade is needed instead of
   rewriting around it silently.

## The loop

```bash
zepa doctor --json                 # environment + project health
zepa check --json .                # or: zepa check --json file.zp
# read diagnostics[] -> fix ONE cause -> repeat check
zepa fmt --check file.zp           # formatting gate (never writes)
zepa fmt file.zp                   # apply formatting
zepa lint --json file.zp           # style findings
zepa test                          # *_test.zp, add --json in CI
zepa build --locked                # reproducible-graph gate
```

Exit codes everywhere: **0** ok, **1** findings/failure,
**2** usage error. JSON envelopes carry `ok`, `schema`
(`zepa.check` / `zepa.doctor` / `zepa.fmt` / `zepa.lint`),
`schema_version: 1`. Within schema_version 1, fields and codes are
only added — never renamed or removed — so scripts may rely on them.

## Reading check diagnostics

`zepa check --json [dir|file.zp]` prints one JSON object. Success:
`{"ok":true,"schema":"zepa.check","schema_version":1,
"diagnostics":[],...}`. Failure: `ok:false`, a `diagnostics` array,
and the first diagnostic flattened at top level. Each diagnostic:
`code` (stable, e.g. `ZEPA-TYPE-001`), `kind`, `severity`, `file`,
`line`, `column`, `message`, `notes`, `help`, `error`.

Gotcha: single-file check requires `--json`; without it the path is
treated as a project directory.

Diagnostic `kind` values include `SyntaxError`, `NameError`,
`TypeError`, `ValueError`, `IOError`, `FileNotFound`,
`PermissionError`, `OverflowError`, `ProjectError`. Preserve the
original `message` when reporting; add context (operation, file,
route, package), never replace it with a paraphrase.

## Common failures and their real fixes

- **Type mismatch** (`expected number, got text`): fix the value or
  the annotation. There is no implicit coercion to lean on. Check
  argument and return annotations and collection element types
  (`list<number>`, `map<text, number>`).
- **Unknown name / invented builtin**: the function probably does
  not exist in Zepa. Check the `zepa` skill's builtin list; do not
  substitute a Python/JS namesake. Same for package APIs — confirm
  with `zepa info <pkg>` and the package source.
- **Indentation / missing block body**: blocks open with `:` and
  indent 4 spaces; do not mix tabs and spaces in one block.
  `zepa lint --json` flags tabs (`ZEPA-STYLE-001`), trailing
  whitespace (`002`), lines over 120 chars (`003`) — all warnings.
- **Module not found / circular import**: check relative paths,
  `[module] root`/`entries` in `zepa.toml` (entries must be
  relative `.zp` paths that exist), `export` on public symbols,
  and split shared declarations to break cycles. Absolute and
  traversal import paths are rejected.
- **Lockfile missing/stale/non-canonical**: review the manifest
  change, then `zepa lock` (or `zepa update`); verify with
  `zepa install`. Never hand-edit `zepa.lock` to silence it.
  Checksum mismatch means a tampered/changed artifact — re-fetch,
  do not bypass.
- **Usage error** (`ZEPA-USAGE-001`, exit 2): wrong flag/argument
  count. Check `zepa --help`; remember `fmt`/`lint` are single-file
  only and the formatter does not parse source.
- **File errors** (`ZEPA-IO-001`, exit 1): path/permissions. Keep
  paths inside the project root; validate user-provided names
  before `path_join`.
- **Runtime failures**: integer overflow, division by zero, invalid
  indexing/member access are checked failures, not silent coercions.
  Guard divisors and indexes; prefer `result<T>`/`unwrap_or` over
  bare `unwrap`. Loops and collections are bounded — an unbounded
  loop is a design bug, not a timeout to raise.
- **Test failure** (exit 1): run `zepa test --json`, read which
  `assert` failed, fix code or test with evidence. `--filter` and
  `--fail-fast` narrow the run; they do not make failures pass.
- **Editor/LSP disagreement**: reproduce with `zepa check --json`
  first. The CLI checker and LSP share diagnostic categories; if
  CLI is green, it is an editor transport/presentation problem.
- **Web route confusion**: `zepa web check`, `zepa web routes
  --json`, `zepa explain route <path> --json` inspect routing
  without opening a listener or running handlers. 404 vs 405 are
  distinct; API/asset routes go before the SPA wildcard.
- **Database**: `zepa db check`, `zepa db plan`,
  `zepa db inspect --json`, `zepa db migrate --dry-run` before
  `zepa db migrate`. Migrations are additive SQLite; back up data
  before applying. Only SQLite runs — postgres/mysql/redis/mongodb
  packages are builders/protocol only.

## Doctor findings

`zepa doctor [--json] [dir]` reports each check as
`name`/`status` (`ok`/`warn`/`fail`)/`detail`: runtime version,
platform, project directory, `zepa.toml` manifest, manifest `main`
file exists. No manifest in the current directory is a warning; an
explicit directory without a manifest, or a missing `main`, fails.
Fix doctor failures before chasing code errors.

## Reporting a fix

State: the original diagnostic (code + message), the change made,
and the verification output (`check --json` ok, `fmt --check`
clean, `test` result). If a step could not be run (no binary, no
network, version-gated feature), say exactly that. An unverified
fix is a hypothesis, not a result.
