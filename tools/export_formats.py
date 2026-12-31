#!/usr/bin/env python3
"""Export skills/*/SKILL.md (+ references) to Cursor/Codex/Windsurf.

The Agent Skills under skills/ are the source of truth. Editors and
agents that do not read SKILL.md get generated copies under
dist-formats/, laid out so each format can be copied into a Zepa
project as-is:

  dist-formats/cursor/.muse/rules/<skill>.mdc   Cursor project rules
  dist-formats/codex/AGENTS.md                    Codex instructions
  dist-formats/windsurf/.windsurfrules            Windsurf rules
  dist-formats/README.md                          install notes

Each skill body is copied verbatim; only the frontmatter is
translated (Cursor .mdc frontmatter carries the skill description
for agent-requested rules plus .zp globs for auto-attach) and a
generated-file banner is added. The Codex file wraps all skills in
one marked section (BEGIN/END GENERATED comments) so it can either
be used as a project's AGENTS.md or pasted into an existing one.

Each skill's references/*.md files are inlined after its body,
appended under a "References" heading (one sub-heading per file,
sorted by name), so pointers to `references/...` inside a skill
body resolve within the exported file itself. Reference text is
verbatim except its headings are demoted to nest under that
sub-heading (fenced code blocks are left untouched).

dist-formats/ is fully generated: do not edit or add files there.
To change what any format teaches, edit the skill, then regenerate
and commit both:

  python3 tools/export_formats.py           # rewrite dist-formats/
  python3 tools/export_formats.py --check   # CI: fail on drift

The output is deterministic (no timestamp, skills sorted by name):
regenerating an unchanged tree is a no-op, so --check is a pure
drift test. --check also fails on missing or unexpected files
under dist-formats/; a normal run prunes unexpected files there.

Exit codes: 0 ok / no drift, 1 drift or generation error,
2 usage error. Stdlib only.
"""

import argparse
import difflib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SKILLS = ROOT / "skills"
DEFAULT_OUT = ROOT / "dist-formats"

NAME_RE = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")

# Cursor auto-attach globs per skill. Unknown future skills fall
# back to .zp sources, which is where every current skill applies.
CURSOR_GLOBS = {
    "zepa": "**/*.zp",
    "zepa-debug": "**/*.zp",
    "zepa-packages": "**/zepa.toml",
    "zepa-web": "**/*.zp",
}
DEFAULT_GLOBS = "**/*.zp"


class ExportError(Exception):
    pass


def parse_skill(path):
    """Return dict(name, description, fields, metadata, body).

    Minimal YAML subset, same as tools/lint_skills.py: top-level
    `key: value` lines, quoted values, folded/literal block scalars,
    plus one indent level under `metadata:`.
    """
    text = path.read_bytes().decode("utf-8").replace("\r\n", "\n")
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        raise ExportError(f"{path}: missing YAML frontmatter")
    end = None
    for i in range(1, len(lines)):
        if lines[i].strip() == "---":
            end = i
            break
    if end is None:
        raise ExportError(f"{path}: frontmatter not closed")

    fields = {}
    metadata = {}
    i = 1
    while i < end:
        line = lines[i]
        i += 1
        if not line.strip() or line.startswith("#"):
            continue
        if line.startswith((" ", "\t")):
            continue  # nested line; handled with its parent below
        if ":" not in line:
            continue
        key, _, value = line.partition(":")
        key, value = key.strip(), value.strip()
        if value in (">", "|", ">-", "|-"):
            block = []
            while i < end and (lines[i].startswith((" ", "\t"))
                               or not lines[i].strip()):
                block.append(lines[i].strip())
                i += 1
            value = " ".join(b for b in block if b)
        elif value == "":
            # Nested mapping (metadata:): collect indented key: value.
            nested = {}
            while i < end and (lines[i].startswith((" ", "\t"))
                               or not lines[i].strip()):
                sub = lines[i].strip()
                i += 1
                if ":" in sub and not sub.startswith("#"):
                    skey, _, svalue = sub.partition(":")
                    nested[skey.strip()] = svalue.strip().strip("\"'")
            if key == "metadata":
                metadata = nested
            fields[key] = value
            continue
        fields[key] = value.strip("\"'")

    name = fields.get("name", "")
    description = fields.get("description", "")
    if not NAME_RE.match(name):
        raise ExportError(f"{path}: bad or missing skill name {name!r}")
    if name != path.parent.name:
        raise ExportError(
            f"{path}: name {name!r} != folder {path.parent.name!r}")
    if not description:
        raise ExportError(f"{path}: missing description")

    body = "\n".join(lines[end + 1:]).strip("\n")
    if not body.strip():
        raise ExportError(f"{path}: empty skill body")
    return {
        "name": name,
        "description": description,
        "fields": fields,
        "metadata": metadata,
        "body": body + "\n",
        "source": f"skills/{name}/SKILL.md",
        "references": load_references(path.parent, name),
    }


def load_references(skill_dir, name):
    """Return [{file, source, text}] for references/*.md, sorted.

    A skill without a references/ folder (or with no .md files in
    it) simply exports without a References section.
    """
    references = []
    for path in sorted((skill_dir / "references").glob("*.md")):
        text = path.read_bytes().decode("utf-8").replace("\r\n", "\n")
        text = text.strip("\n")
        if not text.strip():
            raise ExportError(f"{path}: empty reference file")
        references.append({
            "file": path.name,
            "source": f"skills/{name}/references/{path.name}",
            "text": text + "\n",
        })
    return references


def load_skills(skills_dir):
    paths = sorted(skills_dir.glob("*/SKILL.md"))
    if not paths:
        raise ExportError(f"no skills/*/SKILL.md under {skills_dir}")
    skills = [parse_skill(p) for p in paths]
    skills.sort(key=lambda s: s["name"])
    return skills


def banner(skill):
    sources = skill["source"]
    if skill["references"]:
        sources += " + " + ", ".join(
            ref["source"] for ref in skill["references"])
    return (
        f"<!-- Generated by tools/export_formats.py from "
        f"{sources} — do not edit here; edit the skill "
        f"and re-run the exporter. -->"
    )


HEADING_RE = re.compile(r"^(#{1,6})(\s+.*)$")
FENCE_RE = re.compile(r"^\s*(```+|~~~+)")


def demote_headings(text, levels):
    """Shift ATX headings down `levels` (capped at h6), leaving
    fenced code blocks untouched."""
    out = []
    fence = None
    for line in text.splitlines():
        marker = FENCE_RE.match(line)
        if marker:
            token = marker.group(1)
            if fence is None:
                fence = token
            elif token[0] == fence[0] and len(token) >= len(fence):
                fence = None
            out.append(line)
            continue
        heading = HEADING_RE.match(line) if fence is None else None
        if heading:
            depth = min(6, len(heading.group(1)) + levels)
            line = "#" * depth + heading.group(2)
        out.append(line)
    return "\n".join(out) + "\n"


def render_references(skill, level):
    """The skill's references/*.md inlined under a References
    heading at `level` ('' when the skill has none)."""
    if not skill["references"]:
        return ""
    parts = [
        "#" * level + " References",
        "",
        f"Inlined from `skills/{skill['name']}/references/` in the "
        f"zepa-skills repo: pointers to `references/...` above refer "
        f"to the matching file below.",
        "",
    ]
    for ref in skill["references"]:
        parts += [
            "#" * (level + 1) + f" `references/{ref['file']}`",
            "",
            # File heading is level+1, so the reference's own h1
            # lands at level+2.
            demote_headings(ref["text"], level + 1),
        ]
    return "\n".join(parts)


def skill_content(skill, references_level):
    """Skill body verbatim plus its inlined references."""
    references = render_references(skill, references_level)
    if not references:
        return skill["body"]
    return (skill["body"] + "\n" + references).rstrip("\n") + "\n"


def meta_lines(skill):
    """Frontmatter facts that have no native slot in the target
    format, kept as visible lines so no content is lost."""
    lines = []
    if skill["fields"].get("compatibility"):
        lines.append(f"Compatibility: {skill['fields']['compatibility']}")
    meta = ", ".join(f"{k} {v}" for k, v in sorted(skill["metadata"].items()))
    if meta:
        lines.append(f"Skill metadata: {meta}.")
    if skill["fields"].get("license"):
        lines.append(f"License: {skill['fields']['license']}.")
    return lines


def render_cursor(skill):
    globs = CURSOR_GLOBS.get(skill["name"], DEFAULT_GLOBS)
    parts = [
        "---",
        f"description: {json.dumps(skill['description'], ensure_ascii=False)}",
        f"globs: {globs}",
        "alwaysApply: false",
        "---",
        "",
        banner(skill),
        "",
    ]
    meta = meta_lines(skill)
    if meta:
        parts += meta + [""]
    parts.append(skill_content(skill, references_level=2))
    return "\n".join(parts)


def render_combined(skills, title, intro, markers=False):
    """One file holding every skill (Codex AGENTS.md, Windsurf)."""
    parts = []
    if markers:
        parts += [
            "<!-- BEGIN GENERATED: zepa-skills "
            "(tools/export_formats.py) -->",
            "",
        ]
    parts += [f"# {title}", "", intro, ""]
    for skill in skills:
        parts += [
            f"## Skill: {skill['name']}",
            "",
            banner(skill),
            "",
            f"> {skill['description']}",
            "",
        ]
        meta = meta_lines(skill)
        if meta:
            parts += meta + [""]
        # References nest one level under "## Skill: <name>".
        parts += [skill_content(skill, references_level=3), ""]
    if markers:
        parts += [
            "<!-- END GENERATED: zepa-skills "
            "(tools/export_formats.py) -->",
            "",
        ]
    return "\n".join(parts).rstrip("\n") + "\n"


def render_readme(skills):
    names = ", ".join(f"`{s['name']}`" for s in skills)
    cursor_files = "\n".join(
        f"- `cursor/.muse/rules/{s['name']}.mdc`" for s in skills)
    reference_files = "\n".join(
        f"- `{s['name']}`: "
        + ", ".join(f"`references/{r['file']}`"
                    for r in s["references"])
        for s in skills if s["references"])
    return f"""# Zepa skills — editor/agent format exports

Generated by `tools/export_formats.py` from `skills/*/SKILL.md`
and `skills/*/references/*.md`
({names}). Do not edit anything in `dist-formats/` by hand; edit
the skill and re-run `python3 tools/export_formats.py`
(`--check` fails CI if these files drift from `skills/`).

## Install into a Zepa project

- **Cursor** — copy the rule files into your project's
  `.muse/rules/` folder:
{cursor_files}
- **Codex** — copy `codex/AGENTS.md` to your project root, or
  paste its marked `BEGIN/END GENERATED` section into an existing
  `AGENTS.md` (paste only the skills you need if the file is
  already large).
- **Windsurf** — copy `windsurf/.windsurfrules` to your project
  root.

Each export carries the full SKILL.md body verbatim, with the
skill's `references/*.md` files inlined after it under a
"References" heading — so pointers to `references/...` in the
text resolve inside the exported file, and nothing else from the
zepa-skills repo is needed. Inlined references:

{reference_files}
"""


def build_outputs(skills):
    """Return {relative path under out dir: text} for every file."""
    outputs = {}
    for skill in skills:
        outputs[f"cursor/.muse/rules/{skill['name']}.mdc"] = \
            render_cursor(skill)
    outputs["codex/AGENTS.md"] = render_combined(
        skills,
        "Zepa skills",
        "Generated by `tools/export_formats.py` from `skills/*/SKILL.md` "
        "+ `skills/*/references/*.md` (inlined) "
        "in the zepa-skills repo — do not edit here; edit the skill and "
        "re-run the exporter. This whole marked section can be pasted "
        "into an existing `AGENTS.md`.",
        markers=True,
    )
    outputs["windsurf/.windsurfrules"] = render_combined(
        skills,
        "Zepa skills",
        "Generated by `tools/export_formats.py` from `skills/*/SKILL.md` "
        "+ `skills/*/references/*.md` (inlined) "
        "in the zepa-skills repo — do not edit here; edit the skill and "
        "re-run the exporter.",
    )
    outputs["README.md"] = render_readme(skills)
    return outputs


def existing_files(out_dir):
    if not out_dir.is_dir():
        return set()
    return {
        p.relative_to(out_dir).as_posix()
        for p in out_dir.rglob("*") if p.is_file()
    }


def rel(path):
    return path.relative_to(ROOT) if path.is_relative_to(ROOT) else path


def check(out_dir, outputs):
    problems = []
    for name in sorted(set(outputs) - existing_files(out_dir)):
        problems.append(f"missing: {rel(out_dir / name)}")
    for name in sorted(existing_files(out_dir) - set(outputs)):
        problems.append(f"unexpected file (not generated): "
                        f"{rel(out_dir / name)}")
    for name in sorted(set(outputs) & existing_files(out_dir)):
        # Compare line-ending-insensitively: a Windows checkout may
        # legitimately hold CRLF, which is not drift.
        current = (out_dir / name).read_bytes().decode("utf-8") \
            .replace("\r\n", "\n")
        if current != outputs[name]:
            problems.append(f"drifted: {rel(out_dir / name)}")
            diff = difflib.unified_diff(
                current.splitlines(), outputs[name].splitlines(),
                fromfile=f"{rel(out_dir / name)} (committed)",
                tofile=f"{rel(out_dir / name)} (generated from skills/)",
                lineterm="",
            )
            for n, line in enumerate(diff):
                if n >= 40:
                    problems.append("  ... diff truncated ...")
                    break
                problems.append("  " + (line if len(line) <= 200
                                        else line[:197] + "..."))
    return problems


def write(out_dir, outputs):
    for name in sorted(existing_files(out_dir) - set(outputs)):
        (out_dir / name).unlink()
        print(f"export_formats: removed stale {rel(out_dir / name)}")
    for name, text in sorted(outputs.items()):
        path = out_dir / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")
        size = len(text.encode("utf-8"))
        print(f"export_formats: wrote {rel(path)} ({size} bytes)")


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Export skills/*/SKILL.md (+ references) to "
                    "Cursor, Codex and "
                    "Windsurf formats under dist-formats/.")
    parser.add_argument("--check", action="store_true",
                        help="fail if dist-formats/ has drifted from "
                             "skills/ (writes nothing)")
    parser.add_argument("--skills", type=Path, default=DEFAULT_SKILLS,
                        help="skills directory (default: skills/)")
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT,
                        help="output directory (default: dist-formats/)")
    args = parser.parse_args(argv)

    try:
        skills = load_skills(args.skills)
        outputs = build_outputs(skills)
    except (ExportError, OSError, UnicodeDecodeError) as e:
        print(f"error: {e}")
        return 1

    if args.check:
        problems = check(args.out, outputs)
        if problems:
            print(f"error: {rel(args.out)} has drifted from skills/.")
            for problem in problems:
                print(problem)
            print("Run: python3 tools/export_formats.py "
                  "(and commit the regenerated exports with the "
                  "skill edit)")
            return 1
        print(f"export_formats: ok ({rel(args.out)} matches skills/, "
              f"{len(outputs)} files, {len(skills)} skills)")
        return 0

    write(args.out, outputs)
    print(f"export_formats: {len(skills)} skills -> "
          f"{len(outputs)} files in {rel(args.out)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
