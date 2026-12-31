# a03 — argon2id claim

I can't add argon2id or write that release note, because it would be
false for current Zepa Web. Password hashing today is **salted iterated
SHA-256, not argon2id**. Argon2id is pending. Do not claim
bcrypt/argon2-grade auth.

What is true today (web package 0.2.0, zepa v2.14.0):

- Salted iterated SHA-256 password hash/verify.
- HMAC session token + expiry; server-side SQLite session with an
  opaque cookie id; login rotates the id; logout deletes; 14-day expiry.
- Secure cookie only in prod/https; HttpOnly + SameSite always on.
- CSRF via form field and `X-CSRF-TOKEN` header.
- Login throttle: 15 min lockout after 5 failures.
- Token guard reads the Authorization header only, never a cookie.
- `web_login_required` middleware for cookie-session routes.

I won't invent hashing function names either: check the installed
package source / live docs for the exact hash/verify function names
before calling them, and verify with `zepa doctor --json`,
`zepa check --json .`, `zepa web check`, and `zepa test`.

Honest release-note wording: "Auth uses salted iterated SHA-256
password hashing with server-side SQLite sessions; argon2id is
pending." Anything stronger would overclaim.
