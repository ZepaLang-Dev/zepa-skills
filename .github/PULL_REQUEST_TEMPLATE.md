<!--
Thanks for contributing. One topic per PR. Read CONTRIBUTING.md first —
especially the verification rule: every Zepa code block in the skills
must pass `zepa check` on the pinned Zepa version (currently v2.14.0),
enforced by the CI docs-drift gate.
Tick only what you actually ran. An unticked box with a reason is fine;
a ticked box you didn't run is not.
-->

## What does this PR change?

<!-- Skill fix / new skill / MCP / eval / docs. Link the issue it fixes. -->

Fixes #

## Why?

<!-- The wrong output, failed check, or coverage gap this addresses.
     Paste the prompt + agent output + diagnostic if a skill taught
     wrong Zepa. -->

## Verification

- [ ] Every Zepa code block I added or changed passes `zepa check --json`
      on the pinned version (state version + output below)
- [ ] `python3 tools/lint_skills.py skills --strict` passes
- [ ] `python3 tools/extract_code_blocks.py skills --out extracted-blocks --strict`
      passes, and extracted blocks + `examples/*.zp` check green locally
- [ ] Docs-drift gate implications considered: no block needs a named
      exclusion in `ci.yml` (or the exclusion + reason is in this PR)
- [ ] If `mcp/` changed: `cargo build` + `cargo test` pass
      (manifest `mcp/Cargo.toml`)
- [ ] If `eval/` changed: `eval/tasks.json` is valid JSON,
      `python3 eval/score.py --list` runs, and any reported numbers
      publish with-skills **and** without-skills (first-try kept
      separate from after-fix-loop)
- [ ] Eval task added/updated if this adds a skill or new coverage
      (or explained why not below)

Verification output (versions + results, not just "passed"):

```text
zepa --version:
lint:
extract + check:
cargo test / eval (if applicable):
```

## Honest-claims check

- [ ] Nothing documented here is absent from the pinned Zepa release;
      master-only features are labelled version-gated with their version
- [ ] No claim in this PR (README, skills, numbers) goes beyond what
      was actually run/verified; limits (platform, sandbox, gate scope)
      are stated where relevant
- [ ] Changed numbers (version, package/tool counts) are updated on
      every surface that repeats them (README, README_MM, skills, eval)

## Notes for the reviewer

<!-- Anything unverified, platform-specific (Linux/Windows; macOS
     pending), or deliberately left for a follow-up. -->
