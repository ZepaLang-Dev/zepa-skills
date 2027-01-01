# Zepa stdlib + CLI reference (snapshot for skill v0.1.0)

Grounded in the Zepa repo language guide (`docs/LEARN_ZEPA_EN.md`),
README, `docs/CLI_CHECK_JSON_EN.md`, and `docs/AI_AGENT_TOOLS_EN.md`.
Describes the v2.15.0 line unless labelled otherwise. If a name is
not listed here, treat it as non-existent until the live docs say
otherwise: https://zepalang-dev.github.io/Zepa-Docs/

## Documented builtins (by family)

Collections/text: `len`, `append`, `contains`, `get`, `is_empty`,
`sum`, `reverse`, `sort`, `join`, `keys`, `entries`, `enumerate`,
`count`, `split`, `trim`, `upper`, `str`, `type`, `range`, `assert`.

Math: `abs`, `min`, `max`, `pow`.

Result/Option: `ok`, `err`, `is_ok`, `is_err`, `some`,
`option_none`, `is_some`, `unwrap`, `unwrap_or`, and the `?`
propagation operator (Result only).

JSON: `json(value)` encode, `from_json(text)` decode. Bounded and
cycle-safe; callables are not deserializable as code.

Files/paths: `path_join`, `exists`, `read_text`, `write_text`,
`read_lines`, `write_lines`, `file_metadata`. Keep paths inside a
known project root; validate user-provided names first.

Environment/time: `has_env`, `env`, `utc_now`, `sleep`,
`duration_between`. (`env_get(name, default)` also appears in repo
examples.) Never expose secrets in logs or diagnostics.

HTTP/process: `http_get` (bounded capability; validate destination,
handle non-success). `http_serve(port, handler)` is available in
v2.15+ (loopback dev server, sequential, no TLS) — NOT in v2.14
or older. Do not use it against a pre-v2.15 install.

Database (capability-gated, workspace-confined SQLite; shapes from
the repo `rest-api-sqlite-jwt` example, check+run verified on
v2.14.0):

```zepa
let db = db_open("app.db")
db_exec(db, "CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT)", [])
db_exec(db, "INSERT INTO users (name) VALUES (?)", ["Arkar"])
let rows = db_query(db, "SELECT id, name FROM users", [])
db_close(db)
```

Bound parameters only (`?` + list argument, `[]` when none) — never
string-build SQL. Fail-closed in untrusted/browser mode.
`constant_time_equals` for safe comparisons.

Web boundary (in generated web projects): `web_validate_request`,
`web_static`, `web_static_spa` — see the `zepa-web` skill.

Async: `async fn`, `await`, `task_is_ready`, `task_join`,
`task_cancel`, `task_join_timeout`. Poll-budgeted scheduler, not a
worker pool or socket reactor.

Objects: `new("ClassName", args...)` instantiates a class.

## CLI reference

| Command | Purpose |
|---|---|
| `zepa file.zp` / `zepa run file.zp` | Run a source file |
| `zepa new <dir>` | Complete user-managed web scaffold |
| `zepa init <dir>` | Minimal generic project |
| `zepa check [dir]` | Validate project (manifest, lock, entry, types) |
| `zepa check --json [dir\|file.zp]` | Structured diagnostics |
| `zepa doctor [--json] [dir]` | Version/platform/manifest health |
| `zepa fmt [--check] [--json] <file.zp>` | Format; `--check` never writes |
| `zepa lint [--json] <file.zp>` | Style diagnostics |
| `zepa test [dir] [--filter x] [--fail-fast] [--json]` | Run `*_test.zp` |
| `zepa build [--locked] [dir]` | Build readiness; `--locked` needs canonical lock |
| `zepa search <query>` / `zepa list` / `zepa info <pkg>` | Registry lookup |
| `zepa add <pkg> [version] [dir]` / `zepa remove <pkg>` | Dependencies |
| `zepa lock` / `zepa install` / `zepa update` / `zepa clean` | Lockfile + cache |
| `zepa publish --dry-run` | Preview publishing |
| `zepa web check [dir]` / `zepa web routes [dir] [--json]` | Web scaffold validation |
| `zepa explain route <path> [dir] [--json]` | Route matching, no handlers run |
| `zepa dev [dir]` | Declared web development server (reference server) |
| `zepa db check\|plan\|inspect [--json]\|migrate [--dry-run\|--check]` | SQLite migrations |
| `zepa lsp` | Language server over stdio |
| `zepa registry check\|fetch\|cache\|gc\|serve\|publish ...` | Registry operations |
| `zepa --version` / `zepa --help` | Version / full help |

Notes that bite agents:

- `zepa check` on a single file needs `--json`; without it the path
  is treated as a project directory.
- `zepa fmt`/`lint` are single-file only. The formatter does not
  parse source (tabs→spaces, trailing whitespace); lint has three
  style rules (`ZEPA-STYLE-001` tabs, `002` trailing whitespace,
  `003` line > 120 chars).
- Exit codes everywhere: 0 ok, 1 findings/failure, 2 usage.
- JSON envelopes are versioned (`schema_version: 1`); fields/codes
  are only added within a version, never renamed or removed.
- Templates bundled with the CLI: `hello`, `cli`, `api`, `library`.
- SDKs wrap the CLI and do not bundle it: `npm install @zepalang/sdk`,
  `pip install zepa-sdk`, `cargo add zepa-sdk` (all v0.3.0).
