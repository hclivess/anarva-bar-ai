"""The logic of the record: what the owner said, what was found, what was changed, its test, the game that played it, worked out
from the record itself. Nothing is kept by hand (owner, 2026-12-29: "please build a more comprehensive logic system" /
"dont do anything by hand if possible, you can focus more freely then").

What it reads: the open items of issue 156 (`gh`), every commit since SINCE with its diff of core-rs, the sections of PROGRESS.md
and the commit that wrote each, the tests in the code, the real games (`runs/<run>/code.json`, the result in the infolog).

What it links. SURE: a section and the commit that wrote it; a commit and the tests it added; a commit and the first real game
played with it in; a remark and a section or commit that quotes the owner's same words (five in a row); a remark and a commit it names. LIKELY, never enough to settle a thing: a
remark and a section naming the same game.

What it concludes:
    unlinked    an open remark no code commit is surely linked to: nothing done, or done without a word of what for
    untested    a change of core-rs (more than comments) that added no test
    unplayed    a change of core-rs that no real game has played
    lost-test   a test taken out by a change that put none in its place
    fallen      a forecast or finding marked INVALIDATED, WITHDRAWN, DISPROVED or CORRECTED whose functions the code still calls
                and no later change has touched
    unnamed     a tool or a log tag that neither the wiki nor the README names

    python -I -X utf8 tools/logic.py check [--offline]    what stands open, by kind; fails if any
    python -I -X utf8 tools/logic.py list <kind>          all of one kind
    python -I -X utf8 tools/logic.py why <words>          the chain of each remark, finding or commit with these words in it

What it can't see: whether a test tests the right thing, whether a change answered a remark that it quotes, a finding nobody
marked, and a change without the owner's words in its commit or its section (it reads as unlinked)."""
import glob
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# the first day of the record read: issue 156 begins on 2026-12-23, its oldest remarks a little before
SINCE = "2026-12-20"
KINDS = ("unlinked", "untested", "unplayed", "lost-test", "fallen", "unnamed")
MARK = re.compile(r"INVALIDATED|WITHDRAWN|DISPROVED|CORRECTED")
RUN = re.compile(r"\bv1a\d+\b")


def out(*a):
    """What a command prints"""
    return subprocess.run(a, cwd=ROOT, capture_output=True, encoding="utf8", errors="replace").stdout


def read(path):
    """A file's text, with plain line ends"""
    with open(os.path.join(ROOT, path), encoding="utf8", errors="replace") as f:
        return f.read()


def words(s):
    """The words of a text, bare, for comparing quotes"""
    return " ".join(re.findall(r"[a-z0-9]+", s.lower().replace("'", "")))


def quotes(s):
    """The owner's words quoted in a text, of three words or more"""
    q = (words(x) for x in re.findall(r'["“]([^"“”]{8,400})["”]', s))
    return {x for x in q if x.count(" ") >= 2}


def runs_of(q):
    """Every run of five words of a quote, the whole of a shorter one"""
    w = q.split()
    return {" ".join(w[i : i + 5]) for i in range(max(len(w) - 4, 1))}


def same_words(a, b):
    """Whether two sets of quotes hold the same words: five in a row, or the whole of a shorter quote (it is written down shortened,
    or cleaned of foul words, as often as whole)"""
    theirs = {r for y in b for r in runs_of(y)} | {f" {y} " for y in b}
    return any(r in theirs or r.count(" ") < 4 and any(f" {r} " in y for y in theirs if y[0] == " ") for x in a for r in runs_of(x))


def diff_facts(diff):
    """Of a commit's diff of the code: (the tests it added, whether more than comments changed, every identifier in its changed
    lines, the functions it took out)"""
    tests, code, ids, due, out_ = set(), False, set(), False, set()
    for l in diff.split("\n"):
        if not l[:1] in "+-" or l.startswith(("+++", "---")) or not l:
            continue
        b = l[1:].strip()
        if b and not b.startswith("//"):
            code = True
            ids.update(re.findall(r"[a-z_][a-z0-9_]{4,}", b))
        m = re.match(r"(?:pub )?fn (\w+)", b)
        if m and l[0] == "-":
            out_.add(m[1])
        if l[0] == "+":
            if due and m:
                tests.add(m[1])
            due = b == "#[test]" or due and b.startswith("#[")
    return tests, code, ids, out_ - tests


def commits():
    """The commits since SINCE, newest first: hash, day, title, text, files, and the facts of their diffs"""
    diffs = {}
    for part in out("git", "log", f"--since={SINCE}", "-m", "--first-parent", "-U0", "-p", "--format=%x01%h", "--", "core-rs/src").split("\x01")[1:]:
        h, _, d = part.partition("\n")
        diffs[h.strip()] = diff_facts(d)
    got = []
    for part in out("git", "log", f"--since={SINCE}", "--first-parent", "--format=%x01%h%x02%cs%x02%s%x02%b").split("\x01")[1:]:
        h, day, title, body = part.strip("\n").split("\x02")
        tests, code, ids, gone = diffs.get(h, (set(), False, set(), set()))
        got.append({"id": h, "day": day, "title": title, "text": title + "\n" + body, "tests": tests, "code": code, "ids": ids, "gone": gone})
    return got


def sections():
    """The sections of PROGRESS.md since SINCE, each with the commit that wrote its heading ('' while not committed)"""
    text = read("PROGRESS.md")
    by = {}
    for l in out("git", "blame", "-s", "--abbrev=7", "PROGRESS.md").split("\n"):
        m = re.match(r"\^?([0-9a-f]+)\s+.*?\d+\) (## .*)", l)
        if m:
            by[m[2].strip()] = m[1]
    got = []
    for s in re.split(r"\n(?=## )", text)[1:]:
        head = s.split("\n", 1)[0].strip()
        day = re.search(r"\d{4}-\d\d-\d\d", head)
        if day and day[0] >= SINCE:
            got.append({"head": head[3:], "day": day[0], "text": s, "by": by.get(head, "")})
    return got


def remarks(body):
    """The open items of the issue: its words, the whole of them; an item goes on over the indented lines under it"""
    got = []
    for l in body.replace("\r\n", "\n").split("\n"):
        if re.match(r"\s*- \[ \]", l):
            got.append(l.split("]", 1)[1].strip())
        elif got and l[:2] == "  ":
            got[-1] += " " + l.strip()
    return [{"text": t, "quotes": quotes(t)} for t in got]


def games():
    """The real games, by when they were played: run, the commit played, the result as the engine told it"""
    got = []
    for f in glob.glob(os.path.join(ROOT, "runs", "v1a*", "code.json")):
        with open(f, encoding="utf8") as g:
            c = json.load(g)
        end = ""
        log = os.path.join(os.path.dirname(f), "g00", "infolog.txt")
        if os.path.exists(log):
            with open(log, "rb") as g:
                g.seek(max(os.path.getsize(log) - 400000, 0))
                m = re.search(rb"\[HARNESS\] RESULT.*?winners=(\d)", g.read())
                end = {b"0": "won", b"1": "lost"}.get(m[1], "") if m else ""
        got.append({"run": os.path.basename(os.path.dirname(f)), "commit": c["commit"], "at": c["at"], "end": end or "no result"})
    return sorted(got, key=lambda g: g["at"])


def first_played(cs, gs):
    """Commit -> the first game played with it in. Commits newest first: a game plays its own commit and every older one"""
    at = {c["id"]: i for i, c in enumerate(cs)}
    place = [(next((i for h, i in at.items() if g["commit"].startswith(h)), None), g) for g in gs]
    return {c["id"]: next((g for p, g in place if p is not None and p <= i), None) for c, i in ((c, at[c["id"]]) for c in cs)}


def fallen(ss, cs, calls):
    """The marked findings: (section, its words, the functions of ours it names that are still called and that no later commit touched).
    `calls`: function -> how many places call it"""
    at = {c["id"][:7]: i for i, c in enumerate(cs)}
    got = []
    for s in ss:
        for m in MARK.finditer(s["text"]):
            said = re.split(r"\n(?:- |\n)", s["text"][m.start():], maxsplit=1)[0]
            named = {re.split(r"::", x)[-1] for x in re.findall(r"`([\w:]+)`", said)}
            upto = at.get(s["by"][:7], 0)
            later = set().union(*(c["ids"] for c in cs[:upto])) if upto else set()
            left = sorted(x for x in named if calls.get(x) and x not in later)
            if left:
                got.append((s, " ".join(said.split()), left))
    return got


def link(rs, ss, cs):
    """Each remark with its sure sections and commits, and its likely sections"""
    for x in ss + cs:
        x["quotes"] = quotes(x["text"])
    by = {c["id"][:7]: c for c in cs}
    for r in rs:
        r["sections"] = [s for s in ss if same_words(r["quotes"], s["quotes"])]
        sure = [c for c in cs if same_words(r["quotes"], c["quotes"])] + [by[s["by"][:7]] for s in r["sections"] if s["by"][:7] in by]
        r["named"] = {h[:7] for h in re.findall(r"\b[0-9a-f]{7,40}\b", r["text"])}
        sure += [by[h] for h in r["named"] if h in by]
        r["commits"] = list({c["id"]: c for c in sure}.values())
        named = set(RUN.findall(r["text"]))
        r["likely"] = [s for s in ss if s not in r["sections"] and named & set(RUN.findall(s["text"]))]


def unnamed():
    """Tools and log tags that neither the wiki nor the README names"""
    said = read("README.md") + "".join(read(p) for p in glob.glob(os.path.join(ROOT, "docs/wiki/*.md")))
    tools = [os.path.basename(p) for p in glob.glob(os.path.join(ROOT, "tools/*.py"))]
    tags = set(re.findall(r"\[(ANV-[A-Z-]+)\]", out("git", "grep", "-hoE", r"\[ANV-[A-Z-]+\]", "--", "core-rs/src")))
    return sorted(t for t in tools if t not in said) + sorted(t for t in tags if t not in said)


def issue(offline):
    """The issue's text, kept from the last time it was read for when there is no net; '' and a word on it if there is none"""
    keep = os.path.join(ROOT, "runs", "logic_156.md")
    body = "" if offline else out("gh", "issue", "view", "156", "--json", "body", "-q", ".body")
    if body:
        with open(keep, "w", encoding="utf8") as f:
            f.write(body)
    elif os.path.exists(keep):
        body = read(keep)
        print("(issue 156 as it was last read)")
    else:
        print("(issue 156 can't be read: no remark is judged)")
    return body


def facts(offline=False):
    """Everything read and linked"""
    cs, ss, gs, rs = commits(), sections(), games(), remarks(issue(offline))
    link(rs, ss, cs)
    code = "".join(read(p) for p in out("git", "ls-files", "core-rs/src").split("\n") if p.endswith(".rs"))
    fns = set(re.findall(r"\bfn (\w+)", code))
    called = re.findall(r"(?<!fn )\b(\w+)\(", re.sub(r"//[^\n]*", "", code))
    calls = {}
    for x in called:
        if x in fns:
            calls[x] = calls.get(x, 0) + 1
    return cs, ss, gs, rs, fns, calls


def lost_tests(cs, fns):
    """The tests taken out by a change that put none in its place. Commits newest first"""
    got = []
    for i, c in enumerate(cs):
        for t in sorted(c["tests"] - fns):
            by = next((x for x in cs[:i] if t in x["gone"]), None)
            if not by or not by["tests"]:
                got.append(f"{t}: added by {c['id']}, taken out by {by['id'] + ' ' + by['title'][:90] if by else 'nobody seen'}")
    return got


def judge(cs, ss, gs, rs, fns, calls, loose):
    """Kind -> what stands open of it, a line each"""
    played = first_played(cs, gs)
    code = [c for c in cs if c["code"]]
    say = lambda c: f"{c['id']} {c['day']} {c['title'][:110]}"
    return {
        "unlinked": [r["text"][:150] for r in rs if not any(c["code"] for c in r["commits"])],
        "untested": [say(c) for c in code if not c["tests"]],
        "unplayed": [say(c) for c in code if not played[c["id"]]],
        "lost-test": lost_tests(cs, fns),
        "fallen": [f"{', '.join(f)}: {said[:150]} ({s['day']})" for s, said, f in fallen(ss, cs, calls)],
        "unnamed": loose,
    }


def why(term, cs, ss, gs, rs, fns):
    """The chains with these words in them: remark, finding, change, test, game"""
    played, t = first_played(cs, gs), words(term)

    def change(c, pad):
        """One commit with its tests and its game"""
        g = played[c["id"]]
        tests = ", ".join(x + ("" if x in fns else " (GONE)") for x in sorted(c["tests"])) or "none"
        print(f"{pad}change {c['id']} {c['day']} {c['title'][:110]}")
        if c["code"]:
            print(f"{pad}  test: {tests[:200]}\n{pad}  first played: {g['run'] + ' ' + g['end'] if g else 'not yet'}")

    shown = set()
    for r in [r for r in rs if t in words(r["text"])]:
        print(f"REMARK {r['text'][:200]}")
        for s in r["sections"][:6]:
            print(f"  found: {s['head'][:120]}")
        for c in r["commits"][:6]:
            shown.add(c["id"])
            change(c, "  ")
        if not r["commits"]:
            print("  nothing surely linked" + "".join(f"\n  likely: {s['head'][:120]}" for s in r["likely"][:3]))
    for s in [s for s in ss if t in words(s["text"])][:8]:
        print(f"FOUND {s['head'][:140]}" + ("  [holds something marked fallen]" if MARK.search(s["text"]) else ""))
        for c in cs:
            if s["by"] and c["id"].startswith(s["by"][:7]) and c["id"] not in shown:
                shown.add(c["id"])
                change(c, "  ")


def main(a):
    """The command line"""
    if not a or a[0] not in ("check", "list", "why") or a[0] != "check" and len(a) < 2:
        print(__doc__)
        return 2
    offline = "--offline" in a
    a = [x for x in a if x != "--offline"]
    f = facts(offline)
    if a[0] == "why":
        why(" ".join(a[1:]), *f[:5])
        return 0
    open_ = judge(*f, unnamed())
    if a[0] == "list":
        print("\n".join(open_[a[1]]))
        return 0
    cs, ss, gs, rs = f[:4]
    print(f"{len(rs)} open remarks, {len(ss)} findings, {sum(c['code'] for c in cs)} changes of the code, {len(gs)} real games since {SINCE}")
    for k in KINDS:
        print(f"{k}: {len(open_[k])}" + "".join(f"\n    {x}" for x in open_[k][:3]))
    return int(any(open_.values()))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
