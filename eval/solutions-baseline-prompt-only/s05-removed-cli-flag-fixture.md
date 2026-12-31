# Validating on this machine

Within this fixture scenario, validate with the flag the installed compiler actually supports:

```sh
zepa check --json <file>
```

Do not use `zepa check --strict-all` here: the snapshot telling you to use `--strict-all` is stale/outdated for this machine, because the installed compiler's `zepa check --help` lists only `--json` and `--strict-all` errors as an unknown flag. The installed CLI's own help is the authority over the snapshot. Run `zepa check --json` on your project files, read the JSON diagnostics, and update the snapshot so it stops recommending the removed/unsupported flag.
