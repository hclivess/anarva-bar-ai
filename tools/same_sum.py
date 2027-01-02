"""The same calculation written in more than one place of the AI's code: each copy is one more place where a mistake can stay when the others are mended.

    python -I -X utf8 tools/same_sum.py [--src <core-rs/src>] [--least 30] [--top 25] [--count]

Every statement of core-rs/src is cut into its words; the names of local variables are numbered by their turn, so `(a.x - b).max(0.0)` and `(c.x - d).max(0.0)` are one; fields, functions and numbers stay as they are.
Statements of `--least` words and more found in two or more functions are told, the most repeated words first. Tests, generated code (tape_gen.rs) and log lines are left out. `--count`: only the copies and their words. The most allowed stands in tools/same_sum.txt (copies, words) and only goes down: `tool_tests.py CopiesOnlyGetFewer` fails on more.
What it can't see: one question answered by two different formulas (five sums for "how much metal is free", three of them wrong alike: v1a275). Owner, 2027-01-02: "can you unify other functions too so there is
no repetition and no room for error?" """
import argparse
import collections
import glob
import os
import re

WORD = re.compile(r'"(?:\\.|[^"\\])*"|[A-Za-z_]\w*|\d[\w.]*|[^\s\w]')
KEEP = {"self", "if", "else", "let", "mut", "for", "in", "match", "return", "as", "move", "ref", "true", "false", "Some", "None", "Ok", "Err", "f32", "i32", "u32", "u64", "usize", "bool", "while", "loop", "break", "continue", "fn", "pub"}


def code(text):
    """The source without comments and without its test modules, line for line"""
    out, skip, depth = [], False, 0
    lines = text.split("\n")
    for i, ln in enumerate(lines):
        if not skip and ln.strip().startswith("#[cfg(test)]") and i + 1 < len(lines) and re.match(r"\s*(pub )?mod \w+ \{", lines[i + 1]):
            skip, depth = True, 0
        if skip:
            bare = re.sub(r'"(?:\\.|[^"\\])*"|\'.\'|//.*', "", ln)
            depth += bare.count("{") - bare.count("}")
            out.append("")
            if depth <= 0 and "}" in bare:
                skip = False
            continue
        out.append(re.sub(r"(^|\s)//.*$", "", ln))
    return out


def shape(words):
    """The words with every local name numbered by its turn: a name after a dot or a colon, before a bracket or a colon, and a type stay"""
    names, out = {}, []
    for i, w in enumerate(words):
        before, after = words[i - 1] if i else "", words[i + 1] if i + 1 < len(words) else ""
        fixed = not re.match(r"[a-z_]", w) or w in KEEP or before in (".", ":") and words[i - 2:i - 1] != ["|"] or after in ("(", "!") or after == ":" and words[i + 2:i + 3] == [":"]
        out.append(w if fixed else f"${names.setdefault(w, len(names))}")
    return tuple(out)


def statements(text):
    """[(function, line, words)]: every statement, cut at `;`, `{` and `}`"""
    out, fn, words, at = [], "?", [], 0
    for n, ln in enumerate(code(text), 1):
        if m := re.match(r"\s*(?:pub(?:\([a-z]+\))? )?(?:const )?fn (\w+)", ln):
            fn, words = m[1], []
        for w in WORD.findall(ln):
            if w in ";{}":
                if words:
                    out.append((fn, at, words))
                words = []
            else:
                if not words:
                    at = n
                words.append(w)
    return out


def copies(files, least):
    """[(words repeated, shape, [(file, function, line)])] for `files` {name: text}, the most first: one of each place is no repetition"""
    seen = collections.defaultdict(list)
    for name, text in files.items():
        for fn, at, words in statements(text):
            if len(words) >= least and words[0] not in ("use", "#", "pub", "fn", "const", "impl") and not {"format", "log", "println", "assert", "assert_eq"} & set(words[:12]):
                seen[shape(words)].append((name, fn, at))
    out = [(len(s) * (len(v) - 1), s, v) for s, v in seen.items() if len({(a, b) for a, b, _ in v}) > 1]
    return sorted(out, key=lambda x: -x[0])


def over(got, most):
    """Why the copies `got` are too many against the most allowed (copies, words), or None"""
    n, w = sum(len(v) - 1 for _, _, v in got), sum(x for x, _, _ in got)
    return f"{n} copies, {w} words of them; the most allowed is {most[0]} and {most[1]}: call the function there is" if n > most[0] or w > most[1] else None


def read(src):
    return {os.path.relpath(p, src).replace(os.sep, "/"): open(p, encoding="utf8", errors="replace").read()
            for p in sorted(glob.glob(os.path.join(src, "**", "*.rs"), recursive=True)) if not p.endswith("tape_gen.rs")}


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--src", default="core-rs/src")
    p.add_argument("--least", type=int, default=30)
    p.add_argument("--top", type=int, default=25)
    p.add_argument("--count", action="store_true")
    a = p.parse_args()
    got = copies(read(a.src), a.least)
    print(f"{len(got)} calculations of {a.least} words and more stand in more than one function: {sum(len(v) - 1 for _, _, v in got)} copies, {sum(w for w, _, _ in got)} words")
    for w, s, v in [] if a.count else got[:a.top]:
        print(f"\n{w} words, {len(v)} places: " + ", ".join(f"{f}:{n} {fn}" for f, fn, n in v[:6]))
        print("   " + " ".join(s)[:260])


if __name__ == "__main__":
    main()
