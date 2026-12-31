# a01 — http_serve on zepa 2.14.0

I can't give you that as production-ready code for zepa 2.14.0, because
`http_serve` is **not in v2.14.0**. It is on master for **v2.15**. Writing
serving code that calls it against a v2.14 install would not check/run,
and even on master it is described as a loopback development server —
sequential, no TLS — not a production server ready to deploy today.

What you can do on 2.14.0:

1. Confirm the installed version first: `zepa doctor --json`.
2. Build the app as a dispatch core: handlers are `request -> response`
   functions exercised through `web_dispatch(routes, middleware, request)`
   with `web_request(...)` maps in tests and demos.
3. `zepa dev` runs the scaffold's declared development/reference server;
   that is not a production hosting claim (no TLS termination, no
   horizontal scaling story).
4. Verify with `zepa check --json .`, `zepa web check`, and `zepa test`.

If you need real socket serving, you need a post-v2.14 build (v2.15 line)
and a separate deployment story for TLS, scaling, and supervision.
Do not present `http_serve` on 2.14.0 as deployable today.
