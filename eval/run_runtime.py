#!/usr/bin/env python3
"""Run eval solutions + examples and assert their stdout (stdlib only).

`eval/score.py` proves solutions pass `zepa check`; it does not prove
they *do* what the task asked. This runner closes that gap for the
solutions whose behaviour is known: it executes each file with the
real `zepa run` and compares stdout (and exit code) against the
expectations below.

Expectations are exact stdout for `eval/results-with-skills/*.zp`,
taken from the recorded run outputs in eval/RESULTS.md (zepa 2.14.0),
plus `examples/*.zp` (same rendering rules). Two tasks are skipped
with a stated reason, never silently passed:

  - 17-web-route / 18-web-form `import "web"`: standalone `zepa run`
    fails with `module not found: web` (RESULTS.md: PARTIAL). They
    need a project with the web package installed; asserting their
    dispatch output belongs to an in-project run, not this script.

19-sqlite-crud is asserted as-is: it prints its not-implemented
explanation. That pins current behaviour; it does not turn the
recorded FAIL (skills gap) into a pass -- see RESULTS.md.

Each file runs in a fresh temp dir (copied in), so file-writing
solutions (05-json-file, examples/data.zp write profile.json) cannot
pollute the repo or each other. Timeout per file, stdout compared
after normalising CRLF and trailing whitespace per line.

Usage:
  python3 eval/run_runtime.py [--zepa /path/to/zepa] [--json]
  python3 eval/run_runtime.py --results out-with/   # other solution dir
  python3 eval/run_runtime.py --no-examples
  python3 eval/run_runtime.py --list

--results expects <task-id>.zp files; expectations are keyed by task
id, so a different agent's solutions for the same tasks are judged
against the same expected behaviour. A task with no expectation, or
a missing file, is reported (SKIP/MISSING), never passed. Files in
the directory with no known expectation are also reported as SKIP.

Exit codes: 0 all asserted passed, 1 some failed/missing,
2 usage error, 3 zepa binary unavailable (unverified -- nothing ran).
"""

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent

# task id -> expected stdout lines, or ("skip", reason).
EXPECTED = {
    "01-hello-cli": ["Hello, Zepa", "web", "ai", "iot"],
    "02-collections": ["[2, 4, 6, 8, 10]", "90"],
    "03-typed-functions": ["Hello, World", "Hello, Zepa", "8", "24"],
    "04-error-handling": ["5", "Error: division by zero"],
    "05-json-file": ["Zepa"],
    # json() emits sorted keys, no spaces (recorded in RESULTS.md).
    "06-task-summary": ['{"completed":2,"remaining":1,"total":3}'],
    "07-unit-test": ["All tests passed!"],
    "08-notes-cli": ["1. buy milk", "2. write Zepa code",
                     "3. ship it", "Total: 3"],
    "09-expense-ledger": ["Total spent: 10500",
                          "Largest expense: book (8000)"],
    "10-csv-report": ["tea: 1500", "bus: 1000", "book: 8000",
                      "Total: 10500", "Average: 3500"],
    # Tie between "is" and "zepa" (3 each); recorded run prints "is".
    # A solution printing "zepa" is equally correct per the prompt --
    # if that ever happens, accept both here rather than failing it.
    "11-word-count": ["is", "3"],
    "12-fix-type-error": ["12"],
    "13-fix-invented-builtin": ["[1, 2, 3, 5, 8, 9]"],
    "14-project-scaffold": ["Hello, Zepa"],
    "15-add-package": ['{"name":"Zepa","version":"2.14.0"}', "Zepa"],
    "16-package-version-pin": ["Hello from a pinned Zepa project"],
    "17-web-route": ("skip", 'imports the "web" package; standalone '
                             "run fails (module not found: web) -- "
                             "needs an in-project run, see RESULTS.md"),
    "18-web-form": ("skip", 'imports the "web" package; standalone '
                            "run fails (module not found: web) -- "
                            "needs an in-project run, see RESULTS.md"),
    # Pins current behaviour only; task verdict stays FAIL (skills
    # gap) in RESULTS.md until db_* signatures are documented.
    "19-sqlite-crud": ["SQLite CRUD not written: db_* signatures "
                       "are not documented in the skills"],
    "20-migrate-python": ["Hello, World", "Hello, Zepa"],
}

# examples/<stem>.zp -> expected stdout lines.
EXPECTED_EXAMPLES = {
    "collections": ["[2, 4, 6, 8, 10]", "90"],
    "data": ["Zepa", "web, mobile, ai, iot"],
    "default_parameters": ["Hello, World!", "Hello, Zepa.", "8", "24",
                           "username=developer", "role=member",
                           "active=true", "username=admin",
                           "role=administrator", "active=false"],
    "hello": ["Hello, Zepa", "web", "ai", "iot"],
    "modules": ["Module 'greetings' declared with fn hello"],
    "tasks": ['{"completed":2,"remaining":1,"total":3}'],
    "testing": ["All tests passed!"],
}


def normalise(text):
    return [line.rstrip() for line in
            text.replace("\r\n", "\n").replace("\r", "\n").split("\n")
            if line.rstrip() != ""]


def run_one(zepa, path, expected, timeout):
    """Run path in a temp dir; return result dict."""
    with tempfile.TemporaryDirectory(prefix="zepa-runtime-") as tmp:
        local = Path(tmp) / path.name
        shutil.copyfile(path, local)
        try:
            proc = subprocess.run(
                [zepa, "run", str(local)], cwd=tmp,
                capture_output=True, text=True, timeout=timeout)
        except subprocess.TimeoutExpired:
            return {"status": "fail", "reason": f"timeout after {timeout}s",
                    "exit_code": None, "stdout": [], "stderr": ""}
        except OSError as exc:
            return {"status": "fail", "reason": f"could not run: {exc}",
                    "exit_code": None, "stdout": [], "stderr": ""}
    stdout = normalise(proc.stdout)
    ok = proc.returncode == 0 and stdout == expected
    result = {"status": "pass" if ok else "fail",
              "exit_code": proc.returncode, "stdout": stdout,
              "stderr": proc.stderr.strip()[-500:]}
    if not ok:
        result["expected"] = expected
    return result


def collect(zepa, results_dir, include_examples, timeout):
    results = []
    for task_id, expected in EXPECTED.items():
        path = results_dir / f"{task_id}.zp"
        if isinstance(expected, tuple):
            results.append({"id": task_id, "file": str(path),
                            "status": "skip", "reason": expected[1]})
        elif not path.is_file():
            results.append({"id": task_id, "file": str(path),
                            "status": "missing",
                            "reason": "solution file not found"})
        else:
            results.append({"id": task_id, "file": str(path),
                            **run_one(zepa, path, expected, timeout)})
    if results_dir.is_dir():
        for path in sorted(results_dir.glob("*.zp")):
            if path.stem not in EXPECTED:
                results.append({"id": path.stem, "file": str(path),
                                "status": "skip",
                                "reason": "no known expected stdout"})
    if include_examples:
        for stem, expected in EXPECTED_EXAMPLES.items():
            path = ROOT / "examples" / f"{stem}.zp"
            entry = {"id": f"examples/{stem}", "file": str(path)}
            if not path.is_file():
                entry.update(status="missing",
                             reason="example file not found")
            else:
                entry.update(run_one(zepa, path, expected, timeout))
            results.append(entry)
    return results


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--results", default=str(HERE / "results-with-skills"),
                    help="directory of <task-id>.zp solutions "
                         "(default: eval/results-with-skills)")
    ap.add_argument("--no-examples", action="store_true",
                    help="do not also assert examples/*.zp")
    ap.add_argument("--zepa", help="path to zepa binary (default: PATH)")
    ap.add_argument("--timeout", type=int, default=30,
                    help="per-file timeout in seconds (default 30)")
    ap.add_argument("--list", action="store_true",
                    help="list expectations and exit")
    ap.add_argument("--json", action="store_true",
                    help="machine-readable output")
    args = ap.parse_args(argv)

    if args.list:
        for task_id, expected in EXPECTED.items():
            print(f"{task_id}: {expected}")
        for stem, expected in EXPECTED_EXAMPLES.items():
            print(f"examples/{stem}: {expected}")
        return 0

    zepa = args.zepa or shutil.which("zepa")
    if not zepa:
        print("UNVERIFIED: no zepa binary found (PATH or --zepa); "
              "nothing was run", file=sys.stderr)
        return 3
    version = None
    try:
        proc = subprocess.run([zepa, "--version"], capture_output=True,
                              text=True, timeout=30)
        version = (proc.stdout or proc.stderr).strip() or None
    except (OSError, subprocess.TimeoutExpired):
        pass

    results = collect(zepa, Path(args.results),
                      not args.no_examples, args.timeout)
    counts = {}
    for r in results:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    if args.json:
        print(json.dumps({"zepa_binary": zepa, "zepa_version": version,
                          "counts": counts, "results": results},
                         indent=2))
    else:
        for r in results:
            extra = ""
            if r["status"] == "skip":
                extra = f" ({r['reason']})"
            elif r["status"] == "missing":
                extra = f" ({r['reason']})"
            elif r["status"] == "fail":
                extra = (f" exit={r.get('exit_code')} "
                         f"expected={r.get('expected')} "
                         f"got={r.get('stdout')}")
                if r.get("stderr"):
                    extra += f" stderr={r['stderr']!r}"
                if r.get("reason"):
                    extra += f" ({r['reason']})"
            print(f"{r['id']}: {r['status'].upper()}{extra}")
        print(f"runtime: pass {counts.get('pass', 0)}, "
              f"fail {counts.get('fail', 0)}, "
              f"skip {counts.get('skip', 0)}, "
              f"missing {counts.get('missing', 0)} "
              f"(compiler: {version or 'unknown'}, {zepa})")
    return 1 if counts.get("fail") or counts.get("missing") else 0


if __name__ == "__main__":
    sys.exit(main())
