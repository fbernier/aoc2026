#!/usr/bin/env python3
"""Talks to adventofcode.com: scaffolds a day, downloads its input, submits an answer.

The session cookie comes from $AOC_SESSION, else the file `.session` at the repository root.
"""

import html
import os
import re
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

YEAR = 2026
ROOT = Path(__file__).resolve().parent.parent
BASE = f"https://adventofcode.com/{YEAR}/day"


def user_agent() -> str:
    # AoC asks automated tools to name a contact in the User-Agent.
    email = subprocess.run(
        ["git", "config", "user.email"], capture_output=True, text=True, cwd=ROOT
    ).stdout.strip()
    return f"aoc{YEAR}-weir scripts/aoc.py ({email or 'no contact configured'})"


def session() -> str | None:
    token = os.environ.get("AOC_SESSION")
    if token:
        return token.strip()
    f = ROOT / ".session"
    return f.read_text().strip() if f.exists() else None


def get(url: str, data: dict | None = None, auth: bool = False) -> str:
    headers = {"User-Agent": user_agent()}
    if auth:
        token = session()
        if not token:
            sys.exit("no session: set AOC_SESSION or write the `session` cookie to .session")
        headers["Cookie"] = f"session={token}"
    body = urllib.parse.urlencode(data).encode() if data else None
    req = urllib.request.Request(url, data=body, headers=headers)
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            return r.read().decode()
    except urllib.error.HTTPError as e:
        sys.exit(f"{url}: HTTP {e.code} {e.read().decode().strip()[:200]}")


def text(fragment: str) -> str:
    return html.unescape(re.sub(r"<[^>]+>", "", fragment))


def stem(day: int) -> str:
    return f"day{day:02}"


def new(day: int) -> None:
    dest = ROOT / f"{stem(day)}.weir"
    if dest.exists():
        sys.exit(f"{dest.name} exists")
    page = get(f"{BASE}/{day}")
    m = re.search(r"<h2>--- Day \d+: (.*?) ---</h2>", page)
    title = text(m.group(1)) if m else "?"
    # The first code block of a puzzle is its example nearly every day; check it against the page.
    m = re.search(r"<pre><code>(.*?)</code></pre>", page, re.S)
    example = text(m.group(1)) if m else ""
    escaped = example.replace("\\", "\\\\").replace('"', '\\"')
    src = (
        (ROOT / "day.weir.tmpl")
        .read_text()
        .replace("{{YEAR}}", str(YEAR))
        .replace("{{DAY}}", str(day))
        .replace("{{TITLE}}", title)
        .replace("{{EXAMPLE}}", escaped)
    )
    dest.write_text(src)
    print(f"wrote {dest.name}: Day {day}: {title}")
    if session():
        fetch(day)
    else:
        print("no session yet: `just fetch` once AOC_SESSION or .session is set")


def fetch(day: int) -> None:
    dest = ROOT / "input" / f"{stem(day)}.txt"
    if dest.exists():
        print(f"{dest.relative_to(ROOT)} already there")
        return
    body = get(f"{BASE}/{day}/input", auth=True)
    dest.parent.mkdir(exist_ok=True)
    dest.write_text(body)
    print(f"wrote {dest.relative_to(ROOT)}: {len(body.splitlines())} lines")


def answer(day: int, part: int) -> str:
    """Builds the day natively and reads `part N: <answer>` off its output."""
    binary = ROOT / "target" / stem(day)
    binary.parent.mkdir(exist_ok=True)
    weir = os.environ.get("WEIR", "weir")
    if subprocess.run([weir, "build", "-O", f"{stem(day)}.weir", "-o", str(binary)], cwd=ROOT).returncode:
        sys.exit(f"{stem(day)}.weir does not build")
    run = subprocess.run([str(binary)], cwd=ROOT, capture_output=True, text=True)
    if run.returncode:
        sys.exit(f"{binary.name} exited {run.returncode}: {run.stderr.strip()}")
    m = re.search(rf"^part {part}: (.*)$", run.stdout, re.M)
    if not m:
        sys.exit(f"no `part {part}:` line in the output:\n{run.stdout}")
    return m.group(1).strip()


def submit(day: int, part: int, value: str | None) -> None:
    if not session():
        sys.exit("no session: set AOC_SESSION or write the `session` cookie to .session")
    value = value or answer(day, part)
    print(f"day {day} part {part}: submitting {value}")
    page = get(f"{BASE}/{day}/answer", data={"level": part, "answer": value}, auth=True)
    m = re.search(r"<article>(.*?)</article>", page, re.S)
    print(text(m.group(1)).strip() if m else page)


def main() -> None:
    usage = "usage: aoc.py new DAY | fetch DAY | submit DAY PART [ANSWER]"
    args = sys.argv[1:]
    if len(args) < 2 or not args[1].isdigit():
        sys.exit(usage)
    cmd, day = args[0], int(args[1])
    if cmd == "new" and len(args) == 2:
        new(day)
    elif cmd == "fetch" and len(args) == 2:
        fetch(day)
    elif cmd == "submit" and len(args) in (3, 4) and args[2] in ("1", "2"):
        submit(day, int(args[2]), args[3] if len(args) == 4 else None)
    else:
        sys.exit(usage)


if __name__ == "__main__":
    main()
