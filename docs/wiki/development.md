# How it is developed

The loop a change goes through, and real games. The checks a version must pass are in [gates.md](gates.md), the tools in [tools.md](tools.md).

Owner's design, 2026-11-26. Since 2026-12-03 every change is judged first in memory: the real brain against itself
behind the world model (`play`, no engine), its record read by the same tools as a real game's, against the same
winners. A real game (with its spectator) is played whenever one is needed (owner, 2026-12-07), to check the world model and the brain
against the engine. Phase 1's real-game lanes below run when needed.

**Judging a change, in memory (the loop):**
1. **A tape of a map the winners played.** The comparison is with the players who won 1v1 on the same map
   (`runs/replays.db`), so the tape must be recorded there. A run's map is the `Current map:` line of its infolog.
   Supreme Isthmus v2.1 has 3 1v1 winner games: tapes `runs/rs276`..`rs279`, `hv001` (rs279 has the `T` lines).
   All That Glitters (rs275, e2e003) has none: use it for speed (`perf_check`), not for a comparison.
2. **Play it:** `cd core-rs && cargo build --release --target-dir target/tools3 --examples`, then
   `./target/tools3/release/examples/play.exe ../runs/rs279/g00/tape_0.txt ../runs/sim/<name> --teams 2 --minutes 8`
   (8 game minutes in about a minute). `ANV_ORDERS=1` lists every order given over another.
3. **Against the players:** `python -I tools/vs_winners.py --minutes 8 runs/sim/<name>`: the run's own map by default
   (the tape game's `script.txt`, which the world model copies beside the logs); `--map "<map>"` to name another.
   The opener (what stood before the lab, lab time, first fighter) and each minute's income, army and bank, ours
   against the winners' quartiles; the largest gap is the next thing to work on. For a winner's game building by
   building, read `built` in `runs/replays.db` (`replay_view.py` covers only the deep-captured replays).
4. **Is the world right?** `python -I tools/play_check.py runs/sim/<name>/g00 runs/rs279/g00` (the opening against
   the recorded game) and `sim_check` for the economy model. What the world does not model is listed under
   [The world model](models.md#the-world-model-games-in-memory): don't judge those parts there.
5. **Speed:** `python -I tools/perf_check.py runs/v1a42/g00:0 --to 21:00` and, for what grows with the units on the map, the 8v8 tape `runs/g8v8b/g00:0 --to 22:00` must PASS before an install; a 60-minute
   game in memory (both teams) runs in 0.78 s a minute or less (owner, 2026-12-07).
6. **A real game whenever one is needed** (`tools/swing.py`, with its spectator) to check the world and the brain
   against the engine. The goal since 2026-12-25: 4v4s against BARb hard aggressive, with one advanced lab and
   its constructors shared by the team, more extractors, and extractors upgraded early.

```mermaid
flowchart TB
    subgraph P1["Phase 1 - now"]
        direction TB
        L0["In memory: the brain against itself<br/>behind the world model, from a tape<br/><code>examples/play.rs</code>"]
        L1["real game when needed<br/>Anarvā vs BARb hard aggressive + spectator<br/><code>tools/swing.py</code>"]
        L2["1vN + swing-stop + spectator + log<br/>Anarvā vs N x BARb hard aggressive<br/><code>swing.py --n1 N</code>"]
        L3["Owner's games<br/>chat remarks -> GitHub issues<br/><code>docs/owner_feedback/</code>"]
    end
    Y["Yardstick: the players who won 1v1 on the same map<br/>opener, metal, energy, army by minute<br/><code>runs/replays.db</code>, <code>vs_winners.py --map</code>"]
    A["Awareness: what the AI knows, every 30 s<br/>army position, spread, forward share; squads, pickets;<br/>commander; map spots; sight; radars; known enemy<br/><code>[ANV-AWARE]</code>"]
    G["Offline analyst (gradient boosting)<br/>game-minute states -> next-minute swing<br/>ranks where to work; never inside the AI<br/><code>tools/analyst.py</code>"]
    S["Rust brain <code>core-rs/src/brain</code><br/>live values from unit facts and the game;<br/>no constants, dice or fitted weights"]
    C["Engine interface <code>core-rs</code><br/>unit facts, world state, orders"]
    P1 --> Y
    A --> Y
    Y -->|"swing: below the winners at minute t"| G
    G -->|"where to work"| S
    L3 -->|"issues"| S
    S --> C
```

| Part | State | Where |
|---|---|---|
| In-memory games (self-play, world model) | running: every change | `core-rs/examples/play.rs`, `runs/sim/<name>/` |
| 1v1 lane (swing-stop, spectator, logs) | a real game whenever needed | `tools/swing.py`, spectator agent notes in `docs/spectator/` |
| A game's code | every game keeps its commit; a win is tagged | `tools/swing.py` refuses to play code under `core-rs` that is not committed, writes `runs/<run>/code.json` (`commit`, `at`), and on a WIN tags that commit `win-<run>` and pushes the tag: `git checkout win-v1a44` is the code that won v1a44 |
| 2v1 lane (two Anarvā against one BARb) | running since v2a01 (2026-12-07) | `swing.py --n0 2`; each AI's lines end ` @t<team>`, split after the game into `infolog.txt` / `infolog_t1.txt` (`split_log`, `infolog_all.txt` kept whole) |
| 1vN lane | 1v2 played (v1a88 to v1a92 on Comet Catcher Remake), none won | `swing.py --n1 N` |
| Owner's games | running | `docs/owner_feedback/`, GitHub issues |
| Real self-play (engine) | available | `swing.py --opp Anarva:anarva` |
| Yardstick: the same map's 1v1 winners | running | `vs_winners.py --map "<map>"`, `swing.py` |
| Awareness | running | `[ANV-AWARE]` every 30 s |
| Offline analyst | first fit: R2 0.85 on held-out games (6787 game-minutes, 539 games, mostly older builds) | `tools/analyst.py` |

## Real games

- Test one game at a time: `python tools/swing.py runs/<name> --map "Comet Catcher Remake 1.8" --minutes 60`. It plays
  Anarvā against BARb hard aggressive to its end, marks where we first fell under the same-map 1v1 winners on
  both economy and army (`--stop` brings the early stop back), and then runs
  the post-game assessment: `tools/check_game.py` against the 1v1 winners (`runs/<name>/check_game.txt`), a crash's
  frames resolved to Rust lines (`tools/symbolize.py`), and the deep capture with the blind view of our losses
  (`tools/game_view.py`, `runs/<name>/blind.txt`).
- A change gets five such games: `tools/batch_vs_winners.sh rs087 rs088 rs089 rs090 rs091`, which ends with
  `tools/vs_winners.py` ranking the gaps to the winners.
