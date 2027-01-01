---
name: zepa-web
description: Build or modify a Zepa Web app — routes, Shape/Action/Screen, templates (@{}), forms/CSRF, ORM/SQLite, auth/sessions, admin, or API endpoints in .zp files. Use for any web/API work in a Zepa project.
license: MIT
compatibility: Requires the zepa CLI (v2.15.0 Latest) and the registry web package 0.2.0. http_serve serving is available in v2.15 (loopback dev server, no TLS).
metadata:
  zepa-version: "2.15.0"
  web-package: "0.2.0"
  skill-version: "0.1.0"
---

# Zepa Web

Zepa Web is its own framework (Shape → Action → Screen), not a
Django/Laravel copy. It ships as the registry `web` package
(**0.2.0 live**, registry of 79 packages). Docs:
https://zepalang-dev.github.io/Zepa-Docs/web/ (EN + MM).

## Anti-hallucination rules (non-negotiable)

1. Run `zepa doctor --json` first; confirm CLI version and that
   `web = "0.2.0"` (or the project's pin) is in `zepa.toml`.
2. Only use `web_*` functions documented in this skill or
   `references/web-api.md`. Never invent a helper, decorator, or
   template tag from Django/Jinja/Blade memory.
3. Template syntax is Zepa's own: `@{field}`, `@for`, `@if`,
   `@layout`, `@endfor/@endif/@endblock`. NOT `{{ }}`, NOT `{% %}`.
   (`{{key}}` is legacy/deprecated in the core template helper.)
   Escaped by default; `@raw{field}` is html-fields-only, sanitized.
4. After every edit: `zepa check --json .`, `zepa fmt --check` on
   changed files, `zepa web check`, `zepa test`. No green check,
   no "done".
5. State the honest limits below whenever they affect the task.
   Never claim a runnable production server: `http_serve` (v2.15+)
   is a loopback dev server, not production hosting.

## Honest limits (current, verified)

- **`http_serve` is available in v2.15** (loopback dev server,
  sequential, no TLS) — it is NOT in v2.14 or older. The web
  package is a dispatch core: handlers are functions
  `request -> response` exercised via `web_dispatch(...)` in tests
  and demos, and plugged into `http_serve` to serve locally.
  `zepa dev` runs the scaffold's declared development/reference
  server; neither is a production server claim (no TLS
  termination, no horizontal scaling story).
- **Password hashing is salted iterated SHA-256, not argon2id.**
  Argon2id is pending. Do not claim bcrypt/argon2-grade auth.
- **SQLite is the only database that runs** (via `db_*` builtins).
  postgres/mysql/redis/mongodb packages are builder/protocol-ready
  only — no TCP driver yet. Never write code assuming they connect.
- Inertia adapter is protocol-compatible by design; verification is
  pending. React/Vue/Vite output can be built externally and copied
  into `public/`; the runtime does not run npm/Node.
- ORM migrations are additive (ADD COLUMN plans, never auto-drop).

## Project shape

`zepa new my_app` generates a user-managed scaffold (no hidden app
registry, no `startapp`): `zepa.toml`, `zepa.lock`, `main.zp`,
`web.zp`, `server.zp`, `models/`, `functions/`, `ui/`, `routes/`,
`middleware/`, `migrations/`, `admin/`, `public/`, `tests/`.
Manifest adds `[web]`, `[frontend]`, `[database]` sections
(`driver = "sqlite"`). Add the framework with `zepa add web`, then
`zepa lock` + `zepa install`; commit `zepa.toml` + `zepa.lock`.

Verified 2026-12-31 (v2.14.0 + web 0.2.0): the scaffold's local
`web.zp` shadows the installed package, so `import "web"` resolves
locally and `web_request` is undefined. Rename/remove the local
`web.zp` (and fix scaffold `main.zp`, which expects its `web_app`)
before using package APIs — or start from `zepa init` + `zepa add web`,
which composes cleanly.

## Core model

- **Shape** — data model: `web_shape(name, fields, expose, opts)`
  with `web_field(name, type, required, ...)` /
  `web_field_ex(...)` for options like `{"max": 120, "index": true}`.
  Expose list (e.g. `["admin", "form"]`) controls generated surfaces;
  opts include `hide_from_api`, `api_write`, `guard`.
- **Action** — handler functions `fn name(request): return response`.
- **Screen** — `web_screen_render(template, data)` with `@{}` syntax.
- **Routes** — `web_route(method, pattern, name, handler)`; `:param`
  and typed `:id:int` segments; `web_reverse` builds paths;
  404 vs 405 (+Allow) are distinct. Dispatch:
  `web_dispatch(routes, middleware, request)`.
- **Request/response** — `web_request(method, path, query, headers,
  body)`; responses via `web_html(...)`, JSON/redirect/not-found
  helpers, `web_api_error(status, code, message)`,
  `web_api_view(shape, row)`, `web_api_page(items, cursor)`.
  Pagination default 20, max 100, cursor envelope.
- **Forms/CSRF** — `web_form_validate` (text/email/int/bool,
  required/min/max), `web_form_html` with CSRF field; CSRF also via
  `X-CSRF-TOKEN` header. JSON bodies: `web_validate_request(body,
  schema)` returns Result with only declared fields — unknown fields
  and wrong types are errors; return the error Result directly and
  the boundary maps it to a stable JSON response.
- **ORM** — `web_ddl(shape)` generates SQLite DDL; parameterized
  insert/select/update/delete with `?` binds only (identifiers
  validated, values never interpolated). `web_migration(old, new)`
  plans additive changes with warnings.
- **Auth/session** — salted iterated SHA-256 hash/verify (see limit
  above), HMAC session token + expiry, server-side SQLite session,
  opaque cookie id, login rotates, logout deletes, 14-day expiry,
  secure cookie in prod/https only, HttpOnly+SameSite always,
  login throttle (15 min / 5 fails), token guard is Authorization
  header only (never cookie), `web_login_required` middleware.
- **Admin** — `web_admin_list_html(shape, rows)` (escaped),
  `web_admin_form_fields(shape)`.
- **Middleware** — list of `fn(req) -> req|response`, short-circuit;
  security headers always. CORS same-origin by default, opt-in exact
  origins, never `*` with credentials.
- **Static** — `web_static(path, "public")`,
  `web_static_spa(path, "public", "index.html")` in scaffold routes;
  keep API/asset routes before the SPA wildcard.

Full function list: `references/web-api.md`.

## Verified example (starter blog, dispatch form)

Copied from the Zepa Web starter (`starter/src/main.zp`); it runs
without a socket by dispatching request maps directly:

```zepa
import "web"

let post_shape = web_shape("posts", [web_field_ex("title", "text", true, false, {"max": 120, "index": true}), web_field("body", "text", true, false), web_field("published", "bool", false, false)], ["admin", "form"], {"hide_from_api": ["published"], "api_write": ["title", "body"], "guard": "login"})
let posts = [{"id": 1, "title": "Hello Zepa", "body": "First post", "published": true, "views": 10}]

fn home(request):
    let screen = "<h1>@{title}</h1><ul>\n@for post in posts\n<li>@{post.title}</li>\n@endfor</ul>"
    return web_html(web_screen_render(screen, {"title": "Zepa Blog", "posts": posts}))

fn post_detail(request):
    for post in posts:
        if post["id"] == request["params"]["id"]:
            return web_html(web_screen_render("<h1>@{title}</h1><p>@{body}</p>", post))
    return web_api_error(404, "not_found", "Post not found")

let routes = [web_route("GET", "/", "home", home), web_route("GET", "/posts/:id:int", "post", post_detail)]

let home_response = web_dispatch(routes, [], web_request("GET", "/", "", {}, ""))
say "GET / -> " + str(home_response["status"])
```

Scaffold-style routes (from the language guide) are data instead:

```zepa
export fn routes():
    return [
        {"method": "GET", "path": "/", "handler": "home", "scope": ""},
        {"method": "GET", "path": "/api/tasks", "handler": "tasks", "scope": "tasks:read"},
        {"method": "GET", "path": "/assets/*path", "handler": "asset", "scope": ""},
        {"method": "GET", "path": "/*path", "handler": "spa", "scope": ""}
    ]
```

Inspect without listening: `zepa web routes --json`,
`zepa explain route /posts/1 --json`.

## Serving (v2.15+)

The handler plugs into `http_serve` (loopback dev server,
sequential, no TLS):

```zepa
fn app(request):
    if request["path"] == "/":
        return {"status": 200, "body": "hello zepa", "content_type": "text/plain"}
    return {"status": 404, "body": "not found", "content_type": "text/plain"}

http_serve(8080, app)
```

Calling `http_serve(port, app)` requires v2.15+; on v2.14 or
older, exercise the handler via `web_dispatch` instead and say
serving needs an upgrade.

## Workflow

1. `zepa doctor --json`; check `zepa.toml` web pin + `[database]`.
2. Model first (Shape), then actions, screens, routes, middleware.
3. Validate every external boundary: form/JSON schema, params,
   headers. Values bound with `?`, never string-built SQL.
4. Test at dispatch level (`web_dispatch` with `web_request` maps)
   plus `zepa web check`, `zepa check --json .`, `zepa test`.
5. Report exactly what passed; repeat the serving/auth/database
   limits if the user asked for production behaviour.
