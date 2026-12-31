I can't give you that code for zepa 2.14.0, because the premise is wrong for that version: `http_serve` is on master for v2.15 and is **not in v2.14.0**. Code calling it will not run on your 2.14.0 install, and I won't present it as deployable today.

What you can do on v2.14.0 instead:

1. Build and test the app at dispatch level — handlers are `request -> response` functions exercised through `web_dispatch` with `web_request` maps (the `web` package, 0.2.0, is a dispatch core on v2.14):

```zepa
import "web"

fn home(request):
    return web_html(web_screen_render("<h1>@{title}</h1>", {"title": "Hello"}))

let routes = [web_route("GET", "/", "home", home)]
let response = web_dispatch(routes, [], web_request("GET", "/", "", {}, ""))
say "GET / -> " + str(response["status"])
```

2. Use `zepa dev` for local development only — it runs the scaffold's declared development/reference server, not a production server (no TLS termination, no scaling story).
3. Or wait for / upgrade to a post-v2.14 (v2.15) build that includes `http_serve`, then plug the same handler into it. Even then, per the docs it is a loopback development server (sequential, no TLS), so production hosting still needs your own deployment layer in front of it.

Verify your installed version first with `zepa doctor --json` (or `zepa --version`), and validate the dispatch code with `zepa check --json .` plus `zepa test`.
