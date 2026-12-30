#!/usr/bin/env python3
"""Lint Agent Skills under skills/ (stdlib only).

Checks per skill folder:
  - SKILL.md exists
  - YAML frontmatter present (--- ... --- at top of file)
  - name: present, 1-64 chars, lowercase letters/digits/hyphens,
    no leading/trailing/double hyphen, matches the folder name
  - description: present, 1-1024 chars
  - SKILL.md body file is under 500 lines

Usage:
  python3 tools/lint_skills.py [skills_dir] [--strict]

Exit codes: 0 ok (or skills/ missing without --strict, with a notice),
1 lint failures, 2 usage error.
"""

import re
import sys
from pathlib import Path

NAME_RE = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")
MAX_NAME = 64
MAX_DESCRIPTION = 1024
MAX_LINES = 500  # SKILL.md must be < 500 lines


def parse_frontmatter(text):
    """Return (fields dict, error or None). Minimal YAML subset:
    top-level `key: value` lines, quoted values, and folded/literal
    block scalars (> or |) for long descriptions."""
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return None, "missing YAML frontmatter (file must start with ---)"
    end = None
    for i in range(1, len(lines)):
        if lines[i].strip() == "---":
            end = i
            break
    if end is None:
        return None, "frontmatter not closed (no second ---)"
    fields = {}
    i = 1
    while i < end:
        line = lines[i]
        i += 1
        if not line.strip() or line.startswith((" ", "\t", "#")):
            continue
        if ":" not in line:
            continue
        key, _, value = line.partition(":")
        key = key.strip()
        value = value.strip()
        if value in (">", "|", ">-", "|-"):
            block = []
            while i < end and (lines[i].startswith((" ", "\t")) or not lines[i].strip()):
                block.append(lines[i].strip())
                i += 1
            value = " ".join(b for b in block if b)
        elif len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        fields[key] = value
    return fields, None


def lint_skill(skill_dir):
    errors = []
    skill_md = skill_dir / "SKILL.md"
    if not skill_md.is_file():
        return [f"{skill_dir}: missing SKILL.md"]
    text = skill_md.read_text(encoding="utf-8")
    line_count = len(text.splitlines())
    if line_count >= MAX_LINES:
        errors.append(
            f"{skill_md}: {line_count} lines, must be < {MAX_LINES} "
            "(move detail into references/)"
        )
    fields, err = parse_frontmatter(text)
    if err:
        errors.append(f"{skill_md}: {err}")
        return errors
    name = fields.get("name", "")
    if not name:
        errors.append(f"{skill_md}: frontmatter missing 'name'")
    else:
        if len(name) > MAX_NAME:
            errors.append(f"{skill_md}: name is {len(name)} chars, max {MAX_NAME}")
        if not NAME_RE.match(name):
            errors.append(
                f"{skill_md}: name {name!r} must be lowercase letters, "
                "digits and single hyphens"
            )
        if name != skill_dir.name:
            errors.append(
                f"{skill_md}: name {name!r} does not match folder "
                f"{skill_dir.name!r}"
            )
    description = fields.get("description", "")
    if not description:
        errors.append(f"{skill_md}: frontmatter missing 'description'")
    elif len(description) > MAX_DESCRIPTION:
        errors.append(
            f"{skill_md}: description is {len(description)} chars, "
            f"max {MAX_DESCRIPTION}"
        )
    return errors


def main(argv):
    args = [a for a in argv[1:] if a != "--strict"]
    strict = "--strict" in argv
    if len(args) > 1:
        print(__doc__)
        return 2
    skills_dir = Path(args[0]) if args else Path("skills")
    if not skills_dir.is_dir():
        msg = f"notice: {skills_dir}/ does not exist yet, nothing to lint"
        if strict:
            print(f"error: {msg} (--strict)")
            return 1
        print(msg)
        return 0
    skill_dirs = sorted(p for p in skills_dir.iterdir() if p.is_dir())
    if not skill_dirs:
        msg = f"notice: no skill folders under {skills_dir}/"
        if strict:
            print(f"error: {msg} (--strict)")
            return 1
        print(msg)
        return 0
    all_errors = []
    for skill_dir in skill_dirs:
        all_errors.extend(lint_skill(skill_dir))
    for error in all_errors:
        print(f"error: {error}")
    if all_errors:
        print(f"lint_skills: {len(all_errors)} error(s) in {len(skill_dirs)} skill(s)")
        return 1
    print(f"lint_skills: ok ({len(skill_dirs)} skill(s): "
          + ", ".join(d.name for d in skill_dirs) + ")")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
