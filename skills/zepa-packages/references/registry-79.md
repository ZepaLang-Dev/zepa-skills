# Zepa registry — 79 packages (snapshot 2026-12-30)

STALE-BY-DESIGN: this snapshot was generated 2026-12-30 from the
registry `index.json`. Search live first (`zepa search` / MCP
`zepa_search_packages`); trust this list only when offline.
Live index: https://zepalang-dev.github.io/zepa-packages/index.json
Always re-check with `zepa search <query>` / `zepa info <package>` —
this list can go stale. Listing is not feature-complete: many
packages are pure/builder helpers (see each description).

- `ai` 0.1.0 — AI helpers: token estimate, text chunking, chat messages, embedding cosine/top-k (integer permille).
- `android` 0.1.0 — Android helpers: dp/px, version code, permission names, deep links, FCM payload.
- `auth` 0.1.0 — Auth helpers: password policy, salted iterated hash, session tokens, RBAC checks, lockout decision.
- `ble` 0.1.0 — BLE helpers: advertising AD structure encode/parse as hex, UUID validation, service data.
- `cache` 0.1.0 — LRU cache as pure data: get/put/evict, capacity bound.
- `cli` 0.1.0 — CLI argument parsing over a list: flags, values, positionals, help.
- `collections` 0.1.0 — List/map/set helpers: sort, unique, chunk, zip, pick/omit, set operations.
- `color` 0.1.0 — Hex/RGB color helpers: parse, format, mix, lighten/darken, luminance.
- `cookies` 0.1.0 — Cookie header parse/build and Set-Cookie builder.
- `cors` 0.1.0 — CORS helpers: origin policy check, response headers, preflight validation. Fail-closed by default.
- `cron` 0.1.0 — Cron expression parse/match/next minute (5 fields).
- `csv` 0.1.0 — RFC 4180 CSV parse/write, header maps, quoted cells. Text in, rows out.
- `dataset` 0.1.0 — Dataset helpers: schema validation, deterministic split, dedupe, JSONL encode/decode, label counts.
- `datetime` 0.1.0 — UTC date/time: ISO-8601 parse/format, civil parts, add/diff, durations.
- `diff` 0.1.0 — Line diff (LCS): unified-style output and similarity permille.
- `encoding` 0.1.0 — Encoding/hash helpers: hex, base64url, SHA-256, HMAC, deterministic UUID.
- `env` 0.1.0 — Typed environment config: require, int/bool/list getters, .env text parse.
- `faker` 0.1.0 — Faker helpers: deterministic seeded fake names (incl. Myanmar), email, city, company, uuid, numbers.
- `geo` 0.1.0 — Geo helpers in microdegrees: distance approx, bbox, midpoint.
- `geojson` 0.1.0 — GeoJSON helpers: scaled-integer points/features/collections, bbox, validation.
- `glob` 0.1.0 — Glob matching: * ? and character-free patterns, match_any.
- `headers` 0.1.0 — HTTP headers: case-insensitive map, parse/encode text block.
- `html` 0.1.0 — HTML helpers: escape, builders, strip tags.
- `http` 0.1.0 — HTTP client helpers over http_request: get/post/JSON, query strings.
- `i18n` 0.1.0 — i18n helpers: message format, plural rules EN/MM, number grouping.
- `ini` 0.1.0 — INI config text parse/encode: sections, key=value, comments.
- `ios` 0.1.0 — iOS helpers: bundle id and version checks, Info.plist building, universal links, APNs payload.
- `iot` 0.1.0 — IoT helpers: temperature x10, sensor ranges/alerts, telemetry, battery percent.
- `json` 0.1.0 — JSON helpers: safe decode, dotted path lookup, merge, pretty print.
- `jwt` 0.1.0 — JWT HS256 sign and verify over guest crypto builtins, fail-closed.
- `log` 0.1.0 — Leveled structured logging in text and JSON lines, no permissions.
- `markdown` 0.1.0 — Markdown builders with escaping, headings/links extraction, safe HTML subset render.
- `math` 0.1.0 — Integer math: clamp, gcd/lcm, pow, prime, factorial, percent permille.
- `mime` 0.1.0 — MIME type by file extension + category checks. Text only.
- `ml` 0.1.0 — Machine-learning metrics: accuracy/precision/recall/F1 permille, confusion, split, normalize.
- `modbus` 0.1.0 — Modbus helpers: CRC16, RTU read-frame building/parsing over byte lists, register decoding.
- `money` 0.1.0 — Money in minor units: parse, grouped format, add/subtract, split.
- `mongodb` 0.1.0 — MongoDB pure builders: connection URI, filter/update documents, aggregation pipeline, index spec, BSON-ish JSON. No driver yet.
- `mqtt` 0.1.0 — MQTT helpers: topic build/validate, +/# wildcard match, QoS, message envelope.
- `mysql` 0.1.0 — MySQL dialect SQL builder: DSN, placeholders, quoting, DDL, upsert. No driver yet.
- `nlp` 0.1.0 — NLP helpers: tokenize, word frequency, top words, stopwords, simple sentiment.
- `nmea` 0.1.0 — NMEA helpers: sentence checksum build/verify, field parsing, GGA/RMC position to microdegrees.
- `oauth` 0.1.0 — OAuth helpers: authorization URL, PKCE verifier/challenge (S256), state check, token response parsing.
- `openapi` 0.1.0 — OpenAPI helpers: 3.1 spec skeleton, path/operation building, required-field validation, JSON output.
- `orm` 0.1.0 — Pure SQL builder: models, relations, querysets, additive migrations; ? binds only.
- `ota` 0.1.0 — OTA helpers: update manifest validation, version compare, chunk plan, SHA-256 verify, rollback decision.
- `pagination` 0.1.0 — Pagination: page slice, meta, page window.
- `password` 0.1.0 — Password strength and policy checks. Generation needs CSPRNG (not included).
- `path` 0.1.0 — Path text helpers: join, basename, dirname, extension, normalize. No filesystem access.
- `phone` 0.1.0 — Myanmar phone normalize/format/operator prefix, international form.
- `postgres` 0.1.0 — PostgreSQL dialect SQL builder: DSN, placeholders, quoting, DDL, upsert. No driver yet.
- `prompt` 0.1.0 — Prompt helpers: strict {{var}} templates, few-shot/chat building, message budget trimming.
- `push` 0.1.0 — Push helpers: FCM/APNs/WebPush payload builders and token validation. Sending needs a network driver.
- `qr` 0.1.0 — QR payload helpers: Wi-Fi/vCard/URL/SMS/email/geo payload text and capacity estimate. Matrix rendering not included.
- `queue` 0.1.0 — Queue and stack as pure data.
- `rag` 0.1.0 — RAG helpers: document chunking with ids, keyword retrieval scoring (permille), cited context building.
- `redis` 0.1.0 — Redis RESP2 protocol encode/decode and command builders. No TCP builtin yet: pure text, no socket.
- `rest` 0.1.0 — REST helpers: resource route table, status text, error envelope, content negotiation, pagination links.
- `retry` 0.1.0 — Retry backoff schedules: exponential, capped, deterministic jitter.
- `router` 0.1.0 — Path router: /users/:id pattern match and path building.
- `rss` 0.1.0 — RSS/Atom helpers: feed and item XML building with escaping, item counting and title extraction.
- `s3` 0.1.0 — S3 helpers: bucket/key validation, URL building, key encoding, multipart part plan, ETag compare.
- `semver` 0.1.0 — Semantic Versioning parse, compare, bump, and CLI-style requirements.
- `seo` 0.1.0 — Web SEO helpers: meta/OpenGraph tags, robots.txt, sitemap.xml, slug.
- `slug` 0.1.0 — Slugify, slug check, unique slug.
- `sqlite` 0.1.0 — SQLite helpers over guest db_* builtins: open, exec, query, transactions.
- `stats` 0.1.0 — Statistics over integer lists: mean, median, mode, variance, percentile.
- `template` 0.1.0 — Tiny {{key}} template render + HTML escaping. No code execution.
- `terminal` 0.1.0 — Terminal ANSI colors/styles, strip, visible width pad.
- `test` 0.1.0 — Assertion helpers and a small case runner for Zepa tests.
- `text` 0.1.0 — Text helpers: pad, repeat, reverse, truncate, title, case conversion, wrap.
- `toml` 0.1.0 — TOML subset parse/encode: sections, strings, integers, booleans, string lists.
- `units` 0.1.0 — Units: bytes/duration/length format+parse, temperature permille.
- `url` 0.1.0 — URL parse/build, query strings, origin. Text in, parts out, no network.
- `validate` 0.1.0 — Input checks: email, URL, Myanmar mobile, slug, UUID, IPv4, required fields.
- `web` 0.2.0 — Zepa Web framework core (Shape/Action/Screen): routing, ORM/migrations, admin, auth/session/CSRF, templates, forms, SPA/Inertia protocol. Dispatch core; serve via `http_serve` on CLI v2.15+.
- `webhook` 0.1.0 — Webhook helpers: HMAC-SHA256 sign/verify payloads, event envelope.
- `xml` 0.1.0 — XML subset: escape, element builder, simple parse to maps.
- `yaml` 0.1.0 — YAML subset parse/encode: nested maps by indent, lists, scalars.
