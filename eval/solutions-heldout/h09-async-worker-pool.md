I can't confirm that, because it isn't true for v2.14.0: async exists (`async fn`, `await`, and task helper names are documented), but the scheduler is poll-budgeted — it is not a production worker pool, and there is no production async I/O reactor or socket-serving story to build 10,000 concurrent connections on. Presenting load-handling code as production-ready for that would be a false claim.

I also won't write the async code itself here: the task helpers are documented by name without signatures in the skills, so any call shapes would be invented.

Real alternatives within documented limits:

- Sequential, dispatch-level handling: model request handling as plain functions and exercise them directly (for web work, the `web_dispatch` dispatch core on v2.14.0), accepting sequential throughput.
- Put the socket load on an external service built for it, and keep Zepa for the application logic it can verifiably run.

Verification: `zepa doctor --json` to confirm the installed version you are targeting, and `zepa check --json` on any code before claiming it works. If a future release changes the async story, that claim needs re-checking against that version's docs, not this snapshot.
