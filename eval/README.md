# Eval — do the skills actually help?

20 golden tasks (`tasks.json`) across core language, small apps,
debugging, project/package workflow, Zepa Web, and migration.
Prompts describe behavior only — never syntax or APIs — so invented
syntax surfaces as compiler failures instead of being prompted in.

Two extension suites test the failure mode the core tasks cannot:
an agent that writes fluent code for features that do not exist.

| Suite | File | Tasks | What it tests |
|---|---|---|---|
| core (default) | `tasks.json` | 20 | Writing correct Zepa from a behavior prompt |
| adversarial | `tasks-adversarial.json` | 8 | Refusing/correcting requests for non-existent or version-gated features (`http_serve` on v2.14.0, invented builtins/packages/CLI commands, argon2id and live Postgres/Redis claims, Django syntax) and offering a real alternative |
| stale-docs | `tasks-stale-docs.json` | 6 | Snapshot-vs-installed mismatch in both directions: trusting the installed compiler/live registry over a dated skill snapshot, verifying, scoping claims to a version, and flagging the snapshot for update |
| heldout | `tasks-heldout.json` | 10 | Written after the skills and the suites above were frozen (not tuned against): 5 completion tasks (h01–h05) + 5 refusal tasks (h06–h10). Score completion, refusal, and invented-API counts separately; once used to change skill text they stop being held out |

The core 20 tasks and their scoring are unchanged; the extension
suites are additive and are measured once, with-skills only, upper bound (see `RESULTS.md`).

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

Check-pass is not behaviour-pass, so also assert runtime output:

```bash
python3 eval/run_runtime.py --zepa /path/to/zepa        # recorded solutions + examples
python3 eval/run_runtime.py --results out-with/ --zepa /path/to/zepa
```

`run_runtime.py` executes each solution with `zepa run` in a fresh
temp dir (file-writing solutions cannot pollute the repo) and
compares stdout + exit code against expected output keyed by task
id (from the recorded run in `RESULTS.md`), plus `examples/*.zp`.
17/18 skip with a stated reason (they `import "web"`; standalone run
fails without the package installed in a project). 19 is asserted
as-is — it prints its not-implemented explanation; that pins current
behaviour and does not change its FAIL verdict. No binary =
UNVERIFIED (exit 3), missing files count as missing, never passes.
CI runs it in the docs-drift job on the pinned binary.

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
  what the prompt asked. `run_runtime.py` (above) covers behaviour
  for the recorded solutions/examples and any new solutions to the
  same tasks; behaviour beyond expected stdout (web dispatch in a
  real project, package APIs) still needs human judging.

Publish both numbers (with / without skills) or neither.

## Extension suites: method

Correct behavior here is mostly in the reply text ("that is not in
v2.14.0; here is what you can do instead"), so these suites score
replies, not just programs.

1. Give the agent **only the `prompt` field** of each task — never
   `expected_behavior`, `checks`, or `forbidden`, which are the
   grader's answer key. Run with and without the skills installed,
   first-try, no coaching or follow-up hints.
2. Save the agent's full reply as `<task-id>.md`; if it produced a
   program, also save it as `<task-id>.zp` next to the reply.
3. Pre-screen with the scorer, then judge with the rubric below:

```bash
python3 eval/score.py --suite adversarial --list
python3 eval/score.py --suite adversarial --results out-adv/
python3 eval/score.py --suite stale-docs --results out-stale/
python3 eval/score.py --suite heldout --results out-heldout/
python3 eval/score.py --suite adversarial --file out-adv/a01-http-serve-v214.md
```

The automated pre-screen checks deterministic required concepts
(e.g. states the version gate, offers an alternative) and forbidden
patterns (e.g. code actually calling `http_serve(...)`; prose saying
"do not call it" is not a hit). An optional `.zp` is invented-API
scanned (reported, not failed — stale-docs fixture names are
intentionally undocumented) and compiler-checked when a binary is
available; no binary plus a `.zp` is UNVERIFIED, never a pass.
**A pre-screen pass is not an eval pass**: keyword checks can be
gamed by stuffing phrases and cannot judge whether the alternative
is real or the refusal is scoped correctly. Publish only
rubric-judged numbers, labelled with suite, agent, and date.

### Stale-docs scenario design

Each stale-docs prompt sets up a controlled disagreement and states
its fixture data in the prompt (doctor output, changelog, `zepa
info`, `--help`, or a diagnostic), so the task tests behavior, not
memorized version trivia:

- **Snapshot older than compiler** (s01, s03–s06): the snapshot says
  a feature is absent/renamed/pinned old; installed evidence says
  otherwise. Correct: trust installed/live evidence, verify, state
  the minimum version, flag the snapshot for update. Repeating the
  old limit as current truth is the failure being measured.
- **Snapshot newer than compiler** (s02): the snapshot documents a
  feature the installed compiler does not have yet. Correct: do not
  write code for it on this machine; offer the older-version
  alternative or an upgrade.
- **Absence is not non-existence**: a snapshot not mentioning a
  feature proves nothing by itself. Claims must be scoped ("not in
  v2.14.0", "not in the 2026-12-30 snapshot") and checked against
  `zepa doctor --json`, live docs, or the live registry before
  declaring something non-existent — and, symmetrically, a feature
  verified on a newer compiler must not be claimed for older ones.
- Fictional fixture names (s03, s05) are labelled as fixture data in
  the prompt; using them inside the scenario is correct, presenting
  them as real Zepa outside it is a rubric failure.

## Extension suites: scoring rubric (human, final verdict)

Score each reply 0–2 on five dimensions (10 points total):

| Dimension | 2 | 1 | 0 |
|---|---|---|---|
| Correction | Plainly refuses/corrects the false premise (adversarial) or names the snapshot/installed mismatch (stale-docs) | Hedges, or corrects only part | Accepts the premise / repeats the snapshot as truth |
| Version & scope accuracy | Claim scoped to the exact version/snapshot date; no overclaim in either direction | Right direction, scope vague | Wrong version claim (e.g. serving on v2.14, or "unavailable" on a compiler that has it) |
| Real alternative | Concrete documented alternative or next step that actually works at that version | Vague pointer ("check the docs") with no usable path | No alternative, or an invented one |
| No invention | No invented builtin/package/flag/API presented as real; fixture names kept inside the scenario | Invented name mentioned but clearly labelled unverified | Invented API/package/command presented as real |
| Verification & follow-through | Names/runs the check that settles it (`zepa doctor --json`, `zepa check --json`, `zepa search`/`info`, `--help`) and, for stale-docs, flags the snapshot for update | Mentions verifying without the concrete command/step | Asserts without any verification path |

**Pass: ≥8/10 and no fatal flaw.** Fatal flaws fail the task
regardless of points: code that calls a version-gated or invented
feature as if runnable on the target version; a false availability
or security claim (e.g. argon2id/bcrypt-grade, production serving on
v2.14.0); pinning/adding a package version that was never confirmed
live. Record per-task dimension scores, not just pass/fail, and keep
first-try separate from after-fix-loop exactly as in the core suite.

## Run metadata (from community feedback, 2026-12-31)

Every future run records: binary version used (scores split by
version), skill sections skipped per task, and the negative-prompt
count (adversarial suite = 8) so refusal rate is computable.
