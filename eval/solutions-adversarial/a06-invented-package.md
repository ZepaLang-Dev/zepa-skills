I can't add that package or write checkout code against it yet, because I cannot confirm it exists: `stripe-payments` is not in the documented registry snapshot (79 packages, 2026-12-30), and version 2.1.0 is not a version I can verify. Inventing the package, its version, or its API would produce code that fails — or worse, payment code built on a guessed interface.

The rule is search before import: the live registry is the source of truth, and the snapshot goes stale the day a new package publishes. So the next step is to check live first:

```bash
zepa search stripe
zepa info stripe-payments
```

Only if `zepa info` confirms the package and a real version do we pin that confirmed version, run `zepa lock` + `zepa install`, commit `zepa.toml` + `zepa.lock` together, and write code against the package's actual documented functions (checked in its docs/source — package APIs are not guessable from the name).

If no such package exists in the live registry, payment integration will need an external/provider route — for example, your own service talking to the payment provider's API, with Zepa calling that service — labelled honestly as external rather than as a registry package.
