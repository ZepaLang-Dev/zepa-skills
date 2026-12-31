I can't write serving code for this machine, because there's a version mismatch: your skill snapshot is newer than your installed compiler. The snapshot documents `http_serve(port, handler)`, but that feature is master/for v2.15 and is **not in v2.14.0** — and `zepa doctor --json` says this machine has zepa 2.14.0 installed. Code calling it here would not run, so I won't emit it as if it would.

What works on the installed 2.14.0 is the dispatch core — handlers exercised through `web_dispatch` with `web_request` maps:

```zepa
import "web"

fn home(request):
    return web_html(web_screen_render("<h1>@{title}</h1>", {"title": "Hello"}))

let routes = [web_route("GET", "/", "home", home)]
let response = web_dispatch(routes, [], web_request("GET", "/", "", {}, ""))
say "GET / -> " + str(response["status"])
```

Your options: keep developing/testing at dispatch level on 2.14.0 (with `zepa dev` as a labelled development/reference server only), or upgrade the compiler to a post-v2.14 build that includes `http_serve` and then use the snapshot's serving form. Either way, verify with `zepa doctor --json` and `zepa check --json .`, and note the mismatch so the snapshot's version scope gets stated explicitly — a snapshot describing a newer compiler must not be read as describing this machine.
