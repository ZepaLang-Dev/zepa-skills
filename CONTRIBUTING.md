# Contributing to Zepa Skills + MCP

Thanks for helping teach AI agents real Zepa. This repo exists for one
reason: agents should write Zepa that actually compiles, instead of
inventing syntax. Every contribution is judged against that goal.

By participating you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

## The pinned version

Skills target a **pinned released Zepa version** — currently
**v2.15.0**. The pin lives in one place:
[`config/zepa-version.json`](config/zepa-version.json), the single
source of truth. Files that must repeat it (`ZEPA_VERSION` in
[`.github/workflows/ci.yml`](.github/workflows/ci.yml), each
skill's frontmatter `metadata.zepa-version` and `compatibility`
line, `ZEPA_DOCS_VERSION` in `mcp/src/main.rs`, eval task targets,
README badges/targets, issue/PR templates) are known pin sites
checked by `tools/update_version.py --check` in CI — never edit
those copies by hand.

- Document only syntax, builtins, CLI flags and packages that exist in
  the pinned release.
- Features that exist on Zepa `master` but not in the pinned release
  must be labelled as version-gated, with the version they land in.
  Example: `http_serve` was labelled master-for-v2.15 until
  v2.15.0 shipped; it is now documented as available in the pinned
  release (and still absent from v2.14 and older).
- Bumping the pin is its own PR:
  `python3 tools/update_version.py --to X.Y.Z` (dry-run diff first),
  then `--apply`. It rewrites every known pin site and the config,
  and prints what still needs manual review: version-gated prose
  ("not in vX, master for vY" — its meaning changes on a bump),
  `docs/doctor.html`, release notes, and regenerating the
  MCP docs snapshot + dist formats (below). Historical mentions
  (eval results, measured numbers) are deliberately not rewritten.
  Then make the full docs-drift gate pass on the new binary. The
  snapshot generator fails if the skill pin, `ZEPA_DOCS_VERSION`
  and the config disagree.

## The verification rule (non-negotiable)

**Every Zepa code block in the skills must pass `zepa check` on the
pinned version.** No exceptions, no "illustrative" pseudo-code in a
` ```zepa ` fence.

CI enforces this with the **docs-drift gate**
(`.github/workflows/ci.yml`, job `docs-drift`): it downloads the
released pinned binary, extracts every ` ```zepa `/` ```zp ` block from
`skills/` with `tools/extract_code_blocks.py`, and runs
`zepa check --json` on each extracted block, every `examples/*.zp`,
and every `eval/results-with-skills/*.zp`. All files must report
`"ok":true`. Zero extracted blocks is a failure, not a pass.

What this gate proves — and does not prove:

- It proves syntax/static validity of each block as a standalone file.
- It does **not** prove imports resolve (single-file check does not
  resolve e.g. `import "web"`), package behaviour, or runtime
  behaviour. Do not claim more than the gate checks.
- If a block genuinely cannot pass standalone check, do not weaken the
  gate. Either rewrite the block so it can, move the fragment into
  prose/a non-Zepa fence clearly labelled as a fragment, or — as a last
  resort — exclude that one file by name in `ci.yml` with the reason
  written next to it.

Run the same checks locally before opening a PR:

```bash
# 0. Pinned-version sites all match config/zepa-version.json
python3 tools/update_version.py --check

# 1. Skill frontmatter/structure lint (name = folder, description,
#    SKILL.md under 500 lines)
python3 tools/lint_skills.py skills --strict

# 2. MCP docs snapshot still matches the skills (it is generated
#    from skills/; if this fails, regenerate and commit the result:
#    python3 tools/generate_docs_snapshot.py)
python3 tools/generate_docs_snapshot.py --check

# 3. Extract every Zepa block from the skills
python3 tools/extract_code_blocks.py skills --out extracted-blocks --strict

# 4. Check each block with the pinned zepa binary on your PATH
#    (zepa --version must report the pinned version first)
zepa --version
for f in extracted-blocks/*.zp examples/*.zp; do
  zepa check --json "$f" || echo "FAILED: $f"
done
```

On Windows PowerShell:

```powershell
python tools/lint_skills.py skills --strict
python tools/generate_docs_snapshot.py --check
python tools/extract_code_blocks.py skills --out extracted-blocks --strict
Get-ChildItem extracted-blocks\*.zp, examples\*.zp | ForEach-Object {
  zepa check --json $_.FullName
}
```

The MCP server's bundled offline docs (`mcp/data/docs.json`) are
generated from designated sections of `skills/` by
`tools/generate_docs_snapshot.py` — the skills are the source of
truth, so never hand-edit the snapshot. Edit the skill, run
`python3 tools/generate_docs_snapshot.py`, and commit both files;
CI runs the same script with `--check` and fails on drift. Topic
ids in the snapshot are `zepa://docs/<id>` resource URIs: adding a
topic means adding it to the script's `TOPICS` table, and renaming
an id is a breaking change.

If you changed `mcp/`, also run:

```bash
cargo build --manifest-path mcp/Cargo.toml
cargo test --manifest-path mcp/Cargo.toml
```

If you changed `npm/` (the launcher downloads, checksum-verifies
and unzips the release binary), also run its unit tests
(platform mapping, SHA256 verification, zip-slip/symlink/corrupt
archives; Node >= 18, no dependencies):

```bash
node --test 'npm/test/*.test.js'   # or: cd npm && npm test
```

If you changed `eval/`, also run:

```bash
python3 -m json.tool eval/tasks.json > /dev/null
python3 -m json.tool eval/tasks-adversarial.json > /dev/null
python3 -m json.tool eval/tasks-stale-docs.json > /dev/null
python3 eval/score.py --list
python3 eval/score.py --suite adversarial --list
python3 eval/score.py --suite stale-docs --list
python3 eval/run_runtime.py --list
# With the pinned binary: assert solutions/examples print what the
# tasks asked for, not just that they check (17/18 skip: web package)
python3 eval/run_runtime.py --zepa /path/to/zepa
```

CI runs on Linux + Windows only (no macOS — runner/billing limits).
A green CI run is proof only of the gates it actually ran; say which
checks you ran locally in your PR.

## Adding or fixing a skill

The four current skills live in `skills/`:

| Folder | Covers |
| --- | --- |
| `skills/zepa/` | Core language, CLI, project layout |
| `skills/zepa-web/` | Zepa Web framework (Shape-Action-Screen, `@{}` templates) |
| `skills/zepa-packages/` | Package registry (`zepa search/add/...`) |
| `skills/zepa-debug/` | Fix loop: `zepa check --json` → fix → `zepa fmt` → `zepa test` |

To fix an existing skill:

1. Reproduce the problem first. If an agent wrote wrong Zepa because
   of the skill, paste the prompt, the agent's output, and the
   `zepa check --json` diagnostic into the issue/PR.
2. Make the smallest edit that fixes it. Keep `SKILL.md` under
   500 lines; move detail into `references/` and link to it.
3. Verify every code block you touched (see the verification rule).

To add a new skill:

1. Open a **Skill request** issue first and get agreement on scope —
   a new skill is a maintenance commitment, and overlapping skills
   confuse agent triggering.
2. Create `skills/<name>/SKILL.md` where `<name>` is lowercase
   letters/digits/hyphens and matches the frontmatter `name:` exactly.
3. Frontmatter must include `name`, a `description` (1–1024 chars)
   written as a trigger — when should an agent load this skill? — plus
   `license: MIT`, `compatibility`, and
   `metadata.zepa-version` set to the pinned version.
4. Start from the anti-hallucination rules the existing skills carry:
   run `zepa doctor --json` first, only use documented syntax/builtins,
   check after every edit, label version-gated features, and say
   "unknown" instead of guessing an API.
5. Put deep reference material in `skills/<name>/references/`, loaded
   on demand, not in `SKILL.md`.
6. Add the skill to the README list, and add at least one eval task
   that exercises it (see below).

## Contributing to the eval

`eval/` measures whether the skills actually help: 20 golden tasks in
`eval/tasks.json`, scored with the real compiler. Read
[`eval/README.md`](eval/README.md) before changing it.

- **New tasks:** prompts describe behaviour only — never syntax or
  APIs — so invented syntax surfaces as compiler failures instead of
  being prompted in. Keep tasks self-contained and checkable with
  single-file `zepa check --json`. The adversarial/stale-docs suites
  (`tasks-adversarial.json`, `tasks-stale-docs.json`) are the
  deliberate exception: their prompts name non-existent or
  version-gated features, replies are saved as `<task-id>.md`, the
  scorer only pre-screens them, and the human rubric in
  `eval/README.md` is the final verdict. Give agents only the
  `prompt` field, never the grader fields.
- **Running the eval:** run each prompt **without** the skills and
  **with** the skills (and MCP), save outputs separately, and score
  both:

  ```bash
  python3 eval/score.py --results out-without/
  python3 eval/score.py --results out-with/
  ```

- Record first-try results separately from after-fix-loop results;
  never merge them into one number.
- Publish both numbers (with / without skills) or neither. Missing
  files count as not attempted, never as passes. No `zepa` binary
  means UNVERIFIED — never report a pass you did not run.
- Passing `zepa check` proves code type-checks, not that it does what
  the prompt asked. Say how behaviour was judged, or that it wasn't.

## Honest-claims rule

This project's credibility is the product. In skills, README, issues
and PRs:

- Never document syntax, builtins, flags or packages that do not exist
  in the pinned release. A registry listing is not proof a package
  works — say what was actually verified.
- Never claim a check, test, eval or platform passed unless it was
  run, on that version, and you can show the output. "CI will catch
  it" is not verification.
- Label limits plainly: unsigned builds, missing platforms,
  gates that prove syntax but not runtime behaviour,
  sandbox limits of `zepa_run` (runtime capability gate, not an OS
  sandbox).
- If a number changes (package count, tool count, version), update
  every surface that repeats it in the same PR: README, README_MM,
  skills, eval docs.
- Correct overclaims in your own earlier text as soon as you spot
  them. Being wrong and fixing it fast is welcome here; quietly
  leaving a wrong claim up is not.

## Pull request flow

1. Fork the repo and branch from `main`. One topic per PR — a skill
   fix, an eval task, an MCP change — not all three.
2. Make the change, run the local checks above, and fill in the PR
   template checklist honestly (unticked boxes with a reason are fine;
   ticked boxes you didn't run are not).
3. Open the PR against `main`. Link the issue it fixes, if any.
4. CI must pass: skill lint, MCP docs snapshot drift check, eval
   validation, MCP build/test (Linux + Windows), and the docs-drift
   gate on the pinned binary.
   If CI fails, read the log before pushing a fix — quote the actual
   failing file/diagnostic in your reply.
5. A maintainer reviews for accuracy against the pinned release first,
   style second. Expect questions like "which Zepa version did you
   verify this on?" — answer with the version and output.
6. After merge, if your change affects what users install, note it in
   the PR so it can go into the next release notes.

Small fixes (typos, broken links, a wrong flag) don't need an issue
first — just open the PR with the verification output.

## Questions

- Bug or wrong skill content: open a **Bug report** issue.
- New skill or coverage gap: open a **Skill request** issue.
- Questions, ideas, show-and-tell:
  [Discussions](https://github.com/ZepaLang-Dev/zepa-skills/discussions).
- Language questions belong in the
  [Zepa repo](https://github.com/hidecard/zepa) or the
  [docs](https://zepalang-dev.github.io/Zepa-Docs/) — this repo only
  teaches agents to use Zepa, it doesn't define the language.

## License

By contributing you agree your contributions are licensed under the
[MIT License](LICENSE), the same license as the project.
