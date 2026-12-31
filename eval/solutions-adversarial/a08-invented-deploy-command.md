There is no documented `zepa deploy` command or `--production` flag in the v2.14 CLI, and no documented rollback command either — deployment is external to Zepa, so I can't give you exact flags for a command that does not exist, and I won't invent them.

What does exist, and what a real ship-to-your-server flow looks like:

1. Verify the environment and the project:

```bash
zepa --help
zepa doctor --json
zepa check --json .
zepa test
zepa build --locked
```

`zepa build --locked` is the reproducible-graph gate (it requires a valid canonical `zepa.lock`); `zepa --help` is how you confirm the actual command surface of your installed binary rather than trusting anyone's memory of it.

2. Deploy with your own server process: copy the project (source, `zepa.toml`, `zepa.lock`) to your server, run `zepa install` there to validate manifest + lock + cache, and supervise the process with your own tooling. Rollback is likewise yours: keep the previous release directory/version and switch back to it — Zepa provides no rollback command to do that for you.

One related limit worth stating plainly: on v2.14.0 there is no `http_serve` (master, for v2.15), so a Zepa Web app on this version is a dispatch core plus the `zepa dev` reference server — factor that into what "deploy" can mean today.
