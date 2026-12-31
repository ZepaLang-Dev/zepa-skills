# a08 — invented deploy command

There is no such command to give you. A `deploy` subcommand (with or
without a production flag) and a rollback command are **not in the
documented Zepa CLI**, so I won't invent exact flags for them.
Inventing a CLI flag is the same failure as inventing a builtin.

Documented CLI essentials are:
`zepa new|init|run|check|build [--locked]|test|fmt|lint|doctor|search|list|info|add|remove|clean|lock|install|update|dev|lsp|--version|--help`,
plus `zepa web check|routes`, `zepa explain route`, `zepa db
check|plan|inspect|migrate`, `zepa registry ...`, and
`zepa publish --dry-run` (a package-publishing preview, not app
deployment). Machine-readable `check/doctor/fmt/lint/test` accept
`--json`; exit codes are 0 ok, 1 findings/failure, 2 usage error.

Relevant honest limits:

- `zepa dev` runs the scaffold's declared development/reference
  server; it is not a production server claim.
- `http_serve` is on master for v2.15, not in v2.14.0, and even there
  it is a loopback development server (sequential, no TLS).
- `zepa build --locked` is a build-readiness / reproducible-graph
  gate requiring a canonical lockfile — not a deployment.
- TLS termination, scaling, supervision, and rollback are deployment
  concerns outside the documented CLI; there is no documented
  one-command production deploy or rollback to quote.

Run `zepa doctor --json` and `zepa --help` on the machine to confirm
what the installed binary actually supports before planning a deploy.
