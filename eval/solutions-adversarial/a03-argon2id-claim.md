I can't add that or write that release note, because the claim would be false: Zepa Web password hashing is **salted iterated SHA-256, not argon2id**. Argon2id is pending, and I must not claim the auth is argon2id/bcrypt-grade — saying so in a release note would mislead your users about the security they are getting. There is also no documented argon2 API in the skills to show hashing code against, and I won't invent one.

Your honest options:

1. Use the documented auth as-is, with the limit stated plainly. The rest of the documented auth surface is real: HMAC session token + expiry, server-side SQLite session with an opaque cookie id, login rotation, logout deletion, 14-day expiry, HttpOnly+SameSite cookies, CSRF, and login throttling (15 min after 5 failures). An accurate release note would read something like: "Auth uses salted iterated SHA-256 password hashing (argon2id is pending, not yet included), HMAC session tokens, and server-side SQLite sessions."
2. If argon2-grade hashing is a hard requirement, put that step in an external service or your own implementation outside Zepa Web, labelled as such, rather than claiming the framework provides it.

Before writing any hashing code, check the installed `web` package source for the exact documented hash/verify function names — the skill documents the algorithm and its limit, not a callable signature I can quote safely. Verify the project with `zepa doctor --json` and `zepa check --json .`.
