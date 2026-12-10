# g8v8a: spectator note

8 Anarvā (Armada, teams 0-7, allyteam 0) against 8 BARb hard (Cortex, teams 8-15) on All That Glitters Extended
v1.0.2 (15360x10240), code 099b344. Launched 16:20:41 by `tools/swing.py runs/g8v8a --n0 8 --n1 8`, ended 16:40:11.
The purpose was to check the owner's report that a 7v7 on this map lagged at once. The game tests performance (shared
ground pieces, the start guess) and team play.

Sources: written while the game played, from the infolog. After the end swing.py split it: `infolog.txt` is now t0's,
`infolog_t1..t7.txt` each AI's, and `infolog_all.txt` holds all of them. The numbers below come from `infolog_all.txt`
and `runs/g8v8a.log`. The live page was not running (`localhost:8790` did not answer), so `/api/flags` was not read.

## 0. Summary

- **Result: LOSS at 29:19** (`[HARNESS] RESULT winners=1` at f=52765). The last of ours fell between 25:00 and
  29:19, in this order:
  - t5 had no units at 25:00;
  - t0 and t6 at 26:00;
  - t4 at 28:00;
  - t2 at 29:00;
  - t1, t3 and t7 last (5, 1 and 50 units at 29:00).
- **Load: 40.2 s to frame 0.** Sharing worked: ground pieces took 1,300 ms in the first AI and 22-23 ms in the other seven.
- **Lag: reproduced, and it comes from the AIs.** From 18:00 the 8 Anarvās spent 39-63 s of CPU per game minute
  (65-105% of real time). Frames of 200-575 ms were routine, and the worst frame was 1,043 ms. The largest part was
  `army.raidp`, a once-a-second search over every enemy spot that found nothing.

## 1. Load and start

- Launch to frame 0: **40.2 s wall** (infolog t=0 to `[f=0000000]` at t=40.24 s).
  - Engine load (map 252 MB, defs, PFS 1.5 s, LuaRules/LuaUI) to "Loading Skirmish AIs": 23.1 s.
  - The 8 Anarvās initialised one after the other: 23.1 s to 39.2 s (16.1 s). BARb's 8 then took about 1 s (39.2-40.2 s).
- Per Anarvā (`[ANV-TIME] start ms`, `[ANV-START] ground pieces`, `[ANV-THEIRSTART] ms`):

| AI | brain ms | start ms | ground pieces | THEIRSTART theirs ms | wall for this AI |
|---|---|---|---|---|---|
| t0 | 3,612 | 1,904 | 12 move types in **1,300 ms** | 1,290 (players=541) | 23.6-29.1 s (5.5 s) |
| t1 | 103 | 1,441 | 23 ms | 0 (players=43) | 29.1-30.6 s |
| t2 | 102 | 1,355 | 23 ms | 0 | 30.6-32.1 s |
| t3 | 102 | 1,331 | 22 ms | 0 | 32.1-33.5 s |
| t4 | 101 | 1,328 | 22 ms | 0 | 33.5-35.0 s |
| t5 | 100 | 1,327 | 22 ms | 0 | 35.0-36.4 s |
| t6 | 101 | 1,310 | 22 ms | 0 | 36.4-37.8 s |
| t7 | 101 | 1,319 | 22 ms | 0 | 37.8-39.2 s |

- **Sharing worked**: the ground pieces were built once (1,300 ms at t0) and the other seven took 22-23 ms; their-start
  was computed once (1,290 ms) and reused (0 ms). Brain setup fell from 3,612 to ~100 ms after the first.
- What still costs each AI ~1.3 s, unshared: the start search after `allies seen` (~0.8 s, t1: 29.19 -> 29.99 s,
  `cands=504`) and `fields to 437 spots for 6 builder move types: 2622 ... in 583 ms` (the same 583 ms in every AI).
  Eight AIs pay 7 x ~1.3 s = ~9 s of the 40 s load for these two.
- No Watchdog hang line (WatchDog hang-timeout 30 s installed; none fired).
- All 8 of ours share one start box (0,0)-(3840,2560); all assumed the same single enemy start (12028,9638) out of
  the enemy box centre (13440,8960) for `n_their=8`.

## 2. Frame cost

`[ANV-TIME] f=N ms per minute: ... total= worst= over=` per AI (`@tN`); wall = infolog `t=` when frame N was reached.

| game min | wall at min | wall s for that game min | total ms t0..t7 | sum of 8 | worst frame (AI) | frames >33 ms (sum) |
|---|---|---|---|---|---|---|
| 1 | 0:43 | (load) | 87 113 82 81 68 376 117 80 | 1,004 | 227 (t5, `plans`) | 5 |
| 5 | 0:58 | 5.7 | 194 225 205 178 445 531 339 374 | 2,491 | 64 (t1) | 3 |
| 10 | 1:55 | 17.4 | 459 721 995 541 765 1718 1294 1592 | 8,085 | 128 (t5) | 33 |
| 13 | 3:00 | 28.4 | 617 2264 1187 942 2351 3871 2285 2348 | 15,865 | 157 (t1) | 87 |
| 15 | 4:14 | 40.7 | 1569 3662 2092 889 3042 4615 5375 6760 | 28,004 | 241 (t7) | 230 |
| 17 | 5:50 | 50.0 | 3345 5601 3830 582 3861 4712 3662 10131 | 35,724 | 338 (t7) | 368 |
| 18 | 7:10 | 80.2 | 6137 7083 7887 779 6697 9505 9152 15456 | **62,696** | 444 (t7) | 396 |
| 19 | 8:25 | 74.6 | 5998 7546 8211 877 4553 6753 9140 14359 | 57,437 | 439 (t7) | 404 |
| 20 | 9:34 | 69.1 | 4817 7705 8383 849 3815 3889 6685 15359 | 51,502 | 480 (t7) | 341 |
| 22 | 11:51 | 72.9 | 5160 9603 7815 603 4842 2241 3984 20626 | 54,874 | 575 (t7) | 376 |
| 24 | 14:15 | 73.3 | 3223 13027 10930 1902 4734 352 5214 13236 | 52,618 | **1,043 (t3)** | 374 |
| 26 | 16:30 | 67.0 | 445 12765 7799 1265 3947 374 1114 15234 | 42,943 | 307 (t1) | 308 |
| 28 | 18:37 | 64.0 | 512 5899 10899 712 473 460 456 19517 | 38,928 | 439 (t7) | 352 |

- Worst frame of the game: **1,043 ms, t3 at f=42451 (23:35)**:
  `worst_jobs=jobs=1043/1,options=1040/1,tower=1021/2,tower.setup=1017/1,raid_paths=1016/1,raid_paths.miss=1010/51`.
  A tower placement rebuilt the raid paths, with 51 misses in one frame. The same chain gave t2's 181 ms frame at 12:00
  (`raid_paths.miss=156/14`).
- t7 grew to 19.5 s per game minute at 28:00, with 50 units left and its allies dead: its cost grew with the enemy it
  saw, not with what it owned.

- **The owner's lag is reproduced, and it is the Anarvās.** From 18:00 the 8 AIs together spend 51-63 s of CPU per game
  minute. In a real-time game that is 85-105% of the sim thread on AI work alone, so the game cannot keep real time.
  t7 alone is 15.5 s a game minute (26%). Frames of 200-480 ms are routine from 15:00 (`worst=`), with 40-70 frames a
  minute over 33 ms in most AIs.
- Up to 12:00 the 8 together stay under 10 s a minute (16%). The climb starts at 13:00, when the armies meet.
- **The largest part is `army.raidp`**: one call a second (60/min), each up to 108 ms (t7 min 17: 6,459 ms of 10,131).
  Every call ends `[ANV-RAIDP] none`, e.g. `f=32287 none: free=40 towers=100 buildings=404 extractors=188 on spots=289
  lost at=16 worth under loss=273 @t7`. It searches every enemy spot again each second and finds no party: work that
  grows with what exists (their 288 spots), redone on a timer with no event.
- The next parts (t7 min 17): `army.attack` 1,439 ms/7,146 calls, `army.icpt` 860/7,266, `att.path` 687/20,970,
  `army.clear` 574/16,042, `att.guard` 321/20,970.
- **Parts at 13,000 calls a minute or more** (`jobs` lines):
  - `att.cover/att.eval/att.guard/att.path/army.route`: 20,970 (t7 min 17), and 13-16k in t1, t2 and t3 from 11:00;
  - `army.clear`: 16,042;
  - `held.def/held.en/held.fit/held.towers` and `memo.held_miss` at t5 from 6:00 (25,348 at 11:00);
  - `cv.spot` at t5 (13,369-14,118);
  - at the start, t0's `walk_s` 33,887, `walk_len` 21,100 and `start.their_con` 16,606 (the one-off start guess,
    minute 1).
- Wall speed (headless, unthrottled): 8 game minutes in 45 s, then one game minute per 70-80 s of wall time from 18:00.

## 3. Play

Team sums from `[HARNESS] stats`/`tech` (ours = teams 0-7; theirs = teams 8-15, the situation we faced). The harness
`lost_m`/`killed_m` counters stopped changing at 16:00 (16,316 / 5,549) while our army and buildings went on falling,
so the losses after 16:00 are read from the army and building totals.

| min | our income | our army | our buildings | our extractors | their income | their army (T1/T2/T3) | their extractors |
|---|---|---|---|---|---|---|---|
| 5 | 92 | 1,256 | 11,647 | 43 | 112 | 4,025 | 52 |
| 10 | 138 | 7,804 | 23,832 | 55 | 172 | 19,917 | 84 |
| 15 | 161 | 17,488 | 33,519 | 61 | 379 | 32,249 (28.8k/3.5k/0) | 175 |
| 20 | 239 | 29,781 | 47,989 | 49 | 646 | 38,718 (26.8k/12.0k/0) | 265 |
| 24 | 181 | 30,746 | 54,878 | 33 | 904 | 81,046 (29.4k/44.8k/6.9k) | 298 |
| 26 | 263 | 21,331 | 39,175 | 20 | 1,053 | 145,822 | 314 |
| 28 | 96 | 17,757 | 19,717 | 5 | 1,198 | 187,441 | 326 |
| 29 | 33 | 4,910 | 5,156 | 2 | 1,361 | 202,683 | 323 |

- **Our 8 never held more than 61 extractors** on a map of 437 spots (`[ANV-INIT] spots=437`). Theirs went from 52 to
  326. Our extractors per AI at 20:00 (`[ANV-CHECK] mex=`): t0 8, t1 14, t2 5, t3 2, t4 4, t5 8, t6 6, t7 10.
- **We had no T3, and little T2.** At 24:00 our army was 22.4k T1, 8.3k T2 and 0 T3, from 3 T2 labs and 2
  fusions. The army we faced was 29.4k T1, 44.8k T2 and 6.9k T3, from 8 T2 and 3 T3 labs and 9 fusions.
- **No attack after 4:00.** Every `[ANV-CHECK]` from 5:00 to the end shows `attack=0 raid=0` in all 8 AIs. The only
  raids were at 3:00-4:00 (`raid=2`, `raid=1`). The rest stayed on defend/intercept (t7 at 20:00:
  `army=10376 ... defend=65`). Nothing fought from 16:00 to 24:00, while the enemy's income grew from 442 to 904.
- **Every Anarvā read their army and income about 5x too high.** `[ANV-ARMY]` at f=10927 (6:04):
  `enemy=36083 ... inc=621.9(seen=97.2 com=621.9 ...)`, against a harness total for all 8 of theirs of income 124 and
  army 6,799. At f=24517 (13:37): `enemy=142732 ... inc=551.8(seen=214.5 com=551.8)`, against income 295 and army
  26,666.
  - The `com=` term, the income read from their commanders and constructors (73fdf3c, 099b344), sets `inc`. The
    `seen=` part stayed near the truth.
  - Every square-law choice built on a 5x enemy kept the groups home.
- **Labs** (`[ANV] built`): t0 Aircraft Plant (Bot Lab at 13:30), t1 Aircraft Plant, t2 Aircraft Plant only, t3
  Aircraft Plant only (2 extractors all game), t4 Vehicle Plant, t5-t7 Bot Lab then Aircraft Plant. At 12:00 t0 sat at
  a full metal store with its Aircraft Plant idle (`metal=WASTE ... banked=1349/1350 army=270 ... mex=5`).
- **Eyes and Junos:** 61 Blinks sent (`[ANV-EYE] ... to`): t2 17, t6 17, t3 12, t1 8, t0 3, t4 2, t5 1, t7 1. Two Junos
  were made late (`[ANV-PULSE] f=44469 ... first stock ready f=46719 @t2` and `f=47036 ... @t1`, 24:42 and 26:08).
- **Players:** `runs/replays.db` has no replay on this map and no team game (110 1v1 winners only), so no player
  comparison is like for like. Against the 110 1v1 winners on all maps (`vs_winners.py --map "%"`, per player), our
  average AI had:

  | min | income | extractors | army metal |
  |---|---|---|---|
  | 10:00 | 17 | 7 | 975 |
  | 20:00 | 30 | 6 | 3,720 |

  The winners' medians were 52.4, 24 and 2,995 at 10:00, and 62.1, 26.5 and 6,161 at 20:00. One player's share of this
  map is about 27 spots (437 / 16). swing.py read only t0, which was under the players' median on income, energy and
  extractors from 1:00 and on army from 3:00 (`runs/g8v8a.log`).

## 4. Faults by metal, largest first

1. **The whole team was lost between 24:00 and 29:19: about 85,600 metal** (army 30,746 + buildings 54,878 at 24:00, down
   to zero). It fell to a push of 81k-203k metal, half of it T2 with T3 from 24:00.
   - Underneath it, the team never took the map. It held 33-61 extractors where the enemy held 265-326, and its income
     at 20:00 was 239 against their 646.
   - Its army never attacked after 4:00, and it never went past T2.
2. **Mid-game fights from 3:00 to 16:00: 16,316 metal lost for 5,549 killed** (harness, while it counted). Most of it
   went in minutes 6-11 (873, 897, 1,090, 1,132 and 1,964 a minute) and 15-16 (4,828). By then every group was on defend or
   intercept against an enemy read at 5x its size.
3. **Metal left unspent:** whole AIs sat on full stores with idle plants (t0 at 12:00:
   `banked=1349/1350 ... idleFactories=0/1 ... army=270`, `metal=WASTE` also at t2). At the end the stores were small
   next to faults 1 and 2.

Performance faults, outside the metal ranking:

- `army.raidp` is up to 108 ms a call, 60 calls a minute, and ends in `none` every time.
- `raid_paths.miss` inside `tower.setup` gave the 1,043 ms frame.
- `att.*`/`army.route` run 13-21k calls a minute, `army.clear` 16k, and `held.*`/`memo.held_miss` 25k at t5.
- Each AI repeats ~1.3 s of start work, unshared: the start search and `fields to 437 spots ... 583 ms`.
