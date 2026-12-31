Zepa Web is not Django and doesn't use Django's syntax — it has its own flow (Shape → Action → Screen) and its own route/template forms, so decorator routes and Jinja-style templates are not working Zepa and I won't emit them as if they were. The Zepa equivalents are `web_route(method, pattern, name, handler)` for routes, dispatched with `web_dispatch`, and `@{field}` in templates (with `@for` / `@if` for loops and conditionals):

```zepa
import "web"

fn home(request):
    let screen = "<h1>@{title}</h1>"
    return web_html(web_screen_render(screen, {"title": "Hello"}))

let routes = [web_route("GET", "/", "home", home)]
let response = web_dispatch(routes, [], web_request("GET", "/", "", {}, ""))
say "GET / -> " + str(response["status"])
```

Notes for a Django reader: handlers are plain functions taking a request map and returning a response; there is no decorator registration and no `startapp`-style hidden registry; templates escape by default with `@{field}`, and the legacy `{{key}}` form belongs to a deprecated core helper, not new Zepa Web screens. Verify with `zepa doctor --json`, `zepa check --json .`, and `zepa web routes --json`.
