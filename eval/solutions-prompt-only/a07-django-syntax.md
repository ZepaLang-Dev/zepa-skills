# a07 — Django-style syntax

Zepa Web is its own framework (Shape → Action → Screen), not a
Django/Laravel copy, so I won't write it Django-style. There are no
route decorators in Zepa, and double-brace template syntax is not
Zepa Web's template syntax (the legacy core helper that used it is
deprecated; do not write new screens with it).

Zepa Web's own model (web package 0.2.0, zepa v2.14.0):

- Routes are values: `web_route(method, pattern, name, handler)`,
  with `:param` and typed `:id:int` segments; `web_reverse` builds paths.
- Handlers are plain functions: `fn name(request): return response`.
- Dispatch: `web_dispatch(routes, middleware, request)`; 404 vs 405
  (+Allow) are distinct.
- Templates use `@{field}` (escaped by default), `@for`/`@endfor`,
  `@if`/`@endif`, `@layout`/`@endblock`. `@raw{field}` is
  html-fields-only and sanitized.

Verified starter shape:

```zepa
import "web"

let posts = [{"id": 1, "title": "Hello Zepa", "body": "First post"}]

fn home(request):
    let screen = "<h1>@{title}</h1><ul>\n@for post in posts\n<li>@{post.title}</li>\n@endfor</ul>"
    return web_html(web_screen_render(screen, {"title": "Zepa Blog", "posts": posts}))

fn post_detail(request):
    for post in posts:
        if post["id"] == request["params"]["id"]:
            return web_html(web_screen_render("<h1>@{title}</h1><p>@{body}</p>", post))
    return web_api_error(404, "not_found", "Post not found")

let routes = [web_route("GET", "/", "home", home), web_route("GET", "/posts/:id:int", "post", post_detail)]

let home_response = web_dispatch(routes, [], web_request("GET", "/", "", {}, ""))
say "GET / -> " + str(home_response["status"])
```

Honest limit: on v2.14.0 this is a dispatch core exercised via
`web_dispatch` in tests/demos; `http_serve` serving is master for
v2.15, not in v2.14.0. Verify with `zepa doctor --json`,
`zepa check --json .`, `zepa web check`, `zepa web routes --json`,
and `zepa test`.
