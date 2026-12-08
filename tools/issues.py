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
    D = live.data(sys.argv[1])
    for i in D.get("issues") or []:
        print(f"#{i['n']} {i['title']} ({i['by']}, {i['on']})")
        for a in i["asks"]:
            print(f"  {ICON.get(a['status'], a['status'])} {a['ask']}")
            if a.get("v"):
                print(f"       this game: {a['v']}")
            if a.get("note"):
                print(f"       note: {a['note']}")
    n = {}
    for i in D.get("issues") or []:
        for a in i["asks"]:
            n[a["status"]] = n.get(a["status"], 0) + 1
    print("asks: " + ", ".join(f"{k} {v}" for k, v in sorted(n.items(), key=lambda kv: -kv[1])))


if __name__ == "__main__":
    main()
