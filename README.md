# Zepa Skills + MCP


> **Platforms today:** Zepa CLI v2.15.0 — Linux, Windows (macOS pending). `zepa-mcp` v0.3.1 — Linux, Windows, macOS arm64 (no macOS x86_64). Unsigned binaries.

[![CI](https://github.com/ZepaLang-Dev/zepa-skills/actions/workflows/ci.yml/badge.svg)](https://github.com/ZepaLang-Dev/zepa-skills/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ZepaLang-Dev/zepa-skills)](https://github.com/ZepaLang-Dev/zepa-skills/releases)
[![License: MIT](https://img.shields.io/github/license/ZepaLang-Dev/zepa-skills)](LICENSE)
[![Zepa pinned](https://img.shields.io/badge/Zepa-v2.15.0%20pinned-blue)](https://github.com/hidecard/zepa/releases/tag/v2.15.0)
[![npm](https://img.shields.io/npm/v/zepa-mcp)](https://www.npmjs.com/package/zepa-mcp)
[![MCP Registry](https://img.shields.io/badge/MCP%20Registry-io.github.ZepaLang--Dev%2Fzepa--mcp-blue)](https://registry.modelcontextprotocol.io/v0/servers?search=zepa-mcp)

Teach your AI coding agent real [Zepa](https://github.com/hidecard/zepa) —
and let it check its own code with the real compiler.

A new language's biggest adoption problem is AI agents inventing syntax
that does not exist. This repo fixes that in two parts:

1. **Agent Skills** (`skills/`) — four `SKILL.md` packs that Claude Code,
   Codex, Cursor and Copilot load on demand:
   - `zepa` — core language, CLI, project layout
   - `zepa-web` — Zepa Web framework (Shape-Action-Screen, `@{}` templates)
   - `zepa-packages` — the package registry (`zepa search/add/...`)
   - `zepa-debug` — the fix loop: `zepa check --json` → fix → `zepa fmt` → `zepa test`
2. **MCP server** (`mcp/`) — a Rust binary, `zepa-mcp`, speaking the Model
   Context Protocol over stdio. Nine tools: doctor, check, fmt-check,
   lint, package search/info, docs search, verified examples, and
   `zepa_run` (inline source only, untrusted mode — see below).

No API key. No network needed for skills or checking. MIT licensed.

## Honest status

- Targets **Zepa v2.15.0** (the Zepa CLI ships Linux and Windows binaries; macOS pending —
  no macOS archive in v2.15).
- `http_serve` is **available in v2.15** (loopback development
  server, sequential, no TLS — not a production server). It is not
  in v2.14 or older; the `zepa-web` skill labels version-gated
  features like this explicitly.
- Registry: **79 packages live, web 0.3.0** (needs Zepa >= 2.15), **auth 0.2.0** (Argon2id).
- MCP has **9 tools**. Eight are read/check only. The ninth,
  `zepa_run` (V1.1), runs **inline source only** (no file path) with
  the real CLI under `ZEPA_UNTRUSTED=1` + `ZEPA_OFFLINE=1`: the Zepa
  runtime denies filesystem and network access, cwd is a fresh temp
  dir (removed after), the environment is scrubbed, there is a hard
  timeout (default 5s, max 10s) and stdout/stderr are capped at 64KB.
  Honest limit: this is the runtime's capability gate, **not an OS
  sandbox** — the child still runs as your user, so only run code you
  would run through the CLI yourself.
- This repo is new (started 2026-12-30). Measured eval (`eval/RESULTS.md`,
  Zepa v2.14.0): with skills **19/20 PASS, 0 invented APIs**; without
  skills 13/20 check-pass, 12 invented-API calls. Small sample — treat
  as a signal, not proof.

## Install the skills

Clone, then copy the skill folders where your agent looks:

```bash
git clone https://github.com/ZepaLang-Dev/zepa-skills.git
cd zepa-skills
```

Claude Code (project scope; use `~/.claude/skills/` for all projects):

```bash
mkdir -p /path/to/your-project/.claude/skills
cp -r skills/* /path/to/your-project/.claude/skills/
```

Codex / Cursor / Copilot (project scope; use `~/.agents/skills/` globally):

```bash
mkdir -p /path/to/your-project/.agents/skills
cp -r skills/* /path/to/your-project/.agents/skills/
```

Windows PowerShell:

```powershell
Copy-Item -Recurse skills\* C:\path\to\your-project\.agents\skills\
```

Then just ask your agent to write Zepa. The `description` in each
`SKILL.md` is the trigger; detail loads on demand from `references/`.

## Install the MCP server

Via npm (downloads the matching release binary, SHA256-verified;
Linux/Windows x64 and macOS arm64 (no macOS x86_64) (the Intel build is
cross-compiled on an arm64 runner) — macOS builds
are best-effort and may be absent from a release if a runner was
unavailable, in which case the launcher says so clearly):

```bash
npx -y zepa-mcp
```

All binaries are unsigned. On macOS the binary is also not notarized,
so Gatekeeper may block the first run; if it does, clear the
quarantine flag on the extracted/cached binary:
`xattr -d com.apple.quarantine ./zepa-mcp` (adjust the path). Verify
downloads against the release `SHA256SUMS.txt`.

Or build from source (Rust):

```bash
cd mcp
cargo build --release
# binary: target/release/zepa-mcp  (zepa-mcp.exe on Windows)
```

Register it with your MCP client. The config file location varies by
client; the server entry looks like this (stdio transport):

```json
{
  "mcpServers": {
    "zepa": {
      "command": "/absolute/path/to/zepa-mcp",
      "args": []
    }
  }
}
```

Requirements: the `zepa` CLI on your `PATH` (the server wraps its
machine-readable commands: `zepa check --json`, `zepa doctor --json`,
`zepa fmt/lint --json`). Check your setup with `zepa doctor --json`.

## What's in this repo

```
skills/     4 agent skills (SKILL.md + references/)
mcp/        Rust MCP server -> zepa-mcp (stdio, 9 tools incl. untrusted-mode zepa_run)
examples/   verified .zp examples copied from the Zepa repo
eval/       20 golden tasks + adversarial/stale-docs suites (measured once, upper bound) + scoring script
tools/      skill lint + code-block extractor + MCP docs snapshot generator
```

Every code block in the skills is extracted in CI and checked, so the
examples agents copy are examples that compile. The MCP server's
bundled offline docs (`mcp/data/docs.json`) are generated from the
skills by `tools/generate_docs_snapshot.py` — never edit that file by
hand; CI fails if it drifts from `skills/`.

## Links

- Zepa language: https://github.com/hidecard/zepa
- Docs (EN + MM, 23 lessons): https://zepalang-dev.github.io/Zepa-Docs/
- Zepa Web docs: https://zepalang-dev.github.io/zepa-web-docs/site/
- Package registry index: https://zepalang-dev.github.io/zepa-packages/index.json
- Zepa Studio (try in browser): https://zepalang-dev.github.io/zepa-studio/
- Org: https://github.com/ZepaLang-Dev

## Contributing

Issues and PRs welcome. Two rules: never document syntax, builtins or
packages that do not exist in the pinned Zepa version, and every code
example must pass `zepa check`. Run the local checks before pushing:

```bash
python3 tools/lint_skills.py
python3 tools/extract_code_blocks.py
python3 tools/generate_docs_snapshot.py --check
```

Full guide: [CONTRIBUTING.md](CONTRIBUTING.md) — how to add/fix a
skill, the verification rule, eval contributions and the PR flow.

## Other agents & pages

- **Cursor / Codex / Windsurf:** ready-made exports in
  [`dist-formats/`](dist-formats/) (generated from `skills/`,
  CI drift-checked).
- **Zepa Doctor:** https://zepalang-dev.github.io/zepa-skills/doctor.html
- **Eval leaderboard:** https://zepalang-dev.github.io/zepa-skills/eval-leaderboard.html

## Community

- **Contribute:** [CONTRIBUTING.md](CONTRIBUTING.md) ·
  [Code of Conduct](CODE_OF_CONDUCT.md)
- **Report a bug / request a skill:**
  [Issues](https://github.com/ZepaLang-Dev/zepa-skills/issues/new/choose)
  (templates ask for your Zepa version and `zepa check --json` output)
- **Questions & ideas:**
  [Discussions](https://github.com/ZepaLang-Dev/zepa-skills/discussions)
- **Language itself:** [Zepa repo](https://github.com/hidecard/zepa) ·
  [Docs](https://zepalang-dev.github.io/Zepa-Docs/)

## License

MIT — see [LICENSE](LICENSE). မြန်မာဘာသာ: [README_MM.md](README_MM.md)
