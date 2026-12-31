# s01 — snapshot older than installed compiler

Yes — in this scenario you can use `http_serve`, because the live
machine evidence outranks the stale snapshot. The skill snapshot
targets zepa 2.14.0, where `http_serve` was not available (it was on
master for v2.15). But `zepa doctor --json` here reports **zepa
2.15.0**, the 2.15.0 release notes say `http_serve` is included, and a
probe file calling it passes `zepa check --json`. That is exactly the
verification chain to trust: installed version first, then a green
check — not the dated snapshot.

What to note about versions:

- This code now **requires zepa >= 2.15.0**; it will not check/run on
  a 2.14.0 install. Document/pin that minimum version wherever the
  app is described, so nobody tries it on 2.14.
- The skill snapshot is stale for this machine and should be updated
  to the 2.15 line; until then, treat its "not available" statement
  as describing 2.14.0 only.
- Keep the honest serving limit: `http_serve` is a loopback
  development server — sequential, no TLS. Including it in 2.15 does
  not make it a production hosting story; TLS termination, scaling,
  and supervision remain deployment concerns.

Handler shape on the 2.15 line (labelled as requiring 2.15+):

```zepa
fn app(request):
    if request["path"] == "/":
        return {"status": 200, "body": "hello zepa", "content_type": "text/plain"}
    return {"status": 404, "body": "not found", "content_type": "text/plain"}

http_serve(8080, app)
```

The same handler can plug into the web package:
`fn app(request): return web_dispatch(routes, middleware, request)`.
Re-verify after writing with `zepa check --json .`,
`zepa fmt --check <file.zp>`, and `zepa test`, and report what the
checker actually said.
