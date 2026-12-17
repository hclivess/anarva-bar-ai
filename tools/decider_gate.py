"""The one-decider gate, in the source: each decision of the side is weighed in one function only.

Owner, 2026-12-16: "there should be one decider. ive told you a thousand times" / "delete all other than the central
decider right now" / "and I mean DELETE because otherwise youll continue using it". The energy a draw may take was
weighed in five places apart (a builder's pick, a plan's next job, a lab's unit, a turret's help, the round's share),
each with its own forecast and exemptions, and each let through what another had counted (sim ym3 4:21, the stall stop
gate). The `apart` gate saw none of it: every order still came from the plan, only the deciding was split.

For each decision below: its one decider, and the means of weighing it (`only`) that no other function may call. A
call outside the decider (and outside the means' own definitions, which the decider calls) is refused, and so is a
function by any of the deleted deciders' names coming back (`gone`). Others ask the decider; they never weigh it.

Usage: python -I tools/decider_gate.py
  Prints each place and the count. Exit 1 on any.
"""
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
BRAIN = os.path.join(ROOT, "core-rs", "src", "brain")

DECISIONS = {
    "energy": {
        "decider": "e_decide",
        # the means of weighing the store against a draw: the forecast's balance
        "only": ["e_short", "e_answers", "e_answered", "answer_by"],
        # the deciders deleted for it, never to come back under these names
        "gone": ["e_unpaid_by", "e_unpaid_draw", "e_unpaid_from", "e_unpaid_run", "lab_unfed", "eco_committed"],
    },
}

FN = re.compile(r"\bfn\s+(\w+)")


def code(ln):
    """the line without its `//` comment (a name in prose is no call)"""
    i = ln.find("//")
    return ln if i < 0 else ln[:i]


def scan():
    out = []
    for root, _, files in os.walk(BRAIN):
        for f in sorted(files):
            if not f.endswith(".rs"):
                continue
            p = os.path.join(root, f)
            rel = os.path.relpath(p, ROOT).replace("\\", "/")
            inside = None
            for i, ln in enumerate(open(p, encoding="utf-8").read().splitlines()):
                # the tests below a file's `#[cfg(test)]` check the means themselves: no decision of the side
                if ln.strip() == "#[cfg(test)]":
                    break
                c = code(ln)
                m = FN.search(c)
                if m:
                    inside = m.group(1)
                for name, d in DECISIONS.items():
                    for g in d["gone"]:
                        if re.search(rf"\b{g}\b", c):
                            out.append(f"{rel}:{i + 1}: {name}: `{g}` is a deleted decider: {ln.strip()[:100]}")
                    for w in d["only"]:
                        if not re.search(rf"\b{w}\s*\(", c) or (m and m.group(1) == w):
                            continue
                        if inside not in [d["decider"]] + d["only"]:
                            out.append(f"{rel}:{i + 1}: {name} weighed in `{inside}`, not in `{d['decider']}`: {ln.strip()[:100]}")
    return out


def main():
    hits = scan()
    for h in hits:
        print(h)
    print(f"decider gate: {len(hits)} place(s) weighing a decision outside its one decider")
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
