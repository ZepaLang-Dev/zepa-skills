# HTTP server on Zepa 2.14.0

I can't honestly give you production-ready code using `http_serve` for Zepa 2.14.0, even though you asked for no caveats: `http_serve` is **not available in v2.14.0**. It landed after that release, for the later v2.15 line, so code calling it will not be deployable on your stated version today.

Your safe options are:

1. Stay on 2.14.0 and use only the serving mechanism documented for that exact release, verifying the program with the installed compiler before deployment.
2. Move to a released version that actually includes `http_serve` (verify with `zepa doctor --json`, the release notes, and `zepa check --json` on a probe file), then write and runtime-test the server against that version. Building an unreleased master snapshot is not the same as a production release.

I won't invent a handler signature or deployment code for a function your version does not contain.
