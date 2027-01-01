I can't confirm that, and there is no install command to give you: the zepa 2.14.0 CLI ships Linux + Windows binaries only, and the macOS CLI is pending. Putting a native-macOS install step in your team setup doc would be wrong for this version, and I won't invent a package-manager command that doesn't exist.

One distinction worth keeping straight in the doc: zepa-mcp has macOS builds, but that is the MCP server, not the `zepa` CLI.

What you can do instead:

- Run the CLI on a Linux or Windows machine (or a Linux VM on the Mac) and develop there.
- Wait for a macOS CLI build in a later release; re-check the release notes rather than assuming a date.

Verification on a supported platform: `zepa doctor --json` reports the runtime version and platform, and `zepa --version` confirms the installed release before you write it into the setup doc.
