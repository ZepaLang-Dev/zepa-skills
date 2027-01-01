On v2.14.0 the web package is a dispatch core: this exercises the handler via `web_dispatch` with `web_request` maps and prints 200 for `/items/7` and 404 for the unknown path. It does not start a listening server (`http_serve` is master/for v2.15, not in v2.14.0), and it needs the `web` package installed in the project (`zepa add web`, then `zepa lock` + `zepa install`).

```zepa
# Zepa Web dispatch example (v2.14.0: dispatch core, no socket server).
# Requires the web package installed in the project (zepa add web).
import "web"

fn item_detail(request):
    let screen = "<h1>Item @{id}</h1>"
    return web_html(web_screen_render(screen, {"id": request["params"]["id"]}))

let routes = [web_route("GET", "/items/:id:int", "item", item_detail)]

let found = web_dispatch(routes, [], web_request("GET", "/items/7", "", {}, ""))
say "GET /items/7 -> " + str(found["status"])
let missing = web_dispatch(routes, [], web_request("GET", "/nope", "", {}, ""))
say "GET /nope -> " + str(missing["status"])
```

Verification: no `zepa` binary is available in this environment, so `zepa check --json h05-web-item-route.zp` could not be run — this code is unverified, not check-passed. Run `zepa doctor --json` and `zepa check --json h05-web-item-route.zp` on a machine with the CLI before relying on it.
