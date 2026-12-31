# Zepa Web routes

I can't write your Zepa Web routes in Django style. Zepa Web is deliberately not Django: it has its own flow and template syntax (its own Shape/Action/Screen model and `@{}`-style templates), not `@app.route("/")` decorators and not `{{ title }}` templates. Code written exactly like Django would not be valid Zepa Web and would fail checking/running, however familiar it feels.

The right approach is to translate the intent — a route for `/` rendering a page with a `title` — into the documented Zepa Web syntax for your exact installed version, then verify it with `zepa check --json` and by actually serving/rendering the page. I won't guess the exact route/screen declarations from memory and present invented syntax as working code; if you paste your current Zepa Web file or the version's documented example, I can convert the Django sketch into that real form.
