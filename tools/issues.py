"""The issues opened by hand (docs/issues_manual.json) with what one game did on each ask, as text: the live page's
"Issues opened by hand" section for a reader without a browser (owner, 2026-12-08: "transfer a visualisation of them
to the web interface? you are ignoring everything otherwise or regressing").

    python -I tools/issues.py <run>
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import live  # noqa: E402

ICON = {"met": "OK  ", "missed": "MISS", "partial": "PART", "open": "OPEN", "unverified": "??  ", "measured": "MEAS"}


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    sys.stdout.reconfigure(encoding="utf-8")
    D = live.data(sys.argv[1], wait=True)
    for i in D.get("issues") or []:
        print(f"#{i['n']} {i['title']} ({i['by']}, {i['on']})")
        for a in i["asks"]:
            print(f"  {ICON.get(a['status'], a['status'])} {a['ask']}")
            if a.get("v"):
                print(f"       this game: {a['v']}")
            if a.get("note"):
                print(f"       note: {a['note']}")
    # what the issues talk about, as the page's charts: each at 5, 10 and 15 minutes (the last value before each)
    T = D.get("topics")
    if T:
        cov = {s: [[p["t"], p[s]["cov_sight"]] for p in D.get("pts", []) if isinstance(p.get(s), dict) and p[s].get("cov_sight") is not None]
               for s in ("us", "them")}
        at = lambda pts, m: next((v for t, v in reversed(pts) if t <= m * 60), None) if pts and pts[-1][0] >= m * 60 - 10 else None  # noqa: E731
        f = lambda v: "-" if v is None else (f"{v:.0f}" if isinstance(v, float) else str(v))  # noqa: E731
        print()
        print(f"what they talk about, at 5:00 / 10:00 / 15:00 (winners: {T['which']}):")
        for key, iss, title, _sub, unit in T["defs"]:
            us = cov["us"] if key == "sight" else T["us"].get(key, [])
            th = cov["them"] if key == "sight" else T["them"].get(key, [])
            row = lambda pts: "/".join(f(at(pts, m)) for m in (5, 10, 15))  # noqa: E731
            ws = "  ".join(row(w[2].get(key, [])) for w in T["winners"])
            print(f"  {title} {unit} ({iss}): ours {row(us)}  opponent {row(th)}  winners {ws}")
    n = {}
    for i in D.get("issues") or []:
        for a in i["asks"]:
            n[a["status"]] = n.get(a["status"], 0) + 1
    print("asks: " + ", ".join(f"{k} {v}" for k, v in sorted(n.items(), key=lambda kv: -kv[1])))


if __name__ == "__main__":
    main()
