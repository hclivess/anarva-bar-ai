"""End to end on the headless engine: the installed AI plays a short game, and the game is checked from its record.

    python -I tools/e2e.py runs/e2e001 [--map "All That Glitters v2.2.3"] [--game-minutes 6]
    python -I tools/e2e.py runs/e2e001 --only-check      # check a game already played

The game runs through `run_match.py` (the harness the test games use: Anarva against BARb, start chosen in game,
Armada against Cortex so the matchup is fixed), with the game-time cap at `--game-minutes`. The checks, each PASS or
FAIL with what it read:

  loaded     the AI started (`[ANV-INIT]`), with defs and spots read
  start      it chose its own start (`[ANV-START]`) before frame 0
  builds     its builders took jobs (`[ANV-PICK]`, `[ANV-ORDER]`) and its lab made units (`[ANV-FAC]`)
  economy    the economy model ran (`[ANV-SIM]`) and the per-minute checklist line came (`[ANV-CHECK]`)
  army       the army was commanded: its body (`[ANV-ARMY]`) or the parties it sent (`[ANV-RAIDP] sent`)
  orders     resent orders are not, most of them, "held" the frame after their resend: that is a stale queue, every order
             read as lost and the slowest order climbing 2 frames a time (e2e001: 17 of 19, 30 to 64). One late order
             landing just after its resend happens (e2e003: 1 of 4, a Solar at 46 frames; delays 30 33 44 46 49, as
             rs275's 31 33 42 before the queue cache)
  reached    the game reached the cap: the last frame the AI logged is within one minute of it
  clean      no panic of the core, no error line from the AI (the harness's own widget errors are not the AI's)
  record     the demo and the decision tape are on disk and not empty (a game must leave its full record)
  replay     the tape replays to the same log (`decide --check`): the AI is deterministic on its own senses

It tests the AI that is installed: build, `perf_check`, `install.ps1` first. Exit status 0 only if every check passes.
"""
import argparse
import glob
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
FPS = 30


def play(out, a):
    cmd = [sys.executable, '-I', os.path.join(HERE, 'run_match.py'), out, '--ai0', 'Anarva:anarva', '--ai1', 'BARb:hard_aggressive',
           '--map', a.map, '--game-minutes', str(a.game_minutes), '--minutes', str(a.wall_minutes), '--side0', 'Armada',
           '--side1', 'Cortex', '--startpostype', '2', '--tape-teams', '0']
    print('playing:', ' '.join(cmd[2:]), flush=True)
    subprocess.run(cmd, check=False)


def check(g, a):
    log = os.path.join(g, 'infolog.txt')
    res = []

    def put(name, ok, what):
        res.append((name, ok))
        print(f'{"PASS" if ok else "FAIL"}  {name:8s} {what}')

    if not os.path.exists(log):
        put('loaded', False, f'no infolog at {log}')
        return False
    text = open(log, encoding='utf-8', errors='replace').read().split('\n')
    tags = {}
    last_f = -1
    for l in text:
        m = re.search(r'\[ANV-([A-Z-]+)\]', l)
        if not m:
            continue
        tags.setdefault(m.group(1), []).append(l)
        f = re.search(r'\]\[f=(-?\d+)\]', l)
        if f:
            last_f = max(last_f, int(f.group(1)))
    n = lambda t: len(tags.get(t, []))
    # (the line with the defs and spots: [ANV-INIT] also tells the defs read in full and the blocked ones, first)
    init = next((l for l in tags.get('INIT', []) if 'defs=' in l), (tags.get('INIT') or [''])[0])
    put('loaded', n('INIT') > 0 and 'defs=' in init and 'spots=' in init, init.split('[ANV-INIT]')[-1].strip() or 'no [ANV-INIT]')
    st = tags.get('START', [])
    pre = [l for l in st if '[f=-0' in l]
    put('start', bool(pre), f'{len(st)} [ANV-START] lines, {len(pre)} before frame 0')
    put('builds', n('PICK') > 0 and n('ORDER') > 0 and n('FAC') > 0, f'PICK={n("PICK")} ORDER={n("ORDER")} FAC={n("FAC")}')
    put('economy', n('SIM') > 0 and n('CHECK') > 0, f'SIM={n("SIM")} CHECK={n("CHECK")}')
    sent = parties_sent(tags.get('RAIDP', []))
    put('army', n('ARMY') > 0 or sent > 0, f'ARMY={n("ARMY")} parties sent={sent}')
    resent = {}
    for l in tags.get('ORDER', []):
        m = re.search(r'f=(\d+) u=(\d+) build \S+ resent', l)
        if m:
            resent[(m.group(2), int(m.group(1)))] = l
    stale = [l for l in tags.get('DELAY', []) if (m := re.search(r'f=(\d+) u=(\d+)', l))
             and (m.group(2), int(m.group(1)) - 1) in resent]
    put('orders', 2 * len(stale) <= len(resent), f'{len(resent)} resent, {len(stale)} held the frame after their resend, '
        f'{n("DELAY")} [ANV-DELAY]' + (f': {stale[-1].split("[ANV-DELAY]")[-1].strip()[:90]}' if stale else ''))
    cap = int(a.game_minutes * 60 * FPS)
    put('reached', last_f >= cap - 60 * FPS, f'last AI frame {last_f} ({last_f / FPS / 60:.1f} min) of the cap {cap}')
    panic = [l for l in text if 'panicked' in l or 'RUST_BACKTRACE' in l]
    lua = [l for l in text if 'Skirmish AI <Anarv' in l and re.search(r'error|failed', l, re.I) and '[ANV-' not in l]
    put('clean', not panic and not lua, f'{len(panic)} panic lines, {len(lua)} AI error lines'
        + (f': {(panic or lua)[0][:120]}' if panic or lua else ''))
    demos = glob.glob(os.path.join(g, 'demos', '*.sdfz'))
    tape = os.path.join(g, 'tape_0.txt')
    dsz = max((os.path.getsize(d) for d in demos), default=0)
    tsz = os.path.getsize(tape) if os.path.exists(tape) else 0
    put('record', dsz > 0 and tsz > 0, f'demo {dsz} bytes, tape {tsz} bytes')
    if tsz > 0:
        core = os.path.abspath(a.core)
        if edited(core):
            put('replay', False, f'not judged: {core} has edits that are not committed, the installed AI does not; give '
                '--core the core-rs of the checkout it was built from')
            print(f'FAIL: {sum(o for _, o in res)} of {len(res)} checks ({g})')
            return False
        r = subprocess.run(['cargo', 'run', '--profile', 'quick', '--locked', '--target-dir',
                            os.path.join(ROOT, 'core-rs', 'target', 'ag_quick'), '--example', 'decide',
                            '--', os.path.abspath(g), '--check'],
                           cwd=core, capture_output=True, text=True, encoding='utf-8', errors='replace')
        v = [l for l in r.stderr.split('\n') if l.startswith('check:') or l.startswith('  game:') or
             l.startswith('  replay:')]
        put('replay', any('the replay matches the game' in l for l in v), ' | '.join(v)[:300] or r.stderr[-300:])
    else:
        put('replay', False, 'no tape')
    ok = all(o for _, o in res)
    print(f'{"PASS" if ok else "FAIL"}: {sum(o for _, o in res)} of {len(res)} checks ({g})')
    return ok


def parties_sent(lines):
    """How many attack parties were sent: with every fighter out in one there is no body to log (v1a229's install, 6 minutes:
    16 lines of parties, none of the body, and the army told as not commanded)"""
    return sum(1 for l in lines if re.search(r'\[ANV-RAIDP\] f=\d+ sent n=', l))


def edited(core):
    """Whether the code in this `core-rs` differs from its commit. The replay is built from it, and edited code parts from a
    game the installed AI played: f9ea145 was told as 9 of 10 over a log line changed after the install (2026-12-25)."""
    r = subprocess.run(['git', 'status', '--porcelain', '--', '.'], cwd=core, capture_output=True, text=True)
    return r.returncode != 0 or bool(r.stdout.strip())


def engine_of_ours(tasks):
    """Whether a headless engine is in this `tasklist`. The owner's own game (`spring.exe`) is none of ours: a headless game
    may run beside it (owner, 2026-12-03: "you can run simultion when im playing too" / "and headless")."""
    return re.search(r'^spring-headless', tasks, re.I | re.M) is not None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('out')
    ap.add_argument('--map', default='All That Glitters v2.2.3')
    ap.add_argument('--game-minutes', type=float, default=6.0)
    ap.add_argument('--wall-minutes', type=float, default=20.0, help='wall-clock limit of the harness')
    ap.add_argument('--only-check', action='store_true')
    ap.add_argument('--core', default=os.path.join(ROOT, 'core-rs'),
                    help='the core-rs the installed AI was built from: the replay is built from it')
    a = ap.parse_args()
    g = os.path.join(a.out, 'g00') if os.path.isdir(os.path.join(a.out, 'g00')) or not a.only_check else a.out
    if not a.only_check:
        # bytes: the number format of a Czech Windows is no UTF-8
        if engine_of_ours(subprocess.run('tasklist', capture_output=True).stdout.decode('ascii', 'replace')):
            sys.exit('an engine is running: one game at a time')
        play(g, a)
    sys.exit(0 if check(g, a) else 1)


if __name__ == '__main__':
    main()
