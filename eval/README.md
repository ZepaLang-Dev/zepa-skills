# Eval — do the skills actually help?

20 golden tasks (`tasks.json`) across core language, small apps,
debugging, project/package workflow, Zepa Web, and migration.
Prompts describe behavior only — never syntax or APIs — so invented
syntax surfaces as compiler failures instead of being prompted in.

## Method

1. Run each prompt with an agent **without** the skills installed.
   Save each produced program as `out-without/<task-id>.zp`.
2. Run the same prompts **with** the skills (and MCP) installed.
   Save as `out-with/<task-id>.zp`.
3. Score both with the real compiler:

```bash
python3 eval/score.py --results out-without/
python3 eval/score.py --results out-with/
python3 eval/score.py --list          # see the 20 prompts
```

Scoring runs `zepa check --json <file>` per file (single-file check
is supported with `--json`). Record first-try results separately from
after-fix-loop results; do not merge them into one number.

## Honest limits of the scorer

- **No `zepa` binary = UNVERIFIED**, exit code 3. The script never
  reports a pass it did not run.
- **Invented-API count is measured, name-level only.** The scorer
  extracts documented callables from `skills/*/SKILL.md` and
  `skills/*/references/*.md` (call forms, whole-span names, slash
  lists, ```zepa blocks) plus the 79 registry package names for
  `import "name"` checks, then reports per-file distinct called
  names not in that set (`.push(...)`-style method calls count;
  names defined in the solution do not). It is a lower bound:
  a documented name with a wrong signature/form is not counted
  (check diagnostics cover that), and whole-span extraction is
  permissive. `http_serve` calls are reported as version-gated
  (v2.15, not v2.14.0), not invented. Invented findings do not
  change the exit code.
- Missing files count as not attempted, never as passes.
- Passing `zepa check` proves the code type-checks, not that it does
  what the prompt asked. A human (or a run-and-compare step) still
  judges behavior. The MCP run tool executes only in untrusted mode, so behavior
  judging stays manual for now.

Publish both numbers (with / without skills) or neither.
