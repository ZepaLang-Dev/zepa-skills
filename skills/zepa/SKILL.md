---
name: zepa
description: Write, edit, or explain Zepa (.zp) code. Use whenever a task touches .zp files, zepa.toml projects, or the zepa CLI — new programs, features, refactors, or "how do I do X in Zepa" questions.
license: MIT
compatibility: Requires the zepa CLI on PATH (v2.15.0 is Latest, Linux + Windows + macOS binaries). Check with zepa doctor --json.
metadata:
  zepa-version: "2.15.0"
  skill-version: "0.1.0"
---

# Zepa — core language

Zepa (formerly Zap; files still use `.zp`, legacy `zap.toml`/`ZAP_*`
names still readable) is a readable language with a standalone native
CLI. No Python/Node/Rust runtime is needed to run Zepa programs.
Docs: https://zepalang-dev.github.io/Zepa-Docs/ (EN + MM, 23 lessons).

**Platforms:** Zepa CLI v2.15.0 ships Linux, Windows and macOS binaries (zepa-mcp also has macOS builds). Binaries are unsigned.

## Anti-hallucination rules (non-negotiable)

1. Run `zepa doctor --json` first. Know the installed version before
   writing code. If `zepa` is not on PATH, say so — do not pretend
   code was verified.
2. Only use syntax, builtins, and CLI flags documented in this skill
   or its `references/`. Zepa is NOT Python, JS, Go, or Rust: never
   import their syntax (`def`, `const`, `println!`, semicolons,
   braces for blocks) or invent a builtin that "should" exist.
3. After every edit: `zepa check --json <file.zp or dir>` and
   `zepa fmt --check <file.zp>`. Fix until `ok:true`. Never claim
   code works without a green check.
4. Version-gated features must be labelled. In particular
   `http_serve` is **available in v2.15** (loopback dev server,
   sequential, no TLS) — it is NOT in v2.14 or older, so do not
   write serving code for a pre-v2.15 install.
5. If something is not documented here, say it is unknown and check
   the docs/registry instead of guessing an API.

## Quick start

```bash
zepa new my_app        # complete user-managed project scaffold
cd my_app
zepa run main.zp       # or: zepa main.zp
zepa check --json .    # structured diagnostics
zepa fmt main.zp
zepa test
```

A project has `zepa.toml` + `zepa.lock` + `main.zp`. Minimal manifest:

```toml
[package]
name = "hello-app"
version = "0.1.0"
main = "main.zp"
```

## Language essentials

- Comments start with `#`. No semicolons. Blocks open with `:` and
  are delimited by indentation (4 spaces). Do not mix indent styles.
- Output is `say value`. `let` binds a new name; plain `=` reassigns.
- Types: `text`, `number`, `bool`, `list<T>`, `map<K, V>`, `none`,
  `result<T>`, `option<T>`. Annotations are checked, never coerced:
  `let port: number = "8080"` is an error.
- Operators: `+ - * / %` (`+` also joins text), `== != < <= > >=`,
  `and or not` (short-circuit), `[]` indexing, `.` member access.
- Control flow: `if/elif/else`, `for x in list`, `for n in range(3)`,
  `while`, `break`, `continue`. Loops are bounded by the runtime.
- Functions: `fn name(a: number) -> number:` … `return`. Defaults and
  named arguments exist. No explicit return means `none`. Functions
  are first-class values; nested functions capture enclosing bindings.
- Classes: `class User:` with `fn init(self, ...)`, methods take
  `self`, inheritance is `class Dog extends Animal:`, instantiation
  is `new("User", "Zepa")` (string class name — this is real Zepa,
  not a typo). No complete user-defined trait system yet.
- Modules: `module app.core`, `export fn ...`,
  `import app.core as core`, or path import `import "modules/math"`.
  Only exported symbols are public. Circular imports are rejected.
- Errors: prefer `result<T>` (`ok(v)`, `err(e)`, `is_ok`, `is_err`,
  `unwrap_or`, `?` propagation) and `option<T>` (`some(v)`,
  `option_none()`, `is_some`). `unwrap` only when failure is fatal.
  Annotation trap (verified v2.14): a function returning both
  `ok(number)` and `err("text")` must NOT be annotated
  `-> result<number>` — the checker infers `err("...")` as
  `result<text>` and rejects it (`ZEPA-TYPE-001`). Leave the return
  annotation off such functions; the checker infers it.
- JSON is explicit: `json(value)` encodes, `from_json(text)` decodes.
- Async: `async fn`, `await`, `task_is_ready`, `task_join_timeout`.
  The scheduler is poll-budgeted — not a production worker pool.

Verified examples (copied from the Zepa repo `examples/`):

```zepa
# Basic Zepa program
let name = "Zepa"
say "Hello, " + name

for item in ["web", "ai", "iot"]:
    say item
```

```zepa
# Collections example
let numbers = [1, 2, 3, 4, 5]
let doubled = []
for n in numbers:
    doubled = append(doubled, n * 2)
say doubled

let scores = {"alice": 90, "bob": 85}
say scores["alice"]
```

```zepa
fn greet(name: text = "World", punctuation: text = "!"):
    return "Hello, " + name + punctuation

say greet()
say greet("Zepa", ".")
```

```zepa
# Testing example
fn add(a: number, b: number) -> number:
    return a + b

fn test_add():
    assert(add(2, 3) == 5, "2 + 3 should equal 5")
    say "All tests passed!"

test_add()
```

Complete small program (from the language guide; return annotation
omitted because the checker infers the map literal as `any`):

```zepa
fn describe(name: text, score: number):
    return {
        "name": name,
        "score": score,
        "passed": score >= 50
    }

let students = [
    describe("Aye", 80),
    describe("Min", 45)
]

let report = {
    "language": "Zepa",
    "students": students,
    "count": len(students)
}

assert(report["count"] == 2, "student count is wrong")
say json(report)
```

## Builtins you may use

Only these families are documented; see
`references/stdlib-and-cli.md` for the list. Highlights:
`say`, `str`, `len`, `append`, `keys`, `contains`, `get`, `sum`,
`sort`, `join`, `split`, `trim`, `upper`, `abs`, `min`, `max`, `pow`,
`range`, `assert`, `type`, `json`, `from_json`, `read_text`,
`write_text`, `exists`, `path_join`, `env`, `has_env`, `utc_now`,
`http_get`, `http_serve` (v2.15+), and capability-gated SQLite `db_open/db_exec/db_query/
db_close` plus `constant_time_equals`. If a builtin is not in the
reference, do not use it.

## CLI essentials

`zepa new|init|run|check|build [--locked]|test|fmt|lint|doctor|
search|list|info|add|remove|clean|lock|install|update|dev|lsp|
--version|--help`. Machine-readable: `check/doctor/fmt/lint/test`
accept `--json` (versioned envelope, `schema_version: 1`).
Exit codes: 0 ok, 1 findings/failure, 2 usage error.
Full table in `references/stdlib-and-cli.md`.

## Honest limits (state them when relevant)

- v2.15.0 Latest ships Linux, Windows and macOS binaries (unsigned).
- `http_serve` is available in v2.15+ as a loopback dev server
  (sequential, no TLS) — not a production server, and not in
  v2.14 or older.
- `self_hosted=false`: the Rust native CLI owns complete semantics.
- Registry index signing is pending; checksum verification works.
- No complete traits, no production async I/O reactor, no
  provider-neutral migrations. SQLite is the database that runs.

## Workflow for any coding task

1. `zepa doctor --json` — version + project health.
2. Read the existing `.zp` files and `zepa.toml` before editing.
3. Write the smallest change, documented APIs only.
4. `zepa check --json .` → fix diagnostics (see the `zepa-debug`
   skill for the loop) → `zepa fmt <file>` → `zepa test`.
5. Report what the checker/test actually said. No green check,
   no "done".
