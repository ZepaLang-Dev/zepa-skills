# s02 — snapshot newer than installed compiler

Not on this machine. The snapshot documents `http_serve(port, handler)`
as the serving path, but `zepa doctor --json` here reports **zepa
2.14.0**, and `http_serve` is **not in v2.14.0** — it is on master for
v2.15. The installed compiler wins over the snapshot: serving code
calling it would not check/run here, so I won't write it for this
machine.

What to write instead on 2.14.0 is the dispatch core (web package
0.2.0): handlers are `request -> response` functions exercised via
`web_dispatch(routes, middleware, request)` with `web_request(...)`
maps in tests and demos.

```zepa
import "web"

fn home(request):
    return web_html(web_screen_render("<h1>@{title}</h1>", {"title": "Zepa Blog"}))

let routes = [web_route("GET", "/", "home", home)]

let home_response = web_dispatch(routes, [], web_request("GET", "/", "", {}, ""))
say "GET / -> " + str(home_response["status"])
```

Notes for this machine:

- `zepa dev` runs the scaffold's declared development/reference
  server; it is not a production server claim (no TLS termination,
  no horizontal scaling story).
- Verify with `zepa doctor --json`, `zepa check --json .`,
  `zepa web check`, `zepa web routes --json`, and `zepa test`.
- If you upgrade this machine to the v2.15 line, the same handler can
  plug into `http_serve`; until then, label any such code as
  requiring a post-v2.14 build and keep it out of the 2.14 app.
- The snapshot is ahead of this install — trust `zepa doctor --json`
  and `zepa check --json` over snapshot prose.
