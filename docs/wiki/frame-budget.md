# Frame budget: the work spread over frames by count

**Removed 2026-12-04** (owner: "remove the frame cap", "it hides issues"): `Budget::take` no longer cuts a pick and the
army share has no ceiling. A pick cut at its share began again: 1,558 searches begun in minute 18, 18 finished (sim q18);
none cut, 38 (sim q19). The page is kept as the record of how it worked.

The engine runs 30 frames a game second, so one frame has 1000/30 = 33.3 ms in all, the engine's own work included.
An AI frame longer than that stalls the game by itself. This page describes how Anarvā keeps every frame under that:
the work of one decision cycle is spread over the frames between slow updates, and the share each frame takes is
**counted** (cache misses, plans played, army passes), **never timed**. The same game tape therefore takes the same
decisions on any machine, fast or slow (owner, 2026-12-02: "i think the catch up actually ruins your entire decision
tree"; commit 800fce3).

Why: rs266 (59 minutes, about 450 units, Anarvā against Anarvā) froze the owner's game. Whole updates of AI work fell
on single frames: replayed to 31:00 the worst frame was 557 ms, 172 ms of builders and 378 ms of army on f=54360, 113
frames a minute over 33 ms, while the 14 frames between slow updates did nothing (`mod.rs:1683` comment). At 37:00 one
292 ms frame held `army.raiders=166/89` and `rd.stand=111/50766` (ms/calls). The first pick of each update did the
whole update's looking in one frame (`options` 45 ms on one frame, 375-386 plans on f=14).

## The cycle

`SLOW = 15` (`mod.rs:57`) is the engine's unit slow-update period (UNIT_SLOWUPDATE_RATE): an order given on any frame
of it acts no sooner than its end, so what a decision weighs is the same on all its frames. `FPS = 30` (`mod.rs:67`).
`Brain::on_frame` (`mod.rs:1674`) sorts each frame into one of three kinds:

| Frame | Condition | What runs | Code |
|---|---|---|---|
| Every frame | always | the wreck watch (on slow frames), the start store once, the order watch | `mod.rs:1682`, `mod.rs:1702` |
| Slow pass | `f % 15 == 0` | world read, sight, their income, H, safety, D-gun, the builders' queue and its first pick, the labs, `[ANV-SIM]` every 5 s, `[ANV-RAID]` every 30 s, `check` and `[ANV-TIME]` every 60 s | `mod.rs:1987` |
| Army tick | `f % 30 == 7` | its own world read (`world.refresh`, `new_epoch`), then `army_tick` | `mod.rs:1915` |
| Any other frame | an army run cut short, or a builder queued | the army run goes on (`army_share`), then the next pick (`pick_next`) | `mod.rs:1681` |

The army tick's frame is `SLOW / 2 = 7` frames after a slow pass and 8 before the next: the frame farthest from the slow
passes on either side. On the slow pass's own frame it stacked on the builders' job search (rs266 f=54360 above). The
army frame carries no pick; a slow frame carries no army run (`army_share` leaves it out of its count). On its frame the
army decides only on an event or an enemy that walked out of what it weighed; otherwise the tick is held
([army.md](army.md), `[ANV-HOLD]`).

Every memo (`memo::Memo`, `memo.rs:54`) lets its answers go by its `Forget` rule (`memo.rs:19`). The job search's
(`held_cache`, `raid_first_cache`, `back_cache`, `cv_cache`, `spot_hold_cache`, ...) are `Forget::Update`: kept for the
update they were filled in, `period() = epoch / SLOW`
(`mod.rs:1473`), where `epoch` is the frame of the last world read (`new_epoch`, `mod.rs:1551`). The army frame's read
falls in the same period as the slow pass before it, so builders weighed one a frame after a slow update share the memos
as if they were weighed together. `new_epoch` also empties `en_cache` and notes a building gone since the last read
(`static_gone`).

## Builder picks: one per frame from `pick_queue`

`builders()` (`econ.rs:4510`) runs on the slow pass. It ends the walks that do not get there (`[ANV-STUCK]`), lists
the free builders, and queues them instead of weighing them all at once (`econ.rs:4688`):

- the builders with nothing to do first, then the waiting ones (a helper on `Job::Assist`, or one whose last weighing
  found nothing, `found_nothing`), the longest unweighed first;
- only one waiting builder a slow update: it is building or helping already, and weighing it again only asks whether a
  better job came up (40 helpers weighed every slow update took 170 s of compute per game minute, rs228 f=48600);
- a pick cut short in the last update goes first (`pick_cut`, `econ.rs:4514`);
- a waiting builder whose inputs have not changed since its last weighing (`PickKey`: wrecks, base, enemies known,
  claims, the economy's class) is passed (`[ANV-SEARCH] ... unchanged:n`), not weighed again.

`builders()` then calls `pick_next` once; each later frame of the update calls it again (`mod.rs:1683`).
`pick_next` (`econ.rs:4743`) pops the next builder, passes over one that is gone, now in the army or a fight, or was
given a job since it was queued (its `job_frame` changed), reads its position and health afresh (the world was read up
to 14 frames before) and weighs it (`weigh_builder`, `econ.rs:4875`). One builder a frame at most.

### The counted share: `may_miss(LOOK / PLAN)`

A pick's cost is in two kinds of look (`budget.rs:9`), counted apart because a plan costs as much as hundreds of cache
misses (counted as one kind, the misses before a plan grew the share past every plan: 386 plans on one frame):

- `LOOK`: a cache miss in the job search, taken by `Brain::memo` (`mod.rs:1529`) for every memo it reads
  (`spot_held_memo` `est/hold.rs:17`, `raid_first_memo` `est/raid.rs:546`, a spot's win-back `est/hold.rs:84`,
  `constructor_value` `econ.rs:4968`); a constructor's open spots are taken together (`may_take(SPOT, n)`, `econ.rs:7485`);
- `PLAN`: an order played in the economy simulator by the order search (`may_take(PLAN, n)`, `econ.rs:5864`, see
  [order-search.md](order-search.md)).

Before the weighing `pick_next` sets each kind's allowance (`econ.rs:4785`):

```
left  = SLOW - 1 - f % SLOW                  frames left in this update after this one
share = now                    if now > last  (this update has filled more than the whole last one)
        (last + left) / (left + 1)  otherwise (the last update's count over the frames left)
miss_left[k] = max(share, 1)
```

`miss_now` counts the looks of each kind this update and `miss_last` the whole last update (`may_miss_period`,
`mod.rs:1466`, rolls them when `period()` moves). The first update has no `last`, and an update that has already filled
more than the last one says nothing of what is left: each frame then takes as many as the update's frames before it
together, which leaves one frame about half of it at most.

`may_miss(k)` (`Budget::take`, `brain/budget.rs`) takes one look of kind `k` from `miss_left`. Once a kind runs out it sets `miss_over`,
which holds until the pick ends: every later `may_miss` of either kind says no, `jobs` returns empty
(`econ.rs:2058`), the order search returns (`econ.rs:6042`), and the weighing gives no order. A cut look's answer is
never stored in a memo (`Brain::keep`, `mod.rs:1519`, checks `budget.cut()` before each insert), so nothing decided on a cut answer survives.
Outside a pick the allowance is unlimited (`i64::MAX`).

### A cut pick carries on

When `miss_over` is still set after `weigh_builder` (`econ.rs:4843`) the builder goes back to the head of the queue,
`pick_cut` holds it (with the job frame it was queued at). Next frame it goes on with what it
found:

- `pick_jobs` (`econ.rs:4935`): the builder's `Eco` and the job list it drew. Drawn again, the sites moved and none of
  the plans played was met again (rs266 replayed: the first search done only at f=59, 364 plans on that frame).
- `plan_seen` (`econ.rs:5532`): the orders it played so far, by job kind and site, with their worth.
- the memos of the update: every look not cut is stored and found again.

A pick done in full clears `pick_cut`, `pick_jobs` and `plan_seen`. A pick not done when its update ends goes on into
the next (queued first again), where its share is spread by what this update filled.

## The army tick spread: `army_share` and `ArmyRun`

`army_tick` (`army.rs:2942`) on its frame starts a run (`army_start`, `army.rs:2973`: the members, the wedged, the
group spacing, `hunt`, `scout`) unless a run is still going, and hands it to `army_loop` (`army.rs:3045`). The loop is
made of passes: each intercept takes the members it needs and the rest decide again, until the army's own decision
(see [army.md](army.md)). Each frame takes its share of the passes (`army_share`, `army.rs:2878`):

```
tick  = (f - 7) div 30
left  = frames after this one up to the next tick, slow frames left out
share = now                    if now > last
        (last + left) / (left + 1)  otherwise
```

where `army_passes` holds (passes this tick, passes the last tick, the tick). When the share is spent with members
still to decide, the loop stores an `ArmyRun` (`army.rs:15`: the members still to decide, the raiders already met
(`covered`), the posts given so far and their raiders, whether the posts already out were carried (`carried`), and the
notes still to log) and returns (`army.rs:3181`). The next frame's `army_tick` takes the run up,
keeping only members still ours and not away. The posts are given to the units, and the notes logged, only once the run
ends (`army.rs:5391`), so a cut run never sends half an order. All on the tick's frame, 76 passes took 40-57 ms and 31
frames a minute went over at 35:00 (rs266 replayed).

Within one frame the passes also share what does not change between them: `stand_s` (what our towers and commander
hold at a building against a raider's kind), the memo of the attack and raider values for an unchanged body, and the
enemy groups.

## Measured, not used: `[ANV-TIME]`

The clock is read only to report. `frame_cost` (`mod.rs:1630`) keeps the minute's worst frame, its split by part and the
frames over 33.3 ms; `job_done` and `time_part` add named parts (`w.refresh`, `army.hunt`, `memo.held_miss`, ...). Every
60 s two lines are logged ([logs.md](logs.md)):

```
[ANV-TIME] f= ms per minute: world= safety= builders= factories= army= total= own= enemies= worst= over= worst_at= worst_parts=w/s/b/f/a worst_jobs=name=ms/calls,...
[ANV-TIME] f= jobs ms/calls: name=ms/calls ... asker@where=ms/calls ...
```

No decision reads them.

## The gate: `tools/perf_check.py`

`python -I tools/perf_check.py [run/gNN:team ...] [--to m:ss]` builds the `decide` example into `target/tools2` (never
the release target a game may hold), replays each game's tape through the current code with `--grep ANV-TIME`, and fails
on any minute whose `over` is above 0, that is on any frame over 33.3 ms. For each game it prints the slowest frame, the
heaviest minute and that minute's parts, and for each failing minute its worst frame's ten heaviest jobs. It also fails a
replay that froze: a minute in which the live game picked and the replay neither picked, took a planned job, nor ended a
search (`[ANV-SEARCH] total=`: a helper that weighed and kept helping decided too), and any part (`[ANV-TIME] jobs`
`name=ms/calls`) called 13,000 times or more in one game minute (`CALLS_MAX`, owner 2026-12-08: "nothing is allowed to
run 13k a minute"; a kept answer read again is a map lookup and is not a part, the work is its miss: `cv.hold_miss`, not
the read); any part called more than once a frame on the minute (`PART_MAX`, 2,160) and all parts together over 35,000 calls a game minute (`ALL_MAX`; owner, 2026-12-10 at 15,000, 2026-12-15 to 35,000); engine walks are one per 10 frames (`engine_walk`, `WALK_FRAMES`). The default set is rs266,
both teams (the game that froze). It is run before every install that touches the brain.

Result on 800fce3 (PROGRESS.md, 2026-12-02): PASS, slowest frame 31 ms at 1:00, heaviest minute 7.1 s of AI at 36:00
(163 of ours, 177 theirs). Decisions replayed on rs269-272 (`decide`): army modes match the recorded games within 1-2%
(rs270 exact, rs271 816 defend against 823), the rest from a pick or a pass landing a frame or two later.

## The loop

```mermaid
flowchart TD
    F["Engine frame f"] --> K{"f mod 15 and f mod 30"}
    K -->|"f mod 15 = 0"| S["Slow pass: world read, sight, safety, D-gun"]
    S --> Q["builders: queue free builders"]
    Q --> P["pick_next: one builder"]
    S --> L["factories"]
    K -->|"f mod 30 = 7"| A["army_tick: world read, start or resume run"]
    K -->|"other frame"| R{"ArmyRun or pick_queue?"}
    R -->|"run"| A
    R -->|"queue"| P
    P --> SH["share per kind from miss_last and frames left"]
    SH --> W["weigh_builder: jobs and plans via may_miss"]
    W -->|"miss_over"| CUT["pick_cut, keep pick_jobs and plan_seen"]
    CUT -->|"next frame"| P
    W -->|"done"| O["Build or help order"]
    A --> AS["army_share passes"]
    AS -->|"share spent"| RUN["store ArmyRun"]
    RUN -->|"next frame"| A
    AS -->|"all decided"| AO["posts and army orders"]
    O --> F
    AO --> F
    click S "#sight"
    click W "#builders"
    click O "#orders"
    click AO "#army"
    click L "#labs"
```
