# gate19: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots). The
game started 2026-12-05 03:30, launched by `tools/swing.py runs/gate19` into `runs/gate19/g00`, on cffc889 (a post kept
by the rule it was sent with, `post_when`; raid paths walked from where their raider stands, `raid_from`/`raid_open`;
the commander's job risk set against what standing still risks, `com_risk_rel`). Start rule: choose in game
(`startpostype=2`). Played to its end.

**Result: LOSS at 28:56** (`[HARNESS] decided f=52100`, `final f=52246 dead=true team=0`, `RESULT winners=1`; swing.py:
`LOSS at 28:56 (winners=1)`, below the players on both from 4:00). The base was erased at 22-24, the army (about 9,000
metal) was wiped at 24:00-24:40, and the commander wandered alone until 28:56 (hp 22 at the end). Killed 5,492 / lost
24,602 at the decision (gate18: 6,750 / 25,826, loss at 23:08).

BARb (the situation we faced): towers from 5:00 (`defM=270`), 3,615 by 12:00, 12,205 by 20:00, 51,985 at the end; its
advanced lab at 13:00 (tier-2 army 600 at 14:00, 1,760 at 15:00), tier 3 at 27:00 (7,400); army 3,504 at 12:00, 12,621 at
20:00, 21,361 at 24:00, 45,779 at the decision; metal income 72 at 12:00, 147 at 20:00, 339 at the end.

The record is on disk: demo `runs/gate19/g00/demos/2026-12-05_02-30-04-106_Comet Catcher Remake 1.8_2026.09.03.sdfz`,
`infolog.txt`, `tape_0.txt`, `runs/gate19.swing.txt`. The spectator ran check_game, vs_winners `--map`, `decide --check`
(rebuilt at HEAD: the first run used a decide.exe from 00:43, older than cffc889, and parted at line 875) and
`perf_check` (outputs quoted below). `sim_check`, `overview.py` and `game_view.py` were not run by the spectator.

Pace: 1-5 real s per game minute. **Frames over 33 ms: 5** (gate18: 0), worst 49 ms at 14:00 (f=23506); see §4.

The yardstick is the players who won 1v1 on this map (`runs/replays.db`, swing.py, `vs_winners.py --map`): n is 3 to
10:00, 2 at 11-14, 1 at 15-18, 0 ("as won") from 19:00.

## 0. Load

- Placed at (1377,3697), the same spot as gate03-18. BARb at (6899,684) (`[HARNESS] start team=1`), as gate16-18.
- `[ANV-THEIRSTART]` assumed start (6626,3262), as gate17-18 (2,590 off the truth).
- Opening (vs_winners): lab at 49 s (winners 70 / 77 / 82), first armed unit at 74 s (85 / 96 / 110), extractors before
  the lab 0 (winners 3), energy before the lab 3 (2).

## 1. The game, minute by minute

Ours: `[HARNESS] stats/tech` team 0. BARb: team 1 (the situation we faced). Players' median from swing.py.

| min | metal inc | energy inc | army | static | extractors | builders / labs | metal bank | killed / lost | BARb army / towers / metal inc |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 4.3 | 90 | 0 | 515 | 1 | 1 / 1 | 59 | 0 / 0 | 0 / 0 / 6.6 |
| 2 | 8.9 | 97 | 108 | 820 | 4 | 2 / 1 | 0 | 0 / 0 | 86 / 0 / 7.7 |
| 3 | 8.9 | 124 | 216 | 1,450 | 4 | 3 / 1 | 58 (energy 0) | 0 / 54 | 172 / 0 / 13.5 |
| 4 | 11.2 | 151 | 270 | 1,725 | 4 (players 7) | 4 / 1 | 0 | 43 / 104 | 344 / 0 / 18.1 |
| 5 | 8.9 | 165 | 291 (772) | 2,186 | 5 (10) | 6 / 1 | 37 (217) | 86 / 104 | 747 / 270 / 20.4 |
| 6 | 15.8 | 245 | 810 | 2,323 | 6 (15) | 6 / 1 | 0 | 129 / 125 | 924 / 360 / 22.7 |
| 7 | 13.5 | 245 | 1,468 | 2,753 | 8 | 6 / 1 | 0 | 129 / 289 | 1,581 / 540 / 27.2 |
| 8 | 20.4 | 272 | 2,008 | 3,299 | 10 | 7 / 1 | 47 | 129 / 389 | 2,126 / 630 / 31.8 |
| 9 | 29.5 | 292 | 2,224 | 3,405 | 12 | 7 / 1 | 131 | 405 / 1,216 | 2,341 / 995 / 31.8 |
| 10 | 20.4 | 339 | 2,950 | 3,662 | 8 (24) | 8 / 2 | 134 | 405 / 1,671 | 2,481 / 1,370 / 39.7 |
| 11 | 12.7 | 325 | 3,274 | 3,378 | 4 | 6 / 3 | 8 | 621 / 2,334 | 3,235 / 1,550 / 47.3 |
| 12 | 11.4 | 332 | 2,680 | 3,524 | 3 (25) | 7 / 3 | 0 | 901 / 3,155 | 3,504 / 3,615 / 72.4 |
| 13 | 51.8 | 457 | 2,842 | 3,725 | 5 | 13 / 3 | 87 | 1,161 / 3,229 | 3,547 (T2 lab) / 3,810 / 59.8 |
| 14 | 16.3 | 482 | 3,134 | 3,612 | 4 | 16 / 3 | 0 | 1,421 / 3,710 | 4,287 / 4,560 / 68.6 |
| 15 | 10.8 | 495 | 3,590 | 3,929 | 2 (25) | 15 / 3 | 0 | 1,421 / 4,229 | 5,447 / 5,330 / 82.3 |
| 16 | 10.6 | 432 | 3,299 | 3,512 | 2 | 15 / 3 | 0 | 1,891 / 4,961 | 8,047 / 6,090 / 91.5 |
| 17 | 24.4 | 456 | 3,353 | 3,657 | 4 | 19 / 2 | 171 | 2,171 / 5,983 | 8,567 / 6,360 / 100.7 |
| 18 | 15.0 | 436 | 3,677 | 4,431 | 4 | 18 / 2 | 0 | 2,756 / 7,261 | 10,907 / 9,995 / 112.2 |
| 19 | 14.7 | 460 | 3,968 | 2,695 | 5 | 19 / 2 | 176 | 2,806 / 7,770 | 11,507 / 10,175 / 133.5 |
| 20 | 27.5 | 460 | 4,670 | 3,350 | 10 | 19 / 3 | 20 | 2,892 / 7,861 | 12,621 / 12,205 / 146.6 |
| 21 | 22.9 | 432 | 5,588 | 3,974 | 9 | 15 / 3 | 4 | 3,092 / 8,540 | 15,021 / 12,935 / 164.9 |
| 22 | 11.8 | 106 | 6,074 | 1,583 | 5 | 9 / 2 | 63 | 3,092 / 12,627 | 17,501 / 18,525 / 174.1 |
| 23 | 4.3 | 37 | 5,738 | 705 | 2 | 2 / 0 | 160 | 3,632 / 15,340 | 19,161 / 24,345 / 197.2 |
| 24 | 2.0 | 30 | 5,738 | 316 | 0 | 1 / 0 | - | 3,632 / 15,731 | 21,361 / 30,300 / 201.8 |
| 25 | 2.0 | 30 | 0 | 60 | 0 | 1 / 0 | - | 4,572 / 21,634 | 25,021 / 36,530 / 229.3 |
| 29 | - | - | 0 | - | - | - | - | 5,492 / 24,602 | 45,779 (T3 7,400) / 51,985 / 339 |

Notes:

- **The opening spent its metal on nothing that earns.** Lab at 49 s with no extractor first (winners: 3 extractors
  before a lab at 70-82 s). Metal bank 59 at 1:00 (players 764) and 0 at 2:00 (190). Extractors 4 from 2:00 to 4:00
  (players 7 at 4:00) and 5 at 5:00 (10). Energy stalled at 3:00 (bank 0). Metal income was under every winner from 3:00.
- **The extractors never grew past 12.** 12 at 9:00, then 8 / 4 / 3 / 5 / 4 / 2 at 10-15 (players 24-25). Raiders and
  BARb's towers took them (`defM` 995 at 9:00 to 5,330 at 15:00). Metal income was 10-16 most minutes from 11:00. The
  13:00 spike (51.8) was reclaim, not extractors. Rescues were refused for `dies` (2-65 a minute from 9:00).
- **The army sat in defend.** `attack` only at 6:00 (7 units) and 8:00 (13 units); defend in every other minute, 64-69
  units at 21-24. From 19:00 the army stood above the "as won" yardstick, but never left home.
- **The base fell at 22-24** (static 3,974 -> 1,583 -> 705 -> 316; builders 15 -> 9 -> 2 -> 1). The advanced lab
  `armalab#2005` at (1432,4088) was still being built at 21:00 (rest=6719) and never finished.
- **The army was wiped at 24:00-24:40** (f=43507-44377). It went into `intercept` near our base (≈(640-990, 4000-4430))
  to save the commander from corcan/corsumo raiders against `enemy=22,700` (ours 8,986), then `retreat` n=45. Army 0
  from 25:00. The commander lived alone to 28:56.

## Swing

`runs/gate19.swing.txt`: **Below the players on both from 4:00 (frame 7200): metal income 11.2 vs 15.8 (under every
winner), army 270 vs 547 (under every winner); energy income 151 vs 150.** First under the median two minutes running:
energy income 2:00, army 2:00, metal income 3:00, extractors 3:00. Extractors against the median: 4/7 at 4:00, 6/15 at
6:00, 8/24 at 10:00, 3/25 at 12:00, 2/25 at 15:00. The decision lines before 4:00 show four Pawns in `defend kept
(1377,3694)` with `enemy=15`, and the lab `idle` with metal at 0 (`[ANV-FAC] f=6915 idle armlab m=0+10.0/s`).

## 2. Decisions (the five watched)

### (1) Attack-move / fight_to callers

**None.** `core-rs/src/game.rs:1401 pub fn fight_to` has no callers in `core-rs/src` or the examples. The only " fight "
lines in the log (6) are `[ANV-SAFE]` commander lines (`fight at` / `fight over`, f=33285 and f=51525-51570): the
commander's choice to fight or leave, not attack-move. `[ANV-ARMY]` modes: defend kept 519, intercept kept 394, attack
kept 80, retreat kept 66, plus the switches.

### (2) Posts kept vs dropped; re-orders every second

`[ANV-POST]` totals: at 1,450, kept 2,791, ended 722, **dropped 9** (gate18: dropped 1,421 of 6,477, kept 807). The
`post_when` change acts: a sent post is no longer dropped on the next tick.

**A new once-a-second cycle took its place:** `ended n=1 raider unseen` followed by a new `at` for the same raider in the
same frame, **340 same-frame end + resend pairs**. Per minute: 6:30, 7:5, 8:24, 9:55, 10:43, 11:6, 12:69, 13:12, 15:31,
17:22, 18:19, 19:16, 20:8. Example: #11512 at f=11707-12037 is sent again every 30 frames as the raider flickers out of
sight. Of the 722 ends, 345 are `raider unseen` and 12 `raider gone`. The most re-sent: #11512 120 `at`, #14569 105,
#30535 104. Units are still re-ordered about once a second; the cause moved from `dropped` to `ended ... unseen`. A raider
leaving sight for one tick is what the post already expected (it was sent on a raider seen moving), so ending it there
is querytardation.

### (3) Raid paths found?

Paths are not logged directly (they feed tower placement, `jobs/tower.rs`). Evidence that they are walked:

- `raid_paths.miss` runs only when `raid_open` is true, and it ran every minute (`[ANV-TIME]`).
- `decide --check` (rebuilt): `path init@raid_paths.miss` 3-36 a minute, asked again 0 except 3/23 at 12:00 (gate18:
  98% asked again). `path init@raid_paths.tail` 6-136 a minute, asked again 0.
- So the trunk from `raid_from` is found and the empty-walk loop of gate18 is gone.

**But the walks grew:** `path waypoint@raid_paths.miss` 349 (1:00), 1,544 (4:00), 2,816 (10:00), 3,585 (13:00), 4,249
(17:00); `.tail` up to 4,034 (17:00). Waypoints asked again: 1,358/3,585 at 13:00, 1,160/4,249 at 17:00, 1,153/3,070 tail
at 21:00 (gate18: walks 55-505 a minute). raid_paths sits in 2 of the 5 frames over 33 ms (§4). Whether each path is
non-empty can't be seen from the log: a `[ANV-RAID]` line with each path's length is missing (a tooling gap).

### (4) The commander's jobs (com_risk=, stay=)

61 `[ANV-PICK]` lines for the commander and 19 `[ANV-HELP]`. Picks: radar 19, extractor 18, converter 10, tower 8, lab 3,
solar 3. It took a job nearly every minute, so `com_risk_rel` acts (gate18: idle at 7:41 with `com_risk=199949`).
com_risk was mostly negative against stay: f=9106 tower `com_risk=-13273 stay=15996`; f=14206 converter `-9043 / 21381`;
f=25504 solar `-13168 / 26913`. Positive on far labs: armhp f=19621 `com_risk=14230`, f=29566 `28261`, f=39241 `30942`.
HELP refusals at com_risk 4,254-81,403 (f=36636 armadvsol `com_risk=80189 caught=1.00`): far assists refused. 18 contacts
over the game. Rescues: sent 0 nearly always, refused for `dies`.

### (5) Querytardation

- `[ANV-PLAN] stale` per minute: 1:1 2:1 3:1 4:1 5:2 6:3 7:6 8:2 9:7 10:5 11:3 12:12 13:12 14:12 15:5 16:2 17:29 18:14
  19:25 20:19 21:24 22:3 23:1. **179 in all** (gate18: 108). Reasons: economy 115, building lost 42, lab not foreseen 12,
  next site can 9, order dropped 5, done 4, fighter reaches site 3.
- `weighed again`: **69** (gate18: 704); 19:12, 20:11, 21:18 at the peak.
- The post end + resend cycle in (2) and the raid-path waypoints asked again in (3) are the two growing repeats.

## 3. Querytardation (decide --check)

`decide --check` (decide.exe rebuilt at cffc889): 52,103 updates, replayed in 23 s; **`check: the replay matches the game,
25999 lines`**; every question answered from the tape. `[ANV-ASK]` per minute (asked / again / units):

| min | asked | again | units | top repeat |
|---|---|---|---|---|
| 1 | 2,574 | 1,195 | 11 | Unit_getPos@w.refresh |
| 5 | 7,071 | 2,257 | 37 | |
| 10 | 14,388 | 3,413 | 112 | |
| 13 | 19,728 | 4,898 | 152 | raid_paths.miss waypoints 1,358/3,585 |
| 14 | 22,079 | 4,661 | 154 | |
| 17 | **31,014** | **6,053** | 164 | Unit_getCurrentCommands@update, @pick; raid waypoints 1,160 + 181 |
| 20 | 24,751 | 5,222 | 195 | Unit_getCurrentCommands@army.post |
| 21 | 24,116 | 5,382 | 183 | raid_paths.tail waypoints 1,153/3,070 |
| 22 | 16,378 | 2,798 | 154 | Unit_Weapon_getReloadFrame@w.micro |
| 24 | 11,707 | 1,995 | 131 | getReloadFrame |

## 4. AI time and frames

`perf_check runs/gate19/g00:0 --to 28:56`: **FAIL**.

- Frames over 33 ms: 11:00 1 (39 ms: tower 26, raid_paths 18), 14:00 2 (worst 49 ms: site 20, plans 12, lab 12),
  15:00 2 (36 ms: tower 16, raid_paths 12, of which tail 9). Live game: 38 ms at f=18406, 49 ms at f=23506, 43 ms at
  f=26281.
- Questions a unit in use: **OVER at 17:00** (189.1 against at most 143.4 in the first half's busiest minutes), and asked
  again a unit in use OVER at 17:00 (36.9 against 32.2).
- Ground questions asked again (a building came near): findClosestBuildSite 387/1,803, isPossibleToBuildAt 566/1,252.
- Heaviest minute 1.4 s of AI at 22:00: jobs 714, options 671, lab.cvall 254, tower 235, cv.mexloop 219, lab 210, mex 210,
  cv.hold 173 (68,734 calls), army.scout 166.
- `[ANV-TIME]` per minute: 58, 49, 89, 68, 146, 228, 267, 211, 310, 453, 422, 379, 619, 714, 802, 610, 679, 1,302 (18:00,
  builders 755), 874, 1,254, 1,244, 1,485 (22:00, builders 841), 1,001, 810, 766. army.scout 460-510 ms a minute at 23-25.

## 5. Parity

Not run.

## 6. Sight gaps

Truth (`[HARNESS]` team 1) against what Anarvā logged it knew (`[ANV-ARMY] enemy=`, the buildings it saw, its estimate
of their income).

| min | their army known / true | their buildings seen / true | their income est / true |
|---|---|---|---|
| 1 | 443 / 0 | 0 / 400 | 11.2 / 6.6 |
| 3 | 54 / 172 (0.31x) | 0 / 850 | 18.1 / 13.5 |
| 4 | 59 / 344 (0.17x) | 0 / 1,640 | - |
| 5 | 65 / 747 (0.09x) | 0 / 2,390 | 29.5 / 20.4 |
| 6 | 213 / 924 (0.23x) | - | 36.4 / 22.7 |
| 7 | 879 / 1,581 | 390 / 3,840 | - |
| 9 | 1,383 / 2,341 | 630 / 6,885 | 57.1 / 31.8 |
| 10 | 2,308 / 2,481 (0.93x) | - | - |
| 13 | 3,835 / 3,547 (1.08x) | 630 / 12,190 | 80 / 59.8 |
| 16 | 5,309 / 8,047 (0.66x) | 730 / 23,222 | - |
| 18 | 6,084 / 10,907 (0.56x) | - | - |
| 21 | 7,687 / 15,021 (0.51x) | - | 125.9 / 164.9 |
| 22 | 6,832 / 17,501 (0.39x) | - | - |
| 24 | ≈22,700 (army line) / 21,361 | - | - |
| 28 | 18,666 / 37,595 (0.50x) | 970 / 114,066 | 162.6 / 304 |

Classed:

- **Their army at 3-6 (0.09-0.31x)**: in a player's sight or radar if scouted. 7 scouts were sent (first 1:26,
  armpw#9420), 5 looked, 2 died; a player keeps a radar and a scout on the raid path. *In sight, missed.*
- **Their buildings (towers, labs) never scouted after 9:00**: the T2 lab at 13:00, the T3 at 27:00 and 52k of towers were
  never seen. A player sends a scout or a radar plane. *In sight, not looked at* (no air scout used).
- **Their income over-read at 6-13, under-read from 21:00**: inferable by a player from extractors seen and the clock;
  our estimate rests on unseen spots. *Inferable, estimate wrong both ways.*
- **The army count at 24:00 (`enemy=22,700` vs 21,361)**: close. *In sight.*
- **Their tier changes** (lab=1/1/0 at 13:00, T3 at 27:00): seen by a player who scouts; no tier line in our log.
  *In sight, not logged.* Nothing found that is hidden from players too.

## 7. Bottom line (top 5 failings)

1. **The opening (f=0-7200).** Lab at 49 s with no extractor first; metal bank spent to 0 by 2:00 (players 190);
   extractors 4 at 4:00 (players 7), 5 at 5:00 (10). Below the players on both from 4:00 (f=7200), and never back.
2. **Extractors lost to raids and towers (f=16200-27000).** 12 -> 8 -> 4 -> 3 -> 2 at 9:00-15:00 against the players'
   24-25. Metal income 10-16 most minutes, metal stall in 13 minutes. Rescues refused for `dies`.
3. **An army that never attacked, and a blind map (all game).** `attack` only at 6:00 and 8:00; their army known at
   0.09-0.31x at 3-6; their buildings never scouted after 9:00 (T2 at 13:00, towers 12k by 20:00 unseen).
4. **The base erased, then the army thrown in (f≈39600-44377).** Static 3,974 -> 316 at 21-24; the army (≈9k) was wiped
   in `intercept` at home against 22.7k (f=43507-44377), saving the commander from raiders. Army 0 from 25:00.
5. **Re-orders every second and frame spikes.** 340 `ended raider unseen` + `at` pairs in one frame (#11512 sent 120
   times); raid-path waypoints up to 8,283 a minute (17:00); 5 frames over 33 ms (worst 49 ms at f=23506); perf_check
   FAIL (questions a unit in use over at 17:00).

What acted as meant: `post_when` (dropped 9, from 1,421), `raid_from` (path init asked again 0, from 98%), `com_risk_rel`
(a commander job nearly every minute), `weighed again` 69 (from 704).

## 8. check_game

`python tools/check_game.py runs/gate19/g00`:

- `[FAIL] metal stall: 2,4,6,7,12,14,15,16,18,21,26,27,28`
- `[FAIL] energy stall: 3,5,7,8,22,23,24`
- `[FAIL] army idle while stronger: 2,3,10,11`
- `[FAIL] factory idle: 3,20`
- micro: idle in reach 22; no reply 22; outranged 3,6,22; standing still under fire 18,25
- below the winners on nearly every stat in nearly every minute
- `[ok]` metal waste, energy waste, builders idle while wasting, army did not move, lag
- Where it went wrong: min 1 extractors 1 vs 2.8 (-3.1 spreads); min 2 energy 97 vs 153.8; min 2 constructors 2 vs 3.1;
  min 4 army 270 vs 633.8 (-1.6); min 9 factories 1 vs 1.7. **NEXT JOB: extractors at minute 1.**
- Opening by 3:00 (ours / winners): extractors 4 / 5.7, solar 4 / 4.7, Pawns 5 / 0, constructors 2 / 0, LLT 0 / 1.7,
  vehicle plant 0 / 1.0, radar 0 / 1.0.
- Scouting: 7 sent, 5 looked, 2 died, first at 1:26. Commander contacts 18.

## 9. vs_winners --map

`python tools/vs_winners.py runs/gate19 --map`, gaps ranked by the winners' spread:

| stat | ours | winners | gap |
|---|---|---|---|
| 2:00 metal bank | 0 | 190 | 11.18 |
| 1:00 metal bank | 59 | 764 | 3.49 |
| 5:00 extractors | 5 | 10 | 2.50 |
| lab_s | 49 | 77.5 | 2.30 |
| 3:00 metal income | 8.9 | 13.5 | 2.00 |
| 4:00 extractors | 4 | 7 | 1.50 |
| 5:00 metal bank | 37 | 217 | 1.48 |
| 5:00 army | 291 | 772 | 1.39 |

Top gap: the first two minutes' metal (bank and extractors). The winners build 3 extractors before the lab and keep a
bank of 190-760 that pays for the next ones; ours put it all into the lab at 49 s and Pawns.
