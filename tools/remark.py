"""Puts a remark of the owner's into the body of issue 156, at the top of its open list, word for word.

Owner: "everything i told you must be noted down" / "because i know youll ignore it". Done by a script written anew each time until
2026-12-31. The body is read fresh, a remark that stands in it already isn't put in twice, and nothing in it is ticked or taken out.

    python -I -X utf8 tools/remark.py "<the owner's words>" [--about "<what it was said of>"] [--do "<what follows from it>"] [--show]
"""
import argparse
import datetime
import subprocess
import sys

ISSUE = "156"


def added(body, words, about=None, do=None, day=None):
    """The body with the remark before its first open point, or None when it stands there already."""
    if f'"{words}"' in body:
        return None
    nl = "\r\n" if "\r\n" in body else "\n"
    i = 0 if body.startswith("- [ ] ") else body.find("\n- [ ] ") + 1
    if i == 0 and not body.startswith("- [ ] "):
        raise ValueError("no open point in the body: nothing changed")
    day = day or datetime.date.today().isoformat()
    line = f'- [ ] ({day}{", " + about if about else ""}) "{words}"{": " + do if do else ""}'
    return body[:i] + line + nl + body[i:]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("words")
    ap.add_argument("--about")
    ap.add_argument("--do")
    ap.add_argument("--show", action="store_true", help="print the line, change nothing")
    a = ap.parse_args()
    gh = lambda *x, **k: subprocess.run(["gh", "issue", *x], check=True, capture_output=True, encoding="utf8", **k).stdout
    body = gh("view", ISSUE, "--json", "body", "-q", ".body").rstrip("\n")
    new = added(body, a.words, a.about, a.do)
    if new is None:
        sys.exit("it stands in issue 156 already")
    print(next(l for l in new.splitlines() if l not in body.splitlines()))
    if not a.show:
        print(gh("edit", ISSUE, "--body-file", "-", input=new).strip())


if __name__ == "__main__":
    main()
