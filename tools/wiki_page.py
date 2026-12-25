"""The wiki (docs/wiki/*.md) as one page to click through: a sidebar of every page, the links between pages, the pages
that link back, each decision loop's flowchart with its nodes linked to their pages, `file.rs:line` references linked
to the code on GitHub, and a search over every page.

    python -I tools/wiki_page.py [out.html] [--standalone]      (default: docs/wiki/site.html)

`--standalone` writes a whole HTML document (GitHub Pages, `.github/workflows/wiki.yml`); without it the page is the
body the Artifact viewer wraps.

The pages are embedded as they are; the browser renders the Markdown (marked) and the diagrams (mermaid). Run it again
after the wiki changes (CLAUDE.md: the tools that read a changed output change with it).
"""
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
WIKI = ROOT / "docs" / "wiki"
REPO = "https://github.com/hclivess/anarva-bar-ai/blob/main/"

# the sidebar's sections: what the AI knows, what it values, what it builds, how it fights, and the pages about the
# whole. A page not named here lands in the last section, so a new page is never missing.
GROUPS = [
    ("The whole", ["index", "how-it-decides", "architecture", "decision-chain", "frame-budget", "logs", "open-gaps"]),
    ("Knowing the game", ["init", "start", "sight", "scouting"]),
    ("Valuing", ["valuation", "economy-sim", "raid-model"]),
    ("Building", ["commander", "builders", "order-search", "orders", "towers", "labs"]),
    ("Fighting", ["army", "stance", "safety-retreat"]),
    ("Working on it", ["development", "live-page", "gates", "tools", "models", "offline", "replay-findings"]),
    ("History", ["background", "rules-history"]),
]


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    out = pathlib.Path(args[0]) if args else WIKI / "site.html"
    out.parent.mkdir(parents=True, exist_ok=True)
    pages = {p.stem: p.read_text(encoding="utf-8") for p in sorted(WIKI.glob("*.md"))}
    named = {n for _, ns in GROUPS for n in ns}
    groups = [(g, [n for n in ns if n in pages]) for g, ns in GROUPS]
    rest = sorted(n for n in pages if n not in named)
    if rest:
        groups.append(("Other", rest))
    # every Rust file by its name, so `army.rs:1758` links to core-rs/src/brain/army.rs#L1758
    files = subprocess.run(["git", "ls-files", "*.rs"], cwd=ROOT, capture_output=True, text=True).stdout.split()
    by_name = {}
    for f in files:
        by_name.setdefault(pathlib.PurePosixPath(f).name, f)
    head = subprocess.run(["git", "log", "-1", "--format=%h %cs", "--", "docs/wiki"], cwd=ROOT,
                          capture_output=True, text=True).stdout.strip()
    data = {"pages": pages, "groups": groups, "files": by_name, "repo": REPO, "head": head}
    html = TEMPLATE.replace("/*DATA*/null", json.dumps(data, ensure_ascii=False).replace("</", "<\\/"))
    if "--standalone" in sys.argv:
        html = ('<!doctype html>\n<html lang="en">\n<meta charset="utf-8">\n'
                '<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">\n' + html)
    out.write_text(html, encoding="utf-8")
    print(f"{out}: {len(pages)} pages, {sum(p.count('```mermaid') for p in pages.values())} diagrams")


TEMPLATE = r"""<title>Anarvā Decision Tree</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600;700&family=IBM+Plex+Sans:ital,wght@0,400;0,500;0,600;1,400&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* Layout: a fixed index rail on the left (sections of the decision tree), the page on the right; on a phone the rail
   folds into a bar at the top. Palette from the game's two resources: metal (steel blue-grey) and energy (amber). */
:root {
  --bg: #f3f4f6; --panel: #e8eaee; --fg: #1b2230; --muted: #5a6474; --line: #cfd4dc;
  --metal: #3d5a80; --energy: #b07800; --code-bg: #e4e7ec; --hit: #ffe9a8;
  --display: "Chakra Petch", "Segoe UI", system-ui, sans-serif;
  --body: "IBM Plex Sans", "Segoe UI", system-ui, sans-serif;
  --mono: "IBM Plex Mono", ui-monospace, Consolas, monospace;
  color-scheme: light;
}
@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) {
  --bg: #12161d; --panel: #181e27; --fg: #dde3ec; --muted: #8b96a8; --line: #2a3340;
  --metal: #8fb0dc; --energy: #f0b429; --code-bg: #1f2631; --hit: #5a4510; color-scheme: dark; } }
:root[data-theme="dark"] {
  --bg: #12161d; --panel: #181e27; --fg: #dde3ec; --muted: #8b96a8; --line: #2a3340;
  --metal: #8fb0dc; --energy: #f0b429; --code-bg: #1f2631; --hit: #5a4510; color-scheme: dark; }
body { margin: 0; }
[hidden] { display: none !important; }
body { background: var(--bg); color: var(--fg); font: 15px/1.6 var(--body); }
body::before { content: ""; position: fixed; inset: 0 0 auto; height: env(safe-area-inset-top, 0px); z-index: 10; background: var(--panel); }
.shell { display: grid; grid-template-columns: 17rem minmax(0, 1fr); min-height: 100%; }
nav { position: sticky; top: env(safe-area-inset-top, 0px); height: 100vh; overflow-y: auto; background: var(--panel);
  border-right: 1px solid var(--line); padding-block: 1.25rem 2rem;
  padding-left: max(16px, env(safe-area-inset-left, 0px)); padding-right: 16px; display: flex; flex-direction: column; gap: 1rem; }
.brand { font: 700 1.25rem/1.1 var(--display); letter-spacing: .02em; }
.brand small { display: block; font: 500 .72rem/1.4 var(--mono); color: var(--muted); letter-spacing: 0; margin-top: .3rem; }
#q { width: 100%; box-sizing: border-box; font: inherit; font-size: .9rem; padding: .45rem .6rem; border: 1px solid var(--line);
  border-radius: 6px; background: var(--bg); color: var(--fg); }
#q:focus-visible, a:focus-visible, button:focus-visible { outline: 2px solid var(--energy); outline-offset: 2px; }
.grp h2 { font: 600 .7rem/1 var(--display); text-transform: uppercase; letter-spacing: .12em; color: var(--muted); margin: 0 0 .4rem; }
.grp ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 1px; }
.grp a { display: block; padding: .28rem .55rem; border-radius: 5px; color: var(--fg); text-decoration: none; font-size: .92rem; }
.grp a:hover { background: var(--code-bg); }
.grp a[aria-current="page"] { background: var(--metal); color: var(--bg); font-weight: 600; }
.hits { font-size: .85rem; display: flex; flex-direction: column; gap: .5rem; }
.hits a { color: var(--fg); text-decoration: none; display: block; padding: .35rem .5rem; border-radius: 5px; background: var(--bg); }
.hits a b { font-family: var(--display); color: var(--metal); }
.hits a span { display: block; color: var(--muted); font-size: .8rem; }
main { padding-block: 2rem 4rem; padding-left: clamp(16px, 4vw, 3.5rem); padding-right: max(16px, env(safe-area-inset-right, 0px)); min-width: 0; }
article { max-width: 54rem; }
article h1 { font: 700 2.1rem/1.15 var(--display); margin: 0 0 1rem; text-wrap: balance; }
article h2 { font: 600 1.35rem/1.25 var(--display); margin: 2.2rem 0 .6rem; padding-top: .6rem; border-top: 1px solid var(--line); text-wrap: balance; }
article h3 { font: 600 1.08rem/1.3 var(--display); margin: 1.6rem 0 .4rem; }
article p, article li { max-width: 70ch; }
article a { color: var(--metal); text-underline-offset: 2px; }
article a.page { font-weight: 600; }
article a.src { font-family: var(--mono); font-size: .86em; color: var(--energy); text-decoration: none; border-bottom: 1px dotted currentColor; }
code { font-family: var(--mono); font-size: .86em; background: var(--code-bg); padding: .08em .3em; border-radius: 4px; }
pre { background: var(--code-bg); padding: .8rem 1rem; border-radius: 6px; overflow-x: auto; }
pre code { background: none; padding: 0; }
.tbl { overflow-x: auto; margin: 1rem 0; }
table { border-collapse: collapse; font-size: .9rem; font-variant-numeric: tabular-nums; }
th, td { border-bottom: 1px solid var(--line); padding: .4rem .7rem; text-align: left; vertical-align: top; }
th { font: 600 .78rem/1.2 var(--display); text-transform: uppercase; letter-spacing: .06em; color: var(--muted); }
.loop { border: 1px solid var(--line); border-radius: 8px; padding: 1rem; margin: 1.2rem 0; background: var(--panel); overflow-x: auto; }
.loop > .cap { font: 600 .7rem/1 var(--display); text-transform: uppercase; letter-spacing: .12em; color: var(--energy); margin-bottom: .6rem; }
.loop svg { max-width: 100%; height: auto; }
.loop .err { font: .8rem var(--mono); color: var(--muted); white-space: pre-wrap; }
.loop a { cursor: pointer; }
.backlinks { margin-top: 3rem; padding-top: 1rem; border-top: 2px solid var(--metal); font-size: .9rem; }
.backlinks h2 { font: 600 .75rem/1 var(--display); text-transform: uppercase; letter-spacing: .12em; color: var(--muted); margin: 0 0 .6rem; border: 0; padding: 0; }
.backlinks ul { list-style: none; padding: 0; margin: 0; display: flex; flex-wrap: wrap; gap: .4rem; }
.backlinks a { display: inline-block; padding: .2rem .6rem; border: 1px solid var(--line); border-radius: 999px; text-decoration: none; color: var(--metal); }
.pager { display: flex; justify-content: space-between; gap: 1rem; margin-top: 2rem; font-size: .9rem; }
.pager a { color: var(--metal); text-decoration: none; }
mark { background: var(--hit); color: inherit; }
#menu { display: none; }
@media (max-width: 760px) {
  .shell { grid-template-columns: minmax(0, 1fr); }
  nav { position: sticky; height: auto; max-height: none; border-right: 0; border-bottom: 1px solid var(--line); z-index: 5;
    padding-right: max(16px, env(safe-area-inset-right, 0px)); padding-block: .7rem; gap: .6rem; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: .6rem; }
  #menu { display: inline-block; font: 600 .85rem var(--display); padding: .35rem .7rem; border: 1px solid var(--line);
    border-radius: 6px; background: var(--bg); color: var(--fg); }
  nav:not(.open) .fold { display: none; }
  .fold { max-height: 70vh; overflow-y: auto; display: flex; flex-direction: column; gap: 1rem; }
  main { padding-left: max(16px, env(safe-area-inset-left, 0px)); }
  article h1 { font-size: 1.6rem; }
}
@media (min-width: 761px) { .fold { display: flex; flex-direction: column; gap: 1rem; } }
</style>
<div class="shell">
  <nav id="nav">
    <div class="row">
      <div class="brand">Anarvā decision tree<small id="ver"></small></div>
      <button id="menu" aria-expanded="false" aria-controls="fold">Pages</button>
    </div>
    <div class="fold" id="fold">
      <input id="q" type="search" placeholder="Search every page" aria-label="Search every page" autocomplete="off">
      <div class="hits" id="hits" hidden></div>
      <div id="toc"></div>
    </div>
  </nav>
  <main><article id="page"><p>Loading the wiki…</p></article></main>
</div>
<script src="https://cdnjs.cloudflare.com/ajax/libs/marked/12.0.2/marked.min.js"></script>
<script src="https://cdnjs.cloudflare.com/ajax/libs/mermaid/10.9.1/mermaid.min.js"></script>
<script>
const W = /*DATA*/null;
const order = W.groups.flatMap(g => g[1]);
const title = n => { const m = /^#\s+(.+)$/m.exec(W.pages[n] || ""); return m ? m[1].trim() : n; };
const esc = s => s.replace(/[&<>"]/g, c => ({"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;"}[c]));
document.getElementById("ver").textContent = `${order.length} pages · wiki at ${W.head}`;

// which pages link to which: Markdown links to page.md and diagram click lines to "#page"
const links = {};
for (const [n, md] of Object.entries(W.pages)) {
  const to = new Set();
  for (const m of md.matchAll(/\]\(([\w-]+)\.md(#[\w-]*)?\)/g)) to.add(m[1]);
  for (const m of md.matchAll(/click\s+\w+\s+"#([\w-]+)"/g)) to.add(m[1]);
  to.delete(n);
  links[n] = to;
}
const back = n => order.filter(o => links[o] && links[o].has(n));

// the sidebar
const toc = document.getElementById("toc");
toc.innerHTML = W.groups.map(([g, ns]) => `<div class="grp"><h2>${esc(g)}</h2><ul>${
  ns.map(n => `<li><a href="#${n}" data-page="${n}">${esc(title(n))}</a></li>`).join("")}</ul></div>`).join("");

const dark = () => {
  const t = document.documentElement.dataset.theme;
  return t ? t === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
};
mermaid.initialize({ startOnLoad: false, securityLevel: "loose", theme: dark() ? "dark" : "neutral",
  flowchart: { htmlLabels: true, curve: "basis" }, fontFamily: "IBM Plex Sans, system-ui, sans-serif" });

marked.use({ gfm: true, renderer: {
  code(code, lang) {
    if ((lang || "").trim() === "mermaid") return `<div class="loop"><div class="cap">Decision loop</div><pre class="mm">${esc(code)}</pre></div>`;
    return `<pre><code>${esc(code)}</code></pre>`;
  },
  table(header, body) { return `<div class="tbl"><table><thead>${header}</thead><tbody>${body}</tbody></table></div>`; },
} });

// `army.rs:1758` (in text or in code) links to the line on GitHub
function linkSources(root) {
  const re = /\b((?:[\w-]+\/)*[\w-]+\.rs)(?::(\d+))?/g;
  const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, { acceptNode: t =>
    t.parentElement.closest("a, pre, .loop") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT });
  const nodes = [];
  while (walk.nextNode()) nodes.push(walk.currentNode);
  for (const t of nodes) {
    const s = t.nodeValue;
    re.lastIndex = 0;
    if (!re.test(s)) continue;
    re.lastIndex = 0;
    const frag = document.createDocumentFragment();
    let at = 0, m;
    while ((m = re.exec(s))) {
      const name = m[1].split("/").pop();
      const path = m[1].startsWith("core-rs/") ? m[1] : W.files[name];
      if (!path) continue;
      frag.append(s.slice(at, m.index));
      const a = document.createElement("a");
      a.className = "src";
      a.href = W.repo + path + (m[2] ? "#L" + m[2] : "");
      a.target = "_blank"; a.rel = "noopener";
      a.textContent = m[0];
      frag.append(a);
      at = m.index + m[0].length;
    }
    frag.append(s.slice(at));
    t.replaceWith(frag);
  }
}

let seq = 0;
async function show(n, mark) {
  if (!W.pages[n]) n = "index";
  const art = document.getElementById("page");
  // a page's links outside the wiki are relative to docs/wiki: pictures come from the repository's raw files
  const out = p => new URL(p, "https://x/docs/wiki/").pathname.slice(1);
  art.innerHTML = marked.parse(W.pages[n]).replace(/(<img[^>]*? src=")(\.\.\/[^"]+)"/g,
    (_, a, p) => a + W.repo.replace("github.com", "raw.githubusercontent.com").replace("/blob/", "/") + out(p) + '"');
  for (const a of art.querySelectorAll("a[href]")) {
    const m = /^([\w-]+)\.md(#[\w-]*)?$/.exec(a.getAttribute("href"));
    if (m && W.pages[m[1]]) { a.href = "#" + m[1]; a.className = "page"; }
    else if (/^\.\.\//.test(a.getAttribute("href"))) {
      const [p, h] = a.getAttribute("href").split("#"); a.href = W.repo + out(p) + (h ? "#" + h : ""); a.target = "_blank"; a.rel = "noopener";
    }
    else if (/^https?:/.test(a.getAttribute("href"))) { a.target = "_blank"; a.rel = "noopener"; }
  }
  linkSources(art);
  const bl = back(n), i = order.indexOf(n);
  art.insertAdjacentHTML("beforeend",
    (bl.length ? `<section class="backlinks"><h2>Pages that lead here</h2><ul>${bl.map(b => `<li><a href="#${b}">${esc(title(b))}</a></li>`).join("")}</ul></section>` : "") +
    `<div class="pager">${i > 0 ? `<a href="#${order[i - 1]}">← ${esc(title(order[i - 1]))}</a>` : "<span></span>"}${
      i < order.length - 1 ? `<a href="#${order[i + 1]}">${esc(title(order[i + 1]))} →</a>` : ""}</div>`);
  for (const a of toc.querySelectorAll("a")) a.dataset.page === n ? a.setAttribute("aria-current", "page") : a.removeAttribute("aria-current");
  document.title = (n === "index" ? "" : title(n) + " · ") + "Anarvā Decision Tree";
  if (mark) highlight(art, mark);
  window.scrollTo(0, 0);
  // the diagrams: each node with a click line goes to its page
  for (const pre of art.querySelectorAll("pre.mm")) {
    const src = pre.textContent, id = "mm" + (++seq);
    try {
      const { svg, bindFunctions } = await mermaid.render(id, src);
      const box = document.createElement("div");
      box.innerHTML = svg;
      pre.replaceWith(box);
      if (bindFunctions) bindFunctions(box);
      for (const a of box.querySelectorAll("a")) {
        const h = a.getAttribute("href") || a.getAttribute("xlink:href") || "";
        if (h.startsWith("#")) { a.removeAttribute("target"); a.addEventListener("click", e => { e.preventDefault(); location.hash = h; }); }
      }
    } catch (e) {
      document.getElementById("d" + id)?.remove();
      pre.outerHTML = `<div class="err">This diagram did not parse (${esc(String(e.message || e).split("\n")[0])}):\n${esc(src)}</div>`;
    }
  }
}

function highlight(root, q) {
  const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const low = q.toLowerCase(), nodes = [];
  while (walk.nextNode()) if (walk.currentNode.nodeValue.toLowerCase().includes(low)) nodes.push(walk.currentNode);
  for (const t of nodes) {
    const s = t.nodeValue, i = s.toLowerCase().indexOf(low);
    const mk = document.createElement("mark");
    mk.textContent = s.slice(i, i + q.length);
    t.replaceWith(s.slice(0, i), mk, s.slice(i + q.length));
  }
  root.querySelector("mark")?.scrollIntoView({ block: "center" });
}

// search: every page, with the line it was found in
const q = document.getElementById("q"), hits = document.getElementById("hits");
let lastQ = "";
q.addEventListener("input", () => {
  const s = q.value.trim(); lastQ = s;
  if (s.length < 2) { hits.hidden = true; toc.hidden = false; return; }
  const low = s.toLowerCase(), found = [];
  for (const n of order) {
    const lines = W.pages[n].split("\n").filter(l => l.toLowerCase().includes(low) && !/^\s*(click|```)/.test(l));
    if (lines.length) found.push([n, lines.length, lines[0].replace(/[#*`|>]/g, "").trim()]);
  }
  hits.innerHTML = found.length ? found.map(([n, k, l]) => {
    const i = l.toLowerCase().indexOf(low), a = Math.max(0, i - 40);
    return `<a href="#${n}" data-q="1"><b>${esc(title(n))}</b> · ${k}<span>${a ? "…" : ""}${esc(l.slice(a, i + s.length + 60))}…</span></a>`;
  }).join("") : `<span>Nothing on any page matches “${esc(s)}”.</span>`;
  hits.hidden = false; toc.hidden = true;
});
hits.addEventListener("click", e => {
  const a = e.target.closest("a"); if (!a) return;
  e.preventDefault();
  const n = a.getAttribute("href").slice(1);
  if (location.hash === "#" + n) show(n, lastQ); else { pending = lastQ; location.hash = n; }
});
let pending = "";

const menu = document.getElementById("menu"), nav = document.getElementById("nav");
menu.addEventListener("click", () => { const o = nav.classList.toggle("open"); menu.setAttribute("aria-expanded", o); });
const route = () => { nav.classList.remove("open"); menu.setAttribute("aria-expanded", "false");
  const m = pending; pending = ""; show(location.hash.slice(1) || "index", m); };
addEventListener("hashchange", route);
route();
</script>
"""

if __name__ == "__main__":
    main()
