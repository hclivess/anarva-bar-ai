"""The wiki's code references (`econ.rs:5393`, `est/raid.rs:40-52`) kept pointing at the code they were written for.

A reference is checked against the commit that last wrote its line in the doc (`git blame`; HEAD for a line not
committed yet): the code at that line then is what it means. If the code at that line now differs, the reference is stale; `fix` finds the same code in the
tree as it stands (the line and the ones after it, so a lone `}` still matches one place; visibility and `&mut` on the
game handle aside) and rewrites the reference. Code that has changed since is placed by the item it sits in (the
`fn`/`struct` of that name now, the line in it that reads most like the old one); those are listed with their
likeness, to be read by hand: a reference whose code moved to another item, or whose prose describes code that has
changed, needs its sentence rewritten too.

    python -I tools/wiki_refs.py check     # stale references, and the ones that can't be placed; fails if any
    python -I tools/wiki_refs.py fix       # rewrites what it can place, lists the rest

Paths: a bare name is `core-rs/src/brain/<name>` if it exists there, else `core-rs/src/<name>`; files below brain/ are
written from brain/ (`est/hold.rs`, `jobs/mod.rs`), so a bare `mod.rs` is brain/mod.rs. Dated logs (PROGRESS.md) keep
the references they were written with: they describe the code of their day.
"""
import difflib
import glob
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = 'core-rs/src'
DOCS = sorted(glob.glob(os.path.join(ROOT, 'docs', 'wiki', '*.md')))
REF = re.compile(r'\b((?:est/|jobs/)?[a-z_]+\.rs):(\d+)(?:-(\d+))?')
SPAN = 4  # lines read from the reference on to place it: one line alone is often a brace or a common statement


def git(*a):
    return subprocess.run(['git', '-C', ROOT, *a], capture_output=True, text=True, encoding='utf-8', check=True).stdout


def path_of(name, files):
    for p in (f'{SRC}/brain/{name}', f'{SRC}/{name}'):
        if p in files:
            return p
    return None


def label(path):
    rel = path[len(f'{SRC}/brain/'):] if path.startswith(f'{SRC}/brain/') else path[len(f'{SRC}/'):]
    return rel


_shown = {}


def lines_at(commit, path):
    key = (commit, path)
    if key not in _shown:
        if commit is None:
            with open(os.path.join(ROOT, path), encoding='utf-8') as f:
                _shown[key] = f.read().split('\n')
        else:
            try:
                _shown[key] = git('show', f'{commit}:{path}').split('\n')
            except subprocess.CalledProcessError:
                _shown[key] = None
    return _shown[key]


def files_at(commit):
    if commit is None:
        return {p.replace(os.sep, '/')[len(ROOT) + 1:] for p in glob.glob(os.path.join(ROOT, SRC, '**', '*.rs'),
                                                                         recursive=True)}
    return set(git('ls-tree', '-r', '--name-only', commit, SRC).split())


def block(lines, n):
    """The stripped code from line n on, blank lines skipped, SPAN lines long"""
    out = []
    i = n - 1
    while i < len(lines) and len(out) < SPAN:
        s = lines[i].strip()
        if s:
            out.append(s)
        i += 1
    return out


def blame(doc):
    """doc line -> the commit that last wrote it (None: not committed yet)"""
    out, cur = {}, None
    for l in git('blame', '--porcelain', '--', os.path.relpath(doc, ROOT)).split('\n'):
        m = re.match(r'^([0-9a-f]{40}) \d+ (\d+)', l)
        if m:
            cur = None if set(m.group(1)) == {'0'} else m.group(1)
            out[int(m.group(2))] = cur
    return out


def place(want, now_files):
    """Where `want` (a stripped block) stands now: [(path, line)]"""
    hits = []
    for p in sorted(now_files):
        lines = lines_at(None, p)
        stripped = [l.strip() for l in lines]
        for i, s in enumerate(stripped):
            if norm(s) == norm(want[0]) and list(map(norm, block(lines, i + 1))) == list(map(norm, want)):
                hits.append((p, i + 1))
    return hits


ITEM = re.compile(r'^\s*(?:pub(?:\([a-z]+\))?\s+)?(?:async\s+)?(fn|struct|enum|const|static|type|trait|mod)\s+(\w+)')


def norm(s):
    """A line as compared: no visibility, no `&mut` on the game handle, single spaces"""
    s = re.sub(r'\bpub(\([a-z]+\))?\s+', '', s.strip())
    return re.sub(r'\s+', ' ', s.replace('&mut Game', '&Game'))


def owner(lines, a):
    """The item (kind, name, its line) holding line a: the nearest definition at or above it"""
    for i in range(min(a, len(lines)) - 1, -1, -1):
        m = ITEM.match(lines[i])
        if m:
            return m.group(1), m.group(2), i + 1
    return None


def item_now(kind, name, now_files):
    hits = []
    for p in sorted(now_files):
        for i, l in enumerate(lines_at(None, p)):
            m = ITEM.match(l)
            if m and m.group(1) == kind and m.group(2) == name:
                hits.append((p, i + 1))
    return hits


def by_item(then, a, now_files):
    """Place line a of `then` by its item: the item found now by kind and name, the line within it that reads most
    like the old one (ties: the one nearest the old offset). Returns (path, line, likeness 0..1) or None."""
    own = owner(then, a)
    if not own:
        return None
    kind, name, start = own
    hits = item_now(kind, name, now_files)
    if len(hits) != 1:
        return None
    p, s0 = hits[0]
    lines = lines_at(None, p)
    want = norm(then[a - 1])
    if a == start:
        return p, s0, 1.0
    ind = len(lines[s0 - 1]) - len(lines[s0 - 1].lstrip())
    end = len(lines)
    for i in range(s0, len(lines)):  # the item ends at the next definition no deeper than its own
        m = ITEM.match(lines[i])
        if m and len(lines[i]) - len(lines[i].lstrip()) <= ind:
            end = i
            break
    best = None
    for i in range(s0 - 1, end):
        r = difflib.SequenceMatcher(None, want, norm(lines[i])).ratio() if want else 0.0
        k = (r, -abs((i + 1 - s0) - (a - start)))
        if best is None or k > best[0]:
            best = (k, i + 1)
    return (p, best[1], best[0][0]) if best else None


def main(mode):
    now_files = files_at(None)
    stale = bad = fixed = ok = 0
    loose = []
    for doc in DOCS:
        by = blame(doc)
        with open(doc, encoding='utf-8') as f:
            text = f.read().split('\n')
        changed = False
        for ln, line in enumerate(text, 1):
            def one(m):
                nonlocal stale, bad, fixed, ok, changed
                name, a, b = m.group(1), int(m.group(2)), m.group(3)
                c = by.get(ln) or 'HEAD'  # a line not committed yet was written against the last commit
                then_files = files_at(c)
                tp, np = path_of(name, then_files), path_of(name, now_files)
                then = lines_at(c, tp) if tp else None
                where = f'{os.path.relpath(doc, ROOT)}:{ln}: {m.group(0)}'
                if then is None or a > len(then):
                    bad += 1
                    print(f'{where}: no such line when written')
                    return m.group(0)
                want = block(then, a)
                now = lines_at(None, np) if np else None
                if now is not None and list(map(norm, block(now, a))) == list(map(norm, want)):
                    ok += 1
                    return m.group(0)
                stale += 1
                hits = place(want, now_files)
                if len(hits) == 1:
                    p, na = hits[0]
                    nb = na + int(b) - a if b else None
                else:
                    at = by_item(then, a, now_files)
                    to = by_item(then, int(b), now_files) if b else None
                    if not at or (b and (not to or to[0] != at[0] or to[1] < at[1])):
                        bad += 1
                        print(f'{where}: {"not found" if not hits else f"{len(hits)} places"} now ({want[0][:60]!r})')
                        return m.group(0)
                    p, na = at[0], at[1]
                    nb = to[1] if to else None
                    like = min(at[2], to[2]) if to else at[2]
                    if like < 1.0:
                        loose.append(f'{where} -> {label(p)}:{na}: {like:.2f} {want[0][:50]!r} ~ '
                                     f'{lines_at(None, p)[na - 1].strip()[:50]!r}')
                new = f'{label(p)}:{na}' + (f'-{nb}' if nb else '')
                if mode == 'fix':
                    fixed += 1
                    changed = True
                return new
            new_line = REF.sub(one, line)
            if mode == 'fix' and new_line != line:
                text[ln - 1] = new_line
        if changed:
            with open(doc, 'w', encoding='utf-8', newline='') as f:
                f.write('\n'.join(text))
    loose.sort(key=lambda l: float(re.search(r': (\d\.\d\d) ', l).group(1)))
    print(chr(10).join(f'placed by its item, {l}' for l in loose))
    total = ok + stale
    print(f'{total} references: {ok} in place, {stale} stale, {fixed} rewritten, {bad} need a hand')
    return 1 if (mode == 'check' and stale) or bad else 0


if __name__ == '__main__':
    if len(sys.argv) != 2 or sys.argv[1] not in ('check', 'fix'):
        print(__doc__)
        sys.exit(2)
    sys.exit(main(sys.argv[1]))
