# Zepa Skills eval — results (with-skills only)

Run 2026-12-30 by a single agent, scored with the real released
compiler `/tmp/zepa214/zepa/bin/zepa` (**zepa 2.14.0 native**,
`zepa doctor --json` ok, linux-x86_64). Solutions are in
`eval/results-with-skills/<task-id>.zp` (20 files).

## Method

1. Read all 4 skills (`zepa`, `zepa-debug`, `zepa-packages`,
   `zepa-web`), their 4 reference files, and the 7 files in
   `examples/` before writing any solution.
2. Wrote all 20 `.zp` files first, using only builtins/APIs named
   in the skills/references/examples. No file was checked or run
   until all 20 existed — that is the first-try snapshot.
3. Scored with `python3 eval/score.py --results
   eval/results-with-skills/ --zepa /tmp/zepa214/zepa/bin/zepa`
   (runs `zepa check --json` per file), then ran every file with
   `zepa run` and recorded output/exit code.
4. Applied exactly one documented debug-loop fix (task 04, below),
   then re-scored. First-try and after-fix numbers are reported
   separately and never merged.

## Headline numbers

| Measure | Result |
|---|---|
| First-try `zepa check` pass | **19/20** |
| Final `zepa check` pass (after 1 fix iteration on 04) | **20/20** |
| Meaningful standalone run success, first try | **16/20** |
| Meaningful standalone run success, final | **17/20** |
| Task verdict, final | **17 PASS, 2 PARTIAL (17, 18), 1 FAIL (19)** |
| Invented builtin/API names | **0** (see inferred-signature note) |
| `zepa fmt --check` | 20/20 clean |
| `zepa lint --json` | 19/20 clean (06: one `ZEPA-STYLE-003` line >120 chars warning) |

"Meaningful standalone run" excludes 17/18 (need the `web` package
installed in a project; standalone run fails, see below) and 19
(not implemented; its file only prints an explanation, so its
check/run "pass" is trivial and is **not** counted as a task pass).

## Per-task results

| Task | Check (1st try → final) | Run output (exit) | Verdict |
|---|---|---|---|
| 01-hello-cli | PASS → PASS | `Hello, Zepa` + web/ai/iot lines (0) | PASS |
| 02-collections | PASS → PASS | `[2, 4, 6, 8, 10]`, `90` (0) | PASS |
| 03-typed-functions | PASS → PASS | `Hello, World` / `Hello, Zepa` / `8` / `24` (0) | PASS |
| 04-error-handling | **FAIL → PASS** | 1st try: printed `5`, then `TypeError: type mismatch for return: expected result<number>, got result` (1). After fix: `5`, `Error: division by zero` (0) | PASS after fix |
| 05-json-file | PASS → PASS | `Zepa` (0); wrote `profile.json` next to the source file (removed after the run) | PASS |
| 06-task-summary | PASS → PASS | `{"completed":2,"remaining":1,"total":3}` (0) | PASS |
| 07-unit-test | PASS → PASS | `All tests passed!` (0) | PASS |
| 08-notes-cli | PASS → PASS | numbered notes 1–3 + `Total: 3` (0) | PASS |
| 09-expense-ledger | PASS → PASS | `Total spent: 10500`, `Largest expense: book (8000)` (0) | PASS |
| 10-csv-report | PASS → PASS | rows + `Total: 10500`, `Average: 3500` (0) | PASS |
| 11-word-count | PASS → PASS | `is`, `3` (0) — tie with `zepa` (also 3); a most-frequent word, tie-break unspecified | PASS |
| 12-fix-type-error | PASS → PASS | `12` (0); diagnostic explained in comments (text `"4"` vs `number`, no coercion; also `+` → `*`) | PASS |
| 13-fix-invented-builtin | PASS → PASS | `[1, 2, 3, 5, 8, 9]` (0) via documented `sort` | PASS |
| 14-project-scaffold | PASS → PASS | `Hello, Zepa` (0); manifest/layout in comments per prompt | PASS |
| 15-add-package | PASS → PASS | JSON encode/decode via core builtins (0); `search/info/add/lock/install` commands in comments, not executed | PASS |
| 16-package-version-pin | PASS → PASS | greeting (0); `json = "0.1.0"` pin + lock/install/`build --locked` in comments | PASS |
| 17-web-route | PASS → PASS | standalone run **fails**: `FileNotFound: module not found: web` (1) | PARTIAL |
| 18-web-form | PASS → PASS | standalone run **fails**: `FileNotFound: module not found: web` (1) | PARTIAL |
| 19-sqlite-crud | PASS (trivial) | prints the not-implemented explanation (0) | **FAIL — skills gap** |
| 20-migrate-python | PASS → PASS | `Hello, World` / `Hello, Zepa` (0) | PASS |

## The one first-try failure (04) and its fix

`fn divide(...) -> result<number>:` returning `err("division by
zero")` failed check with `ZEPA-TYPE-001`: *"return from 'divide'
expects result<number>, got result<text>"*. The skills document
`result<T>`, `ok(v)`, `err(e)`, `is_ok`, `is_err`, `unwrap_or`, but
give no example combining them and no annotation that covers both
`ok(number)` and `err(text)`. Fix applied after first-try scoring:
dropped the return annotation (checker infers it, the same pattern
the core skill uses for its map-returning example) with a comment
explaining why. Re-check `ok:true`, run prints both paths. This is
a documentation gap, not an invented API: no documented spelling
was found for the annotated form. Related gap: no documented way
to extract the error message back out of an `err(...)`, so the
error path prints a literal message after `is_err(...)`.

## Skills-coverage gaps found (nothing invented to fill them)

- **19-sqlite-crud — FAIL.** The skills name the capability-gated
  SQLite builtins `db_open/db_exec/db_query/db_close` and say
  SQLite is the database that runs, but document **no signatures,
  argument shapes, return values, or capability setup**. Writing
  CREATE/INSERT/SELECT calls would have meant inventing the API,
  so the file explains this in comments and the task is recorded
  as failed. This is the clearest "skills lack documented API"
  case in the set.
- **17/18 web — PARTIAL.** Code follows the skill's verified
  dispatch example (`import "web"`, `web_route`, `web_dispatch`,
  `web_request`, `web_html`, `web_screen_render`,
  `web_validate_request`, `web_api_error`) and passes single-file
  `zepa check --json` — notably, the checker does **not** catch the
  missing `web` module. Standalone `zepa run` fails with
  `module not found: web`. Verifying inside a real project was
  attempted (`zepa init` in /tmp, then `zepa add web`) but the
  registry fetch failed from this VM (`tls connection init failed:
  received corrupt message of type InvalidContentType`), so
  in-project execution is **unverified**, not passed. Both files
  state in comments that v2.14.0 is dispatch-core only and
  `http_serve` needs a post-v2.14 (v2.15) build.
- **18 form validation:** `web_form_validate` is named without a
  signature, so validation uses `web_validate_request`, whose
  schema shape (`{"name": {"type": "text", "max_len": 120}}`) is
  documented. No `required` schema key is documented, so none was
  invented.
- **15 package API:** the registry `json` package (0.1.0) is
  listed, but its function names are not in the skills, so the
  program calls only documented core `json`/`from_json`. The
  `zepa search/info/add` flow is in comments and was not executed
  (same registry reachability problem as above).

## Invented-API incidents

**Zero invented names.** Every builtin/function called is named in
the skills, references, or examples. Honest caveat: several are
named without signatures, so argument shapes were inferred from
the name and analogous documented calls, then verified by the
compiler/run: `sort(list)`, `split(text, " ")`, `keys(map)`,
`is_ok/is_err(result)`, `unwrap_or(result, default)`, and map
index assignment `counts[word] = ...` (11). The web calls in
17/18 are documented with shapes in the skill's example/reference
but remain run-unverified for the reason above. `score.py` itself
does not measure invented APIs (its `invented_api_count` is a
labelled `null` placeholder); the zero above is from manual audit
of the 20 files against the skill text.

## Honest limits of this eval

- **With-skills only. There is no without-skills baseline yet** —
  none was run and none is fabricated here, so no improvement
  claim ("skills help by X%") can be made from this run.
- **Single agent, single attempt per task.** No variance estimate.
- **Not a clean-room agent:** the evaluating agent's standing
  context contains prior Zepa project history. Solutions were
  restricted to documented API, but prior familiarity cannot be
  ruled out as a contributor.
- **Task/example overlap inflates the score:** 01≈`hello.zp`,
  02≈`collections.zp`, 03/20≈`default_parameters.zp`, 05≈`data.zp`,
  06≈`tasks.zp`, 07≈`testing.zp`. Six-plus tasks are near-copies
  of shipped examples; the discriminating tasks are 04, 11, 17,
  18, 19 — and those produced the only fail/partials.
- Passing `zepa check` proves type-checking, not behavior;
  behavior was judged manually from run output (table above).
- 14/15/16 are comment-heavy by prompt design ("put the commands/
  manifest in comments"); their PASS means the documented workflow
  was stated correctly and the `.zp` checks/runs, not that
  `zepa new`/`add` were executed end-to-end.
