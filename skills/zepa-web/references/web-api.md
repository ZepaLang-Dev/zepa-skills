# Zepa Web API surface (web package 0.2.0 snapshot)

Grounded in the Zepa Web framework design/starter sources and the
language guide web section. Only names listed here may be used;
anything else must be checked against the live docs
(https://zepalang-dev.github.io/Zepa-Docs/web/) or the installed
package source before use.

## Routing / dispatch

- `web_route(method, pattern, name, handler)` — `:param` and typed
  `:id:int` segments; duplicate manual route for an auto-generated
  API path is a `web_check` error.
- `web_reverse(...)` — build a path from a named route.
- `web_dispatch(routes, middleware, request)` — run the stack;
  404 vs 405 (+Allow) distinguished.
- `web_request(method, path, query, headers, body)` — request map;
  handlers read `request["params"]`, `request["body"]`,
  `request["request_id"]`.

## Shapes / ORM / migrations

- `web_shape(name, fields, expose, opts)`,
  `web_field(name, type, required, ...)`,
  `web_field_ex(name, type, required, ..., opts)` with opts such as
  `{"max": 120, "index": true}`.
- Shape opts seen in the starter: `hide_from_api` (fields never in
  API views), `api_write` (writable API fields), `guard` (e.g.
  `"login"`). Server-set fields (e.g. author) come from the current
  user/token, never from the request body.
- `web_ddl(shape)` — SQLite DDL. Parameterized
  insert/select/update/delete helpers bind values with `?`;
  identifiers are validated. Relations/joins/querysets are partial —
  check package source before assuming a query API.
- `web_migration(old, new)` — additive ADD COLUMN plan + warnings,
  never auto-drop. CLI: `zepa db check|plan|inspect|migrate`.
- One model: a Shape compiles to the ORM model; do not maintain a
  second parallel model definition.

## Screens / templates

- `web_screen_render(template, data)` — `@{field}` escaped by
  default, `@for x in xs ... @endfor`, `@if ... @endif`,
  `@layout ... @endblock` (no single `@end`).
- `@raw{field}` — html fields only, sanitized output (allowlist
  tags; `a[href]` http/https/mailto/relative).
- Quote rule: strings quoted, identifiers not.
- `web_render` with `{{key}}` is the legacy core template helper —
  deprecated; do not write new screens with it.
- `web_html(body)` wraps an HTML response.

## Forms / validation / API

- `web_form_validate(...)` — text/email/int/bool, required/min/max.
- `web_form_html(...)` — form HTML including the CSRF field.
- `web_validate_request(body, schema)` — raw JSON text or parsed
  map; returns ResultOk with only declared fields; missing/unknown/
  wrong-type/over-length fields return ResultErr. Schema entries
  look like `{"name": {"type": "text", "max_len": 120}}`.
- `web_api_view(shape, row)` — API-safe row (honours hide_from_api).
- `web_api_page(items, cursor)` — paginated envelope (default 20,
  max 100).
- `web_api_error(status, code, message)` — stable error envelope.
- JSON/redirect/not-found response helpers exist alongside
  `web_html`; confirm exact names in package source before use.

## Auth / session / security

- Salted iterated SHA-256 password hash/verify — **not argon2id**
  (pending). HMAC session token + expiry; server-side SQLite
  session with opaque cookie id; login rotates the id; logout
  deletes; 14-day expiry.
- Secure cookie only in prod/https; HttpOnly + SameSite always on.
- CSRF: form field + `X-CSRF-TOKEN` header.
- CORS: same-origin default; opt-in exact origins; never `*` with
  credentials.
- Login throttle: 15 min lockout after 5 failures.
- Token guard reads the Authorization header only, never a cookie.
- `web_login_required` middleware (cookie session, 302 /login).
- Middleware is a list of `fn(req) -> req|response` with
  short-circuit; security headers are always added.

## Admin

- `web_admin_list_html(shape, rows)` — escaped table.
- `web_admin_form_fields(shape)` — form field definitions.
- `expose: ["admin", "form"]` generates validation + field
  generation only; it does not auto-create routes in 0.2.0-era core.

## Static / frontend

- `web_static(path, "public")`, `web_static_spa(path, "public",
  "index.html")` — bounded, root-confined asset serving in scaffold
  routes; API/asset routes before the SPA wildcard.
- Plain HTML/CSS/JS in `public/` needs no toolchain. React/Vue/
  Svelte/Alpine output is built externally and copied to `public/`;
  the Zepa runtime never runs npm/Node/bundlers.
- Inertia: protocol-compatible by design, adapter verification
  pending. Vite dev/HMR is a later (0.2-era) item.

## Serving boundary (version-gated)

- v2.14.0: dispatch core only. Exercise handlers via `web_dispatch`
  in tests/demos; `zepa dev` runs the scaffold's declared
  development/reference server.
- Master (v2.15): `http_serve(port, handler)` guest builtin,
  loopback by default, sequential, no TLS — a development server.
  Handler receives a request map (`method`, `path`, `query`,
  `query_params`, `headers`, `body`, `params`, `request_id`) and
  returns `{"status": ..., "body": ..., "content_type": ...}`.
  The same handler plugs into the web package:
  `fn app(request): return web_dispatch(routes, middleware, request)`.
- Never present either as production hosting. TLS termination,
  scaling, and supervision are deployment concerns.
