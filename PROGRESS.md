# Anarvā — progress log

**Goal** (owner, 2026-12-25): win real **4v4s against BARb hard_aggressive** on the maps that are hard for us (Salt Reef,
Angel Crossing, Pinewood Derby), our allied teams sharing one advanced lab, its constructors and transports, and putting
their metal into advanced extractors first. No 4v4 is won yet. The yardstick for *how* it plays is the top players' replays
(`runs/replays.db`, see [REPLAYS.md](REPLAYS.md)), not BARb. The reasoning is in [STRATEGY.md](STRATEGY.md)
and [TACTICS.md](TACTICS.md).


## 2026-12-26: two teams that called each other's fighters never let go; a held plan built a second advanced lab

**The lock (v1a123, 22:35).** T0 and T3 both led a joint hunt on Janus #22920 and each called the other's fighters. A lent
unit sits in `Army::hunt` beside our own hunters, and a call was kept as long as anyone hunted its raider, so each call was
kept alive by the other's units. 44 of T3's fighters were held for up to 3 minutes of a hunt told to take 23-43 s; 29 died,
the Janus lived. Now a call lasts only while a fighter of our own, not a lent one, hunts the raider (`hunted_by_own`).
Its test fails with the lent units counted. Two leads on one raider can still arise in one frame (8 times in v1a123).

**The held plan (v1a122).** T3 told of its advanced lab at f=7215; T0 (f=7711) and T1 (f=8701) set out for one each "as
planned", in plans made before that. Such a plan is now weighed again (`ally_lab_new`, `ally_outdoes`). Replayed to 6:00,
T0 takes an extractor and T1 a Wind Turbine instead. The first form of the rule also threw both opening plans away at 0:38
and 0:40, since to a team without a lab every lab is of a tier above; it now asks for a finished lab of our own. Its test
fails without the rule; the opening case is shown by the replay only. It covers few cases: over v1a117-v1a122 4 of about
28 advanced lab orders came from a held plan, the rest were picked afresh with the ally's lab known. Still open.

Not run for either: the full tests, `gate.py`, `perf_check`.

## 2026-12-26: v1a123 lost (Pinewood Derby, 4 Legion v 4 Armada, 85b836a), our side fell 27:08

28 of 28 4v4s lost. Report: docs/spectator/v1a123.md. Lost 52,928 metal, killed 23,790. Basic extractors ours/theirs: 8/9
at 10:00, 8/10 at 20:00, 3/10 at 24:00, 1/11 at 26:00; no advanced one on either side.

**The joint hunts closed.** 87 raiders called on; 37 died within the told time + 15 s (at most 20 with a called unit on
them). 2,016 joins and as many leaves, held a median of 3 s against a told time of 22 s. The called unit leaves because the
lead's hunt ends: raider home 491, weighed again to nothing 424, weighed again to another raider 327, raider dead 152.

**It is not a fault of the joint hunt alone.** Hunts by one team's own fighters end as early: weighed again to nothing after
a median of 6 s (told 21), to another raider after 4 s (told 24), raider home after 5 s (told 25). After 57 of the 288
weighed again, the same team hunted the same raider again within 10 s. The hunts' told time does not hold: open, and larger
than the lock.

## 2026-12-26: a raider no team beats alone was left by all four, though together they win

Each of our four teams weighed a raider with its own fighters only. v1a122 to 14:00: 1,370 raider-rounds, 473 hunted, 897
left by every team; in 150 of those the teams that answered "no win" would have won together (`joint.py`, a rough upper
bound: it adds the fighters up and leaves the walk out). v1a119 137, v1a116 82, v1a115 165, v1a114 106.

- **The decision now:** a raider none of ours beat alone is weighed again with the allies' free fighters added, nearest
  first, by the same fight and the same price. The fewest that win go. Each team still orders only its own units: the lead
  tells the call (`Anv_allyCalls`), the called team sends the unit if it is free.
- **Opposite cases held by the tests:** we beat it alone, an ally beats it alone, together they lose too, no ally is free:
  no joint hunt. A unit away on a raid or on our own hunt of that raider does not go. A call older than a plan is dropped.
- **Tests:** `a_raider_no_team_beats_alone_is_hunted_together`, `a_called_fighter_goes_only_when_free`,
  `a_call_reaches_the_allies_until_it_is_old`: all three seen failing with the rule taken out. 246 lines added, 3 removed.
- **Known limits:** allied places are up to 10 s old; a run-down hunt has no shared meeting, so the teams may arrive one
  after the other; the lead isn't told when a called unit dies; what the ally's fighters are worth at home isn't weighed.
- **Not run:** the full tests, `gate.py`, `perf_check`, a replay (old tapes hold no allied messages). No closing tool for
  `joint` yet: whether the called came and the raider died is read by hand after the first game.

## 2026-12-26: v1a122 lost (Salt Reef 1.1, 4 Cortex v 4 Armada, 1bdfbc7), our side fell 40:18

Full report: [docs/spectator/v1a122.md](docs/spectator/v1a122.md). The 27th 4v4 lost of 27.

- **Extractors, ours v theirs (basic+advanced):** 4:00 24/21, 8:00 44/32, 10:00 45/38, 12:00 44/47, 16:00 29+3/62+1, 20:00
  14+9/67+7, 30:00 4+16/39+40, 38:00 0+6/20+72. We led for ten minutes, then built 90 and lost 90.
- **Lost 254,116 metal, killed 94,777.** Fighters in pieces 133,339; bases that fell beside a standing allied army about
  65,700; builders 42,850 (52 died within a second of being told `stay`); extractors 24,020; never spent about 11,000.
- **1bdfbc7 searched beside the allies and changed nothing:** one Vehicle Plant ordered (its builder died 37 frames later),
  no lab stood. The price refused the rest at 0.00-0.08 to stand; T1 had no builder from 20:13 while its allies had 28-47.
- **Four advanced labs, none shared:** the first three ordered within 50 s of each other.

## 2026-12-26: a team whose labs fell looked for a new one only where they had just been lost

**Fault (v1a121 T3, no lab 10:18 to 26:33).** 29 looks at a lab from 10:50 to 24:01, all in x 2560-4608, z 2048-3072, its
fallen base: chance to stand (`up`) 0.00, the lab's whole cost charged as risk, best value -16. The forecast was mostly
right there: its buildings near it died within 2 to 178 s from 9:00 to 13:00, others elsewhere stood 340 to 861 s. The
same in v1a119 T3 (`up` at most 0.0) and v1a120 T1 (median 0 to .07). A player rebuilds beside a teammate.

**Now.** `Brain::lab_homes`: a team that had a finished lab and has none left looks about its allies' homes too, and the
price picks. `lab_held` counts allied fighters and towers in reach (`read_guards`; the teams tell each other where their
fighters stand, `[shared] Anv_allyFighters`, no engine question). That second part changes every lab's price, not only a
lab-less team's.

**Replayed** (one team against the recorded world; the old tapes hold no allied fighters, so only allied towers count):

| team | labs ordered, old | new | |
|---|---|---|---|
| v1a121 T3 | 3 | 6 | Bot Lab (2000,2576) 10:20, Aircraft Plants 11:44, 12:55, 13:46; old: one Hovercraft Platform 11:50 by the lost base |
| v1a119 T3 | 11 | 13 | the last five are the same Vehicle Plant at value 0 |
| v1a118 T3 | 1 | 3 | both new ones at value 0 |
| v1a120 T1 | 5 | 5 | **not helped**, same orders |

`a_team_whose_labs_fell_looks_beside_its_allies` fails on the old rule. `an_ally_reads_where_our_fighters_stand` passes, not
seen failing. Not run: full tests, gate.py, perf_check. Not measured: the walk questions the allied fighters add to
`lab_held`, and the site searches (up to one more per ally and lab kind until the ground changes).

## 2026-12-26: v1a121 lost (Angel Crossing, 4 Armada v 4 Cortex, 82e039d), our side fell 29:05

26 of 26 4v4s lost. Spectator: [v1a121.md](docs/spectator/v1a121.md).

| | 4:00 | 8:00 | 12:00 | 16:00 | 20:00 | 24:00 | 28:00 |
|---|---|---|---|---|---|---|---|
| extractors ours (basic+advanced) | 14 | 26 | 30 | 17+2 | 15+3 | 15+2 | 3+1 |
| theirs | 18 | 28 | 38 | 47 | 59+3 | 60+9 | 52+24 |

- Lost 99,087 metal, killed 37,350 (spectator). Fighters 40,388 of it; buildings 27,549 behind at most 360 metal of
  defences; builders 20,350, all 14 advanced constructors among them; four Commanders.
- T2 at 23:57 held every lab as 87-134 energy short with both stores full (725/725, 750/750): 82e039d's rule found no pace.
  Cause unknown.
- `ask.walk` peaked at 616,401 a minute (limit 390).
- **Enemy-owned units of our own faction kill us in every game**, most likely our wrecks resurrected by BARb (which way they
  came was not traced). Losses to our faction's kinds, own fire included: v1a109 68, v1a113 81, v1a114 66, v1a115 74, v1a119
  141, v1a120 61, v1a121 55 (own fire 9). A Shellshocker of theirs killed T3's last two labs.

**Disproved: letting the Commander leave for cover when that ends the fire sooner.** 28 of 32 Commander deaths (v1a113-120)
had refused a cover reached in time because the fire on the way was over its health. Comparing leaving with standing changed
no order in six replays: the forecast says the foes round it die in 1.6 to 7 s. That forecast is the fault: the fight told
over was over in 37 of 216 cases. It counts every fighter in reach as firing all the time, none dying, no foe arriving.
Patch: `runs/kept/commander_cover/`.

## 2026-12-26: a team without a lab was refused one for a few energy, for minutes

**Fault.** Spans without any lab: v1a119 T3 16:43 to the end at 41:49, v1a120 T1 11:32 to 29:56, v1a118 T3 9:09 to 18:33.
Of v1a119 T3's 97 looks at a basic lab in that time 78 were held by energy alone, a Vehicle Plant by a median of 23 energy,
with 547 of 550 metal in store. v1a118 T3: 38 of 78 looks. v1a120 T1: 10 of 12.
**Cause:** the builder's lab was asked only at its full pace; what short energy makes slower was refused outright.
**Decision now** (`Brain::e_frame`, `frame_pace`): a team with no lab, not even a frame, is asked for the fastest pace its
energy does pay, down to what turrets beside it draw anyway, and its builder goes on low for it (`[ANV-PACED]`). The job
list, the order going out, the plan, the tier choice, the high/low switch and the forecast all read the same pace. A second
lab and every other building wait as before.
**Checked:** unit test `a_lab_a_little_short_is_built_slower` fails on the old rule and passes now; the opposite cases pass
(empty store with nothing to spare: refused; no lab: waits). Replays, old code against new:

| Game | Old | New |
|---|---|---|
| v1a119 T3, whole game | no lab ordered after 9:02 | a Vehicle Plant from 18:58, six orders, at 150-301 of 310 power |
| v1a118 T3, whole game | 88 orders | the same 88: **no help there** |
| v1a120 T1, whole game | 39 orders, last lab 6:27 | the same 39: **no help there** |
| v1a120 T0, v1a119 T1, v1a118 T2, to 5:00 | | the same orders |

**Tried and taken out:** the slower pace for every lab (v1a118 T3 then ordered an Advanced Vehicle Plant at 5:14 beside the
ally's of 3:31); leaving the slow lab out of the refused demand (energy priced at 11.9 for 2.8, v1a119 T1 ordered a Bot Lab
at 1:42 beside its Vehicle Plant).
**Open:** what else keeps v1a118 T3 and v1a120 T1 without a lab; the replayed orders of 18:58 are at value 0; nothing closes
the told seconds of `[ANV-PACED]` yet. Not run: the full tests, `gate.py`, `perf_check`. No real game yet.

## 2026-12-26: v1a119 and v1a120, both lost

| | v1a119 | v1a120 |
|---|---|---|
| Map, sides | Salt Reef 1.1, 4 Cortex v 4 Armada | Pinewood Derby, 4 Legion v 4 Armada |
| Code | b619b79 | ec66bdf |
| Lost at | 41:49 | 29:49 |
| Extractors ours/theirs at 4:00 | 18/17 | 6/9 |
| at 10:00 | 42/36 | 5/9 |
| at 20:00 (basic+advanced) | 12+7 / 67+4 | 3+1 / 10 |
| Metal lost / killed | 204,398 / 110,232 | 59,811 / 23,147 |
| Largest loss | fighters 103,319 | fighters 24,888 |

BARb is the opponent, not the yardstick: the library has no player winners on Salt Reef. 25 of 25 4v4s are lost (v1a96 to
v1a120). Reports: [v1a119](docs/spectator/v1a119.md), [v1a120](docs/spectator/v1a120.md).
- **Two advanced labs again (v1a119):** T1 ordered its own at 9:42 though T0's was known; priced by its own fighters alone.
- **Commanders stay until dead:** all four fell in each game, told `stay` with seconds or less to live.
- **The same extractor place ordered again and again:** (1824,2800) 19 times in v1a120; 78 extractor orders, 18 built, all lost.

## 2026-12-26: a lab's remembered place in a killer's reach kept the team from any other place

v1a118 (Angel Crossing, 4 Armada against 4 Cortex): T3's Vehicle Plant fell at 9:09 and no lab stood again, with the metal
store full. Replayed to 17:00 with a reason added at each silent exit: the plant was dropped at 47 looks as
`killed[3536,2720]`, and the other three lab kinds the same way. `lab_site` answered with its remembered place without asking
whether a killer of ours still held it, `jobs_of` then dropped the job there, and no other place was ever searched. The
search had the same hole: the engine names the nearest place per facing, and one in a killer's reach was passed over only
after the wider search had been skipped.

- **Decision now:** a remembered place in a killer's reach is no answer (`kept_serves`); the search leaves held ground out
  before it widens, and goes on from outside the killer's reach (`killed_grounds`); a "no place" found while ground was held
  is asked again on that ground once the killer is gone. The same holds for every building's site (`site`, `site_in`).
- **Checked:** the new unit test fails without the rule and passes with it (also the opposite: a remembered place no killer
  holds is still kept). Replay of v1a118 T3: `killed[` on the plant 53 -> 0. Site searches 26 -> 136 to 17:00, worst minute
  7 -> 43: killers move, and places are held and freed with them.
- **Not cured by it:** in that replay the team still orders no lab. In 50 of 59 rounds the plant was priced below nothing,
  mostly for the Commander's own risk (`com_risk=7130` of -7,646 at 10:15), who stood in the base at 620-830 health under
  fire. The energy refusal, held before to be the second cause, decided 9 of the 59. That base was lost in the fighting.
- **Tracing:** `[ANV-BELOW]` says `killed[x,z]`, `refused[x,z]` and `ground[being read]` where it said `unpriced`.
- Not run: the full tests, `gate.py`, `perf_check`. No real game yet.

## 2026-12-26: an ally's lab was forgotten as soon as its frame stood

**Fault (v1a117, Pinewood Derby, 4 Legion):** T1 ordered an advanced lab at 4:49 (f=8672). T3 ordered its own at 5:43,
credited with 12,453 of allies' orders, and T0 at 6:45 with 9,132, though that credit is 0 while an ally's lab is coming.
**Cause:** `labs_coming` read the claims, and `on_created` ends a claim as its frame is placed. An order placed with a lab
still coming was dropped with it (`stands`).
**Change:** `labs_ordered` (lab.rs) reads the builders' jobs instead. New log line `[ANV-TEAM] coming`.
**Shown by replay of T1's own game:** the old rule told of the lab at f=8685 and no longer at f=8955; the new one tells it from
f=8685 on to 9:43 and after. Unit test `a_lab_is_coming_while_it_is_a_builders_job` passes; the old rule was shown wrong by the
replay, not by that test. **Not checked:** the effect on the side in a game, the full tests, the gate, perf_check.
**Known missing:** the wait told is at full pace. T1's frame was 13% done after two minutes and 27% at 10:00, so allies may
wait long for a lab that crawls.

### v1a118, Angel Crossing 1.5.1, 4 Armada against 4 Cortex (4c93504): lost at 18:39

- Shorter than v1a115 (21:20) and v1a112 (24:18) on the same map. 23 of 23 4v4s lost. One game: no verdict on 4c93504.
- Extractors ours/theirs: 2:00 6/9; 4:00 11/19; 6:00 17/26; 8:00 24/32; 10:00 26/37; 12:00 19/42; 14:00 14+1/56; 16:00 14/64;
  18:00 3/69+3.
- Metal lost 49,639 (339 units), killed 13,943 (173): buildings 15,537 (148), fighters 13,167 for 11,843 killed, Commanders
  10,800 (4), builders 10,135 (all 69 made). 62 of 65 extractors lost. Army 3,458/6,303 at 8:00, 3,060/15,422 at 12:00.
- T3 had no lab from 9:09 to the end with a nearly full metal store: the energy decision refused its Vehicle Plant again and
  again, at 11:48 for 12 energy short in 81 s with 1,150 in store. v1a115 had the same fault. Open, worked on next.
- T1 filled its store to 4,200 and wasted 3,695 metal.
- T2's Advanced Vehicle Plant, ordered 3:31, stood 10:41-13:31 and made four units. One advanced constructor changed teams
  (T2 to T0, 12:50) and got no upgrade order. Two upgrades ordered, one built (12:59), lost at 14:00.
- `[ANV-PACED]` fired 10 times: the energy decision held labs 97 times against 596 in v1a117 (another map). Its told seconds
  are poor: 7 of 10 units came sooner (a Mauser told 187 s took 16), 2 later, 1 on time. No tool closes that forecast yet.
- Nothing walled in, no door blocked. Full report: `docs/spectator/v1a118.md`.

## 2026-12-26: a finished advanced lab that built nothing for ten minutes

Found in v1a117: T0's Advanced Bot Lab stood from 13:53 to 23:51 and no unit of it is logged. Its Advanced Construction
Bot was refused 339 times for energy, 317 of them with no helper on the lab, while 1,000-1,200 energy lay in store and 90-160
came in a second. The pace fix of the same day (49242d6) asks a slower pace, but no slower than the lab's own power, and an
advanced lab's own power is 600: alone, its fastest pace was its slowest. The bot takes 19 s and 360 energy a second there.

- **Changed:** only what the high/low switch can't hold back, the lab's Construction Turrets, sets the slowest pace
  (`slowest`), up to the horizon. Below its own power the lab is put on low (`Brain::paced`), where the game gives it what
  the other work leaves over, so the store is not emptied. The forecast draws it at that pace. The paces are tried from
  fast to slow, so a shortage minutes ahead doesn't refuse a pace that ends before it.
- **Tests:** a lab alone on 100 spare energy a second makes the bot in 58 s; four turrets beside a Bot Lab are still refused
  (sim es10). Both fail on the old rule.
- **Not known yet:** its effect in a game. T0's metal store was near 0 for much of that time, so metal would have slowed the
  bot as well. A slow unit also holds the yard longer; the order of the picks isn't weighed again for that. The full tests
  and the gate were not run.
- **Missing:** a flag or gate for a finished lab that makes nothing.

### v1a117, Pinewood Derby, 4 Legion against 4 Armada (724db37): lost at 33:17, our longest there

Extractors, ours to theirs: 7 to 9 at 6:00, 8 to 9 at 10:00, 7 to 10 at 14:00, 4 to 11 at 18:00, 0 to 15 at 32:00. Income was
level to 12:00 (37 to 39 metal a second) and 24 to 40 at 16:00. Army value 6,742 to 10,312 at 12:00, 5,268 to 15,759 at 16:00.

- No extractor was finished from 6:58 to 18:24. 78 orders in the game gave 16 extractors and 2 upgrades; the same contested
  spots were ordered 8 to 10 times.
- Four advanced labs were ordered (4:49, 4:50, 5:43, 6:45) and two stood, at 13:53 and 14:11. T3 and T0 ordered theirs
  beside T1's coming one, which 'one advanced lab a side' should stop; why it didn't is not traced.
- The wishes now last until the first lab stands (724db37 works). Four advanced constructors reached an ally, all from T3 to T2.

### v1a116, Salt Reef, 4 Cortex against 4 Armada (b940e2f): lost at 28:24

v1a113 lasted to 42:26 on the same map and sides. Extractors 33 to 23 at 5:00, our best yet, 39 to 48 at 10:00, 23 to 71 at 16:00.
Metal made to 10:00 was 39,609 to 34,949, yet at 10:00 we had lost 6,436 metal of units and killed 542. 22 extractors fell to
Rovers and 17 to Pawns by 20:00; our defences were worth 1,415 at 10:00 against 4,365.

- Three advanced labs were bought, one each by T3, T1 and T0. First advanced extractor at 11:40.
- T3's lab built Fiends (1.7-7.0 per cost) before its allies' constructors (0.4-2.0): value put them there, not energy. Whether
  the two scales can be compared is not proven.
- **Raiders nobody hunts:** of 964 raider-rounds to 12:00, 301 were hunted; 82 left alone would have been won by the teams together
  (v1a115 165 of 1,261, v1a114 106 of 766). An upper bound: strengths are added plainly.

Both spectators' reports: [v1a116](docs/spectator/v1a116.md), [v1a117](docs/spectator/v1a117.md).

## 2026-12-26: a shared lab that is only coming is still wished for

Why v1a115's shared advanced lab was dropped after it was ordered. A team told its allies a wish of 0 as soon as any of
them had an advanced lab standing **or coming**, and those wishes are part of the holder's own price of that lab, which it
weighs again on the way. Ordering the lab took away what made it worth ordering.

- **T1**: ordered at 7:40 worth 4,820; 6,074 at 7:42, -2,282 at 7:44; all three allies' wishes read 0 by 7:55.
- **T2**: ordered at 6:46 worth 1,485; two of three wishes were 0 by 6:53. It was not dropped for that: at 6:54 its price
  still held 7,072 of wishes, and the lab was refused for 14 energy lacking at 233 s when a foe had it weighed again. At the
  next pick it was worth 1,631, behind an extractor. That refusal is **not fixed**.
- **Now** (`team::still_wished`): the wish ends when an ally's advanced lab stands. A team still never orders a second
  one while an ally's is standing or coming (`asked_of`, unchanged).
- Checked: `a_coming_lab_is_still_wished_for` fails on the old rule and passes now; 23 team tests; comment gate. Not checked:
  its effect in a game, the full tests, the gate.
- Energy refusals of builders' jobs in v1a115 are mostly small and near: medians of 37-71 energy at 9-14 s.

## 2026-12-26: v1a115, Angel Crossing, lost at 21:20; the side's army counts the allies' fighters

**v1a115** (Angel Crossing 1.5.1, 4 Armada Anarvā against 4 Cortex BARb hard_aggressive, code 49242d6): lost at 21:20. The
same map and sides was lost at 24:18 in v1a112. 20 of 20 real 4v4s lost.

| minute | 2 | 4 | 6 | 8 | 10 | 12 | 14 | 16 | 18 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|
| our extractors | 7 | 14 | 26 | 26 | 25 | 23 | 14 | 13 | 8 | 3 |
| theirs | 11 | 22 | 24 | 28 | 32 | 41 | 53 | 62 | 65+1 | 70+5 |
| metal killed | 26 | 163 | 600 | 1,344 | 3,885 | 4,241 | 6,913 | 10,537 | 12,109 | 16,011 |
| metal lost | 0 | 323 | 2,135 | 5,664 | 10,666 | 16,024 | 25,001 | 31,643 | 39,852 | 50,860 |

- Blitz 106 built, 106 lost (11,660 metal). Half of the 98 whose loss line could be read died within 68 s of being built.
  Construction Vehicles 57 of 57 (7,695), all four Commanders (12:33, 18:08, 20:52, 21:19). Thugs killed 14,694.
- No advanced lab stood. Two were ordered, at 6:46 (T2) and 7:40 (T1), and each builder was on another job 8-19 s later:
  the allies' wishes summed in the price (`asked=`) went 13,292, 0, 6,222, 15,683 within minutes. Later orders (13:24 on)
  were priced at 0. **Open, the next fault to fix.**
- The builders' walk forecast on its first real game: 61.0 deaths told, 80 came, over 329 walks (`tools/way_close.py`). Too
  hopeful where it says 0.05-0.10 (2.2 told, 10 came).

**Fixed after it: one team's army was weighed against four.** `force_ctx` set the fighters of all four enemy teams against
our own team's alone (sim lab5 T0: 96-1,173 of force against 12,212). It now adds our allies' standing fighters to our mix
and force (`ally_mix`, `side_mix`). Everything that prices a fighter or a lab's split reads it: `force_value_t`,
`split_value`, `our_raid_value`, `raid_value`, `army_exchange`, the lab choice. What allies' labs will add is not counted,
nor do an army's own decisions to go or stay (`our_force`) or `lab_held` count them yet.

- Tests: `side_mix_tests` 2 passed; with the old rule 1 failed. A 1v1 is unchanged (no allies, same mix).
- v1a114 replayed to 16:00, old and new: 163 and 188 building orders over the four teams, extractors 55 and 56, advanced lab
  orders 1 and 4 (all four T3's). A replay can't show whether fights go better.
- Not run: full tests, `gate.py`, `perf_check`, a practice game.

## 2026-12-26: Pinewood Derby has 18 metal spots, 9 on our half

A correction: my working notes said 36. The engine gives 18 (`[ANV-INIT] spots=18`, v1a114), and the two 1v1 replays there used 18
(c425ee6a) and 17 (54bc046b).

- Four of our teams share 9 spots. The 8 extractors they had at 3:00 (sim lab6) are nearly all of them, so there the side's metal grows
  only by upgrades, by keeping what stands, and by taking the enemy's half. Sim lab6 went from 8 at 8:00 to 5 at 15:00.
- Players' upgrades: both Pinewood replays end before 10:00 with no advanced lab. Of the three 4v4s in the database one is long enough
  (d2eea46a, Tabula Remake, 17:54): the winners' first advanced lab 12:28, then 14:59, 16:22 and 17:11, one for each player;
  first upgrade 13:37, six by the same player at the end. One game, so no rule.
- Not the cause: `metal_spots` filters on `y > 0`; `y` there is the spot's metal, not its height, so no spot under water is dropped.

## 2026-12-26: a lab's unit is built at the pace its energy pays

The shared Advanced Bot Lab of sim lab5 stood from 10:37 and made two Ballistas to 20:00 and no Advanced Construction Bot.

- **Found:** the energy decision asked for a unit only at the power of the lab and all its helpers. With the commander and a
  constructor on it (600 power) an Advanced Construction Bot took 6,900 energy in 19 s, 360 a second on 140-290 made, so 1,000-1,200
  in store ran out after 3 s and it was refused, 407 times in the game. The forecast's arithmetic was right (84-354 energy
  short, the median by kind). At the lab's own 200 power it takes 120 a second.
- **Changed:** `e_unit` asks full help first, then the pace without the helpers the high/low switch can hold back (`yields`,
  `paid_secs`). The order finds the fastest pace paid by halving and books that one. `priorities` already put helpers whose draw doesn't
  fit on low. Construction Turrets are never switched, so theirs stays counted in full (sim es10).
- **Practice game lab6** (lab5's setup and seed, one game): three Advanced Construction Bots, one each for T3 (15:09), T0 (16:13) and T1 (19:01),
  and the first Advanced Metal Extractor at 17:43; lab5 had none. Energy refusals logged 25,623 -> 7,419. The advanced lab stood later, 14:15 against 10:37; why
  is not looked into.
- **Not helped:** extractors. The side had 8 at 5:00 and 5 at 20:00 (lab5 8 and 4), and built three more after 3:00.
- **Builders lost to aircraft** (counted the same day, not fixed): lab4 8 of 21, lab5 14 of 38, v1a108 3/26, v1a109 4/74, v1a110 38/123,
  v1a111 9/26, v1a112 4/83, v1a113 28/195, v1a114 4/37.
- Run: the two new tests (`paid_secs_tests`; the first fails on the old rule), the comment gate. Not run: the full tests, `gate.py`,
  `perf_check`, a real game.

## 2026-12-25, late: no advanced lab at a loss beside an ally's

Practice 4v4s in memory on v1a114's Pinewood Derby tape, 4 Legion v 4 BARb `hard_aggressive`, 20 minutes, one seed each. They
show mechanisms, they are not results. `lab4` is bb3c803, `lab5` has this change.

**Found in lab4.** The shared advanced lab goes up (T0, ordered 3:30, standing 12:44; T1 gets an advanced constructor 15:29), but
the other teams order their own beside it, all logged as worth 0: T1 8:33 and 19:04, T2 16:41, T3 17:28. The 0 hid a loss: T1's
at 8:33 was priced at -4,186 and carried out as the least bad answer to "metal short". Two causes:

1. A lab or turret counted as closing the whole metal and energy gap (15,210 there). It makes neither, and what its
   constructors bring in is in its price already. In real games: 9 labs in v1a113 (8 Advanced Aircraft Plants), 3 in v1a114.
2. The next tier was due for each team alone, though the lab's price already asked for an ally's (`ally_above`). v1a112
   16:22-21:02: T0, T1 and T2 decided on advanced plants 24 times at -4,075 to -16,170.

**Changed.** `gap_answered` gives a lab and a turret nothing of a gap (metal thrown away is still answered up to their cost);
`tier_due` is false while an ally has or is building such a lab. One of our own is then built where its price pays. A team with no
ally lab, and every 1v1, decides on the tier as before.

**lab5 against lab4:** no advanced lab ordered at a loss (4 before); T0's stands at 10:37 (12:44). Two teams still ordered one each
before either stood (T2 6:25, T0 6:45), both at a positive price.

**Still open, and the largest fault:** 4-9 extractors for four teams all game and none upgraded by 20:00, in both. In lab4 T1's
advanced constructor #5736 came 15:30, first found both own spots "unpriced" with no reason logged, repaired a Wind Turbine for
15 s, then ordered the upgrade at (448,704) (worth 3,993). The upgrade's draw (8.3 metal a second against an income of 6.9) stood
behind a Construction Bot and Satyrs for more than half the time (`[ANV-PRIO]`: first 79 s, behind 101 s), and it wasn't done by 20:00.

Checked: `gap_tests` 5 passed, the two new ones for the fault fail on the old rules; comment gate. Not run: full tests, `gate.py`,
`perf_check`, a real game. Not installed yet (waits for BAR to close).

## 2026-12-25: the allies' wishes for a shared advanced lab are back with the last two fixes

Asked: at 5:00 of v1a114 (4v4, Pinewood Derby, Legion) nine extractors stood on our side, an upgrade was worth about
3,957, and yet the three allies' wishes for advanced constructors, which the holder of the lab counts (`asked=`), read 19
to 3,000 and often nothing. Why?

- **Older code.** v1a114 ran 3b9ab52. The same moments replayed on ba1a47b wish for far more (converted value over cost):

| | 5:00 | 6:00 | 8:00 | 10:00 |
|---|---|---|---|---|
| T0 real / now | 2,943 / 7,018 | 177 / 7,844 | 66 / 6,181 | 66 / 4,480 |
| T2 real / now | 644 / 2,687 | 1,056 / 1,975 | 53 / 6,620 | 659 (spy bot) / 7,289 |

  The builder's life read at its job (8032ab5) and the raid that comes as often as the game has shown (ba1a47b) are what
  changed between the two; their shares were not told apart.
- **The holder's replay never saw it.** A replay runs one team and reads what the others told from the tape, so every
  holder was still priced on the old wishes. `decide --shared` now takes `KEY@frame=...` and `--shared @file`.
- **With the four teams' present wishes given to each other**, to 16:00: advanced labs ordered 1 -> 7 over four separate
  replays, first at 7:00 (T1) instead of 12:58 (T0); T3 10:10, T0 12:28, T2 14:40. Extractor orders 52 -> 57. The replays do
  not see each other's labs, so this does not show that ONE lab is built, and the world on the tape does not answer our
  orders. A real game has not been played on it.
- **Corrected:** a wish worth nothing was never logged, so T3 first read as wishing 8,628 from 4:00 to 7:00 when it wished
  nothing from 2:00 to 8:00. `[ANV-TEAM] wish` now logs the noughts too, with their reason.
- **Still open:** T3 wishes nothing until 8:28; its best advanced constructor then gains 493 for a price of 529, its best
  upgrade valued 311.

## 2026-12-25: a raid on a finished building was read as certain

**Fault.** The price of every building but towers and extractors held a loss `up_risk`: the share of a raid there that we
would lose (`lab_held`), as if that raid surely came. As their army grows, every building of ours reads as lost.
Closed against what happened, building by building (chance told at the order that it stands 600 s, or to the game's end):

| v1a110 to v1a114, 889 buildings | stood | told | with the raid rate |
|---|---|---|---|
| ordered 0-5 min | .90 | .85 | .85 |
| 5-10 | .84 | .77 | .78 |
| 10-15 | .78 | .59 | .69 |
| 15-20 | .83 | .50 | .81 |
| 20-60 | .77 | .33 | .76 |
| all, squared miss | .81 | .55, .309 | .77, .184 |

v1a105 to v1a109 (634 buildings, not used to choose the form): stood .80, told .65 (.309), raid rate .80 (.216).

**Change.** Raids come as often as this game has shown (`Raids`, est/hold.rs): the side's losses, over the seconds its
buildings stood, each at the share of a raid it would lose. The chance to stand is `exp(-rate x (1 - fight) x seconds)`.
Read over all four teams (`Anv_allyRaids`), since one team loses only 2 to 15 buildings by 16:00. The fight still counts in
full while the side has lost nothing (rs163's lab, killed at 2:32), under a tower of theirs, and against a raid on its way.
The note reads `[up_risk= up= fight=]`: `up` the chance told, `fight` the share won.

**Weighed and not taken:** the plain life of our buildings had the lower miss in both sets (.178, .179), but it can't see the
place: at 800-1800 from home in v1a105 to v1a109 only .22 of nine stood, told .80 by it and .58 by the raid rate, which is
still too hopeful there.

**Effect in a replay of v1a114 to 16:00** (four teams, the side's record given as one loss in 900 s for the whole game, since
a replay plays one team): orders 162 to 163, extractors 54 to 52, upgrades none in either, advanced labs 2 to 1. Median
price of the advanced lab: T0 -15,462 to -11,588, T1 -17,250 to -6,734, T2 -13,861 unchanged, T3 -3,220 to -3,359. **So the danger is not
what keeps the shared advanced lab below nothing.**

**Tests:** `raids_tests`, 2 pass; with the old rule the first fails. The full tests, `gate.py`, `perf_check` and a real
game have not been run on it. No gate closes `up` yet. The unfinished frame's raid (`frame_risk`) is still read as certain.

**Tried before it and disproved: "the standing risk charges the building's price a second time".** Taking the price out
once left the rebuilding unpaid: a building that falls and is built again costs its price once more, and the old sum has that
right wherever the building is worth its cost. In the replay the advanced labs ordered went from 2 to 0 and Aircraft Plants from 2 to 8. Taken
out; the patch is `runs/kept/lab_trial/stand_loss_disproved_2026-12-25.patch`.

## 2026-12-25: a constructor's life is read at its job, not over the whole map

Owner, 2026-12-25: "looks like you cant beat barb 4v4". It is so: all 19 real 4v4s, v1a96 to v1a114, are lost.

**Found.** From about 5:00 on, a constructor's best extractor upgrade was priced ever lower, and the advanced lab with it. The
metal it brings was still counted at 2,000 to 5,500. What fell was how long our constructors live: one figure for the whole
map (v1a114 T0: 738 s at 5:47, 539 at 7:15, 248 at 8:47, 176 at 11:21), so an upgrade inside our base was priced like a trip
to the front.

**Measured** over the extractor trips of v1a110 to v1a114, from the order to its end (died, and seconds per death):

| minutes | nearest .30 of the way | .30 to .45 | beyond .45 |
|---|---|---|---|
| 0-15 | 7 of 133 trips, 415 s | 14 of 88, 169 s | 110 of 394, 92 s |
| 15-60 | 91 of 596, 164 s | 37 of 324, 204 s | 41 of 132, 68 s |

After 15:00 home is no longer safe, so "home is safe" would be a wrong rule.

**Decided.** `Fates` (team.rs) books each builder job's seconds by how far out the job lies and each death where the builder
fell; `builder_life` reads what happened no farther out than the job. Readers: each extractor spot a new constructor is
weighed for (`weigh_spot`), its energy and reclaim jobs (at the lab), and through them the lab's pick, the advanced lab's
price and the wish told to allies. It replaces the two records of builders' lives (`builder_dead_s`, `builder_dead_kind`).

**Replayed**, v1a114's four teams to 16:00: the best spot after 4:40, median, T0 153 to 2,796, T1 -170 to 1,852, T2 319 to
3,896, T3 1,491 to 1,706; worth something in 65 of 89 readings before, in all 89 now. An advanced lab is ordered by T0 at
12:58 and by T3 at 13:28, by none before. A replay plays each team alone, so whether the second would have been left out for
the first is not shown. Both are still late, and most of the lab's readings are still below nothing.

**Checked:** `a_home_job_is_not_priced_by_deaths_at_the_front` passes, and fails with one life for the whole map; the other 21
team tests pass. **Not checked:** the full tests, gate.py, perf_check, a real game. Known gaps: a job's seconds are booked only
when it ends, each team learns from its own dead only, and the told life of a spot is neither logged nor closed against
what came.

## 2026-12-25: three things that are not why the shared advanced lab reads below nothing

v1a114 (4v4, Pinewood Derby, Legion v Armada, lost 20:55) priced an advanced lab again and again and never began one. Replays
of its four teams on 9932d01, nothing played, nothing installed:

- **Our lone army against all four of theirs.** A split's constructors count for the share of their jobs our army would hold,
  and that army is one team's while the enemy's is all four teams' (T0 5:32: 4,806 of upgrades counted as 366). Trial with our
  force counted four times: the constructors' part about doubled, the lab's price was the same in 21 of 23 readings. Not the
  cause. The uneven count is a real fault of every force value in a team game and stays open.
- **Constructors or fighters, never both.** A lab's output is the larger of its fighters alone and its constructors' split, and
  the split holds only the new jobs. Trial adding what the fighters of the metal left over win
  (`runs/kept/lab_trial/both_parts_2026-12-25.patch`): readings above 0 went from 4 to 3 over the four teams to 16:00, as the
  labs we have rise by the same (`kept`). Taken out again. The either/or is a real fault too and stays open.
- **The displaced output charged twice.** Read in the code: `kept` is the flow after the lab stands, `cost` the lab's own metal.
  Charged once.

Also found: **what an ally says it would order swings with the energy forecast of that second.** T2's wish went 9,520, 3,709,
166, 12,900 and 446 from 2:19 to 3:05, by one energy building among the constructor's jobs (6,452, none, 10,154), while its
upgrades stayed at 700 to 3,300 each. Allies' orders were above 0 in 85 of the lab's 140 prices, up to 12,515.

New in the log: the wish says what it rests on, and the lab's split what each constructor kind came to (`tried=`).

## 2026-12-25: an upgrade too dear for the income alone was never first

Not installed, not in a real game yet (the owner's BAR is open). Replays of v1a114 only.

- **Found** while asking why the team's advanced lab is almost never worth it (over nothing in 4 of v1a114's 153 prices).
  The lab's note now tells what each constructor we have none of would do (`con=`). T0 at 5:32: the best upgrade was
  worth 3,147 over the time left, yet priced at -385: its building was forecast at about 678 s.
- **Why:** an Advanced Metal Extractor (640 metal, 8,100 energy, build time 14,100) takes Legion's advanced bot (build
  power 195) 72 s at full supply and draws 112 energy a second, more than one player makes then. A job the income could
  not pay whole was never "first" (`first_over` gave infinity), so it was forecast as one sharer of the income, and the
  live switch (`high_low`) left it behind whatever worse work fitted.
- **Changed:** the best-paid job goes first even so, at the pace the whole income pays (`shared_secs` with nothing beside
  it), in the forecast and in the switch. A resource a job doesn't draw no longer holds it back (`fits`): a Solar
  Collector, built of metal alone, runs beside the upgrade that is short of energy.
- **Who reads it:** a constructor's upgrades and spots (`spot_kind`, `weigh_spot`), the extractor jobs (`first_secs`), the
  switch. **Opposite case:** a job worth less than one that runs still shares what is left.
- **Replayed, v1a114 to 14:00, before and after:** extractor picks 21 to 26, 23 to 27, 23 to 25, 29 to 30 (T0-T3); switch
  lines 62 to 25, 61 to 59, 83 to 53, 102 to 105. T0's advanced bot at 5:32: best upgrade 0 to 2,745, all its work 0 to
  4,525. T3's does not change at any price.
- **Not reached:** the advanced lab's own price stays below nothing (T0 5:32: -7,234 to -7,626). The bot's work is not in
  what the lab is said to make (`split=-`), and `cost=` is many times the lab's price at some moments. Next.
- **Tests:** `the_best_goes_first_even_where_the_income_cannot_pay_it_whole`,
  `the_best_job_too_dear_for_the_income_has_the_whole_of_it`; both failed with the fix taken out. **Not run:** the full
  tests, `gate.py`, `perf_check`. The forecast building times have not been closed against a real game yet.

## 2026-12-25: most builders die on walks where no danger was told

Measured over the builders sent to extractors in the 4v4s v1a110 to v1a114:

- With no danger told, 147 died and 311 extractors were built. 105 of the 147 died on the walk, 27 at the spot, 15 long after.
- Built against died by minute: 94/5 to 5:00, 76/22 to 10:00, 34/32 to 15:00, 43/24 to 20:00, 64/64 after.
- Deaths per 1,000 s walked: 1.3 to 5:00, 5.5 to 10:00, 9.5 to 15:00; by game 5.1 (v1a113) to 17.7 (v1a111).
- Of 626 walks 256 ended in death; the known foes told 132 of them (log loss 1.00; one fixed chance for all: 0.68). With the
  rate of deaths a second walked learnt during the game added: 231 told and 0.58 when all allied teams learn together, 212 and
  0.63 when each learns from its own dead.
- **Disproved:** weighing deaths by how near they were, or by how deep towards the enemy, forecasts no better than the plain rate
  of the side (0.585 to 0.605), though ground past 45% of the way is about twice as deadly.

**Changed:** each team counts the seconds its builders walk to jobs and those that die on the way, ground and air apart. All
allies read the sum (`Anv_allyWalks`, `Brain::read_walks`). The chance to die on a walk of that length takes its share of the job
and the builder, for building jobs and for a wreck's reclaim. The Commander's way keeps its own price (`com_risk_rel`). The rate
is 0 until a builder has died. `[ANV-WAY]` closes each walk, `tools/way_close.py` sums them.

Replayed with a fixed rate (older tapes hold no shared count, so the real rise of the rate is not replayed):

| Game, team | deaths per 1,000 s | extractor first picks | different spots |
|---|---|---|---|
| v1a113 T0 to 14:00 | 2.5 / 5.1 (the whole game's) | 54 → 58 / 38 | 40 → 41 / 35 |
| v1a113 T1 to 14:00 | 2.5 / 5.1 | 34 → 38 / 35 | 28 → 30 / 28 |
| v1a114 T1 to 9:00 | 13 | 8 → 8 | not counted |
| v1a114 T0 to 9:00 | 6 | 10 → 10 | 5 → 5 |

**It does not keep builders off the deadly spot by itself.** v1a114 T0's trips to (4400,960) are now told 44 to 56% likely to end in
death and are worth about half (5:32: 1,988 to 987), but they stay the best job: what else the builder could do is worth
less. What is missing is something that makes the way safer, such as fighters going with it.

With no deaths the picks are the same as before, line for line. **Not checked:** the whole test set, `gate.py`, `perf_check`, a
real game. A fall in extractors in the next games is the first thing to look for. No gate over `[ANV-WAY]` yet: its limit needs a
real game's numbers.

## 2026-12-25: a job past certain death was still the best job; v1a114 lost at 20:55

v1a114, Pinewood Derby, 4 Legion Anarvā against 4 Armada BARb hard_aggressive, code 3b9ab52 (the pooled advanced lab): lost at 20:55
(v1a111, same map and sides, 18:15). Extractors ours / theirs 9/9 at 5:00, 8/9 at 10:00, 6/10 at 15:00, 1/15 at 20:00. Lost 43,328 metal,
killed 11,929. Spectator: [v1a114.md](docs/spectator/v1a114.md).

- **Pooling did not get a lab built.** The allies' orders counted (`asked` above 0 in 90 of 153 prices), but the lab was worth
  something in only four of them, all before 4:00, and was planned behind far extractors whose builders died. After 4:00 it was never worth it.
  Simple constructors ordered from allies: four delivered, 34 to 57 s after the order; T1's two never came.
- **Extractors stopped by dead builders.** Ordered 77 times, built 10, none finished from 4:10 to 16:33, though our army was the larger
  until about 11:30. All 34 Construction Bots died, most on the way to (4400,960), (3680,1360) and (2320,1536), sent there by all four teams in turn.
- **The cause fixed:** where the towers' fire on the way was as much as the builder's health, only the builder's price was taken off the
  job, not the job. T1 7:35: 700 health through 2,415 damage to an extractor still priced 4,255. Trips by what their order forecast, v1a110 to v1a114:

  | forecast on the way | builder died | extractor built | sent elsewhere |
  |---|---|---|---|
  | certain death by towers | 84 | 13 | 164 |
  | some tower fire | 18 | 9 | 93 |
  | more than half lost to moving foes | 20 | 1 | 19 |
  | none | 147 | 288 | 941 |

  Replayed with the recorded games: v1a114 T1 to 9:00, 1 of 37 first picks changed (the extractor through 2,415 damage, 7:08), and the
  deadly job is gone from the order of 7:35; v1a113 T1 to 14:00, 9 of 102 changed, first picks that are extractors 37 to 34. So the
  fix is real and small. One first pick still goes through certain death there, a job worth 0 (`corexp@6832,1152`, 12:02): not looked into.
  An earlier death at the same spot warns of little (15 of 119 unforecast deaths had one, 10 of 281 finished trips), so sharing the places
  where builders died among allies was not built.

  Fire now takes the same share of the job as of the builder (`fire_loss`), as moving foes already did (`way_loss`). Still open: the
  147 that died with no fire forecast, and a wreck's reclaim, which still loses only the builder (`dies` in `reclaim`).
- **Our dead fought for them:** Phobos in enemy hands killed 6,660 metal of ours, their second-largest killer. BARb resurrects
  what we lose near it (24 units by the spectator's count; that they were ours is inferred). Not fixed.

## 2026-12-25: a team game's end was told as its first Commander's death

Owner, of the live page's "Lost at 16:23" on a 42:26 game: "you cannot even count time". The harness called a game decided when any
one team's last Commander died. In a 4v4 the allies play on, so the page's result time, its charts and the harness's killed / lost
counters all stopped at the first Commander of v1a96 to v1a113. Now a side has to lose its last Commander (`[HARNESS] side_fell`), and
the page and `swing.py` take the end from one place (`game_files.game_end`): v1a113 42:26, v1a112 24:18, v1a110 40:02, v1a95 (a 1v1)
unchanged at 26:20. The older team games' killed / lost counters stay cut in their records; v1a114 was already running and has them
cut too. Tests: `GameEnd` in `tool_tests.py`. The harness's own change is seen in a game first in v1a115.
A server started before an edit also stored its old answer as the new code's; stored pages now carry the running code's mark (`LiveStamp`).

## 2026-12-25: v1a113 lost at 42:26, our longest 4v4; our Commanders shot our own labs

Salt Reef 1.1, 4 Cortex Anarvā v 4 Armada BARb hard_aggressive, code a3bfd2a (the pooling fix below was not in it yet).
v1a110, the same map and sides, was lost at 40:02.

| Minute | Extractors ours / theirs | of them advanced |
|---|---|---|
| 5 | 29 / 25 | 0 / 0 |
| 10 | 40 / 42 | 0 / 0 |
| 15 | 38 / 59 | 1 / 0 |
| 20 | 28 / 66 | 11 / 11 |
| 25 | 25 / 69 | 17 / 22 |
| 30 | 29 / 68 | 24 / 43 |
| 35 | 22 / 70 | 19 / 63 |
| 40 | 19 / 76 | 17 / 70 |

- **Better:** 24 advanced extractors stood at 30:00, the most in any 4v4 of ours. Allies paid T3's advanced lab 3,548, T2's
  1,819, T0's 585 and T1's 325 metal, and constructors were handed over: 13 `gave` lines, among them T3's Advanced Construction
  Bots to T2 at 11:50 (90 s after the order) and to T0 at 12:23 (146 s), and T0's Advanced Construction Vehicle to T2 at 17:56 (74 s).
  Four advanced constructors reached an ally in the whole game; after its lab fell T3 ordered nine more and got none (spectator).
- **Not better: one lab for the team.** Seven advanced labs were built: T3 9:51, T1 12:05, T0 15:49, T2 24:07 and 31:15, T0 34:01
  and 39:00.
- **Lost by metal** (357,035 in all): Pounder 57,200 (260 of 267 made died), builders 46,855 (212 of them), Quaker 31,200 (78 of 79), Tiger 23,460 (34 of 37), Advanced Construction Vehicle 22,040 (38 of 39, among the builders).
- The spots were lost from 10:00 to 20:00 again (40 to 28), as in v1a112.

**Fixed: our own only lab shot by our own Commander.** The D-gun's price took a lab of ours on the shot's line at its building cost
alone (v1a112 T3 f=18075: `gain=800 ours=617` for one Grunt, and T3 had no lab for the last 14 minutes). Our Commanders killed five
labs so in v1a102, v1a107, v1a112 and v1a113 (two); in the first three no lab was built there again, in v1a113 a lab of another kind
75 s after the second. A lab now also counts what our income would have become in it over the horizon, less what our other labs would
make of it (`lab_brings`, read by `dgun_worth` alone), as an extractor's metal already was. Replay of v1a112 T3 with it:
the shot at f=18075 is not fired; the Commander shoots the same Grunt half a second later (f=18090, `ours=0`), the plant off the
line. The new test fails without the change and holds the opposite cases (a second plant beside it, a gain of 75,443). Not run:
the full tests, the gate, `perf_check`.
Not covered: labs caught in a Commander's death blast, and shots of other units (26 `[ANV-OWNFIRE]` lines in v1a113). Everything else the spectator saw: `docs/spectator/v1a113.md`.

## 2026-12-25: one advanced lab paid for by the whole team (v1a112's fault; v1a114 played it and never began a lab)

Owner: "no resource pooling for the advanced lab? still no cooperation?" In v1a112 the allies paid 414 (T0), 29 (T2) and 430
(T1) metal for advanced constructors, and none came. Two causes:
- **The lab's value left the allies' orders out.** They counted only for lab time our own metal left idle, and our own metal
  filled it (T0 8:24: `free=14.4 disp=4.8 dm=19.2 asked=0`). Now an ally's order also takes the place of our own output there
  where it is worth more a metal (`team::wished`). Orders worth less than our own output still count for nothing.
- **They were paid from leftovers.** Every ten seconds a team sent what its own builders had left in the store, about 10
  metal. The debt is now a job among our own, ranked by the same worth (`team::debt`, `priorities`), and while it is among the
  work that runs first it is paid each second, from the order on, so also while the lab is still a frame (`Brain::pay_on`).

Replay of v1a112 to 12:00, before / after, of the notes on the advanced lab: allies' orders counted as nothing T0 10 of 26 /
1 of 32, T1 10 of 22 / 1 of 41, T2 8 of 21 / 3 of 22; the lab worth building T0 6 / 8, T1 3 / 6, T2 4 / 13.
A replay can't show the payments, since the metal sent is the recording's. Two new tests, 20 team tests pass; the new ones were
not run on the old code (their functions are new or changed their arguments). Not run: the full tests, the gate, `perf_check`.
Still open: the lab's own frame is paid by its holder, helped only by what allies pay ahead for their orders.

**From v1a112's spectator** (`docs/spectator/v1a112.md`), not fixed yet:
- Advanced lab: 7 orders by three teams, none before 16:22; T1's stood 243 s after its order, told 347 s.
- All four teams opened with a Vehicle Plant. v1a109, before the opening fix, did too on this map, so the fix isn't shown.
- Our own fire and Commander blasts killed 28 of our units (about 6,827 metal, logged without a name). T3's Commander shot its
  own only Vehicle Plant at 10:02 while Grunts attacked it; T3 had no lab for its last 14 minutes, and its metal store was full.
  T1's Commander blast took our only advanced lab, its Vehicle Plant and six more (3,951).
- 65 Construction Vehicles lost, 55 on extractor trips. Janus and Blitz went in small groups into Pounders, Thugs and Guards.

## 2026-12-25: v1a112 lost at 24:19; a spot an ally "would take" was worth nothing and stood empty

Angel Crossing 1.5.1, four Armada against four Cortex BARb hard_aggressive, code 3420176 (page: `docs/spectator/v1a112.md`,
written by the spectator). Extractors ours / theirs: 23/20 at 5:00, 33/30 at 10:00, 21/52 at 15:00, 7/59 at 20:00 (v1a109,
the same map and sides: 20/22, 26/34, 15 min 20/55, 10/70). Ahead to 10:00, then lost: 80,143 metal of ours, among it
Janus 43 of 43 (10,320), Blitz 85 of 85 (9,350), Construction Vehicles 65 of 65 (8,775), all four Commanders. One advanced
lab of ours stood: T1's, from 22:24 to 23:38, and it made nothing (this page said none ever stood: wrong). 19,775 of the metal has no named killer.

**The fault fixed here is v1a111's** (it was not in v1a112's code). A free spot on an ally's side counted for us only to
the second the ally was forecast to take it (`ally_takes`). v1a111 team 3 at 2:11: `ally=44`, own build done in 146 s, so
`kept=0`, and its builder was turned away 3 s from (2320,1488). All four teams ordered that spot in turn; nobody ever built.

The forecast closed over v1a106-v1a111 (once per team, spot and 30 s; "taken" is another team of ours building there):

| 3,403 readings with `kept=0` | ally built by the time told | within twice it | later | never |
|---|---|---|---|---|
| | 804 (24%) | 333 (10%) | 554 (16%) | 1,712 (50%) |

`kept=0` can have other causes too, so this is not the error of the cap alone. Over all 6,129 readings with an ally time `a`,
the share of spots an ally had built on within 400 s (`a` as a share of the time played):

| `a` / time played | really | cut at `a` said | `s/(a+s)` says |
|---|---|---|---|
| 0.1-0.2 | 0.61 | 1.00 | 0.81 |
| 0.2-0.4 | 0.54 | 0.98 | 0.70 |
| 0.4-0.8 | 0.49 | 0.68 | 0.57 |
| 0.8-2 | 0.43 | 0.40 | 0.44 |

Now each second counts by the odds `a/(a+s)` that the spot is still free (`ally_leaves`, econ.rs), in the builder's job, a
lab's constructor and the opening plan alike. It is still too fearful for the spots nearest an ally, and at 60-150 s it is
further off than the cut was for the groups under 0.4. A spot an ally's builder is really walking to is dropped as before
(`ally_going`). Replayed to 5:00: v1a111 team 3's readings go from worth 0 to 108 s on average; v1a112 team 0's stay near
150-160 s. Two tests, not run on the old code (the function is new). Not run: the whole test set, the gate, perf_check.
The older verdict "the ally cap doesn't keep extractors down" is open again: the next games show which holds.

## 2026-12-25: v1a111 lost at 18:15; four Aircraft Plant openings, bought for a plane that only hits planes

Pinewood Derby V1, four Legion against four Armada BARb hard_aggressive, code 8e4958a ([spectator](docs/spectator/v1a111.md)).
One of our shortest 4v4s.

- **Result:** lost 31,338 metal (plain metal cost), killed 8,563. Commanders died at 10:26 (T1), 15:05 (T0) and 18:10 (T3).
- **Extractors ours/theirs:** 5:00 8/9, 10:00 7/9, 15:00 1/13. We built 10 in the whole game. The spot near (2320,1500) was
  ordered about 22 times and never built: open.
- **Army metal ours/theirs:** 5:00 860/2,841, 10:00 1,810/5,283.
- **All four teams opened with an Aircraft Plant**; ground labs came at 3:56, 4:49, 6:15 and 8:23. Noctua 59 of 59 lost,
  Mosquito 30 of 30. 2 of 108 1v1 winners and none of 12 4v4 winners in `runs/replays.db` opened that way.
- **No advanced lab was ordered.** Allies' wishes counted in 91 of 113 notes, but its value never rose above 0: open.
- **Last fixes seen in play:** no hunt was priced over 100,000 (2,116 in v1a110) and none of our buildings walled ground in or
  shut a door. Raid defence is not shown to be better: 23 of 40 hunted raiders died, for 11 hunters.

**The opening's cause.** The Noctua hits aircraft alone, but its fire was spent on the health of everything they had. At the first
decision it was worth 4,116 against 3,304 for the best bot (Goblin). `useful_share` (army.rs) now counts a kind's fire only up to the health it can hurt.

- **Replayed first decision, before and after** (v1a109, v1a110, v1a111; 11 of 12 teams logged a choice this way or in their
  lab list): Pinewood T0, T1, T2 Aircraft Plant to Bot Lab; Salt Reef T2 Aircraft Plant to Vehicle Plant; the other
  seven unchanged. Pinewood T3 replays as a Bot Lab with both versions, though in the game it opened with an Aircraft Plant:
  the replay doesn't reproduce that one.
- **Still open:** a second term adds about 890 to an Aircraft Plant for sight. Each team counts it alone, though allies share sight,
  and the Aeolus, a transport, passes as the scout. Later Noctuas in a replay to 9:00: T0 9 to 7, T3 9 to 11, so the stream isn't
  shown to be stopped.

**A lab's place in the queue.** The value that ranks a lab under construction for metal charged its cost at the scarce price of
metal, while the other jobs were ranked at 1. An advanced lab worth 59,739 ranked at 1.01-1.27 behind Pounders at 3.40 (v1a110 T0).
`lab_cost` and `lab_face` (jobs/lab.rs) count both sides at 1. The replay of v1a110 T0 to 13:00 is identical before and
after, as it never orders that lab, so only the unit tests support this one.

**Checked:** `useful_share_tests` 2 and `lab_face_tests` 3 passed, comment gate PASS. The tests were not seen failing without
the fixes. **Not run:** the whole test set, the gate, perf_check.

## 2026-12-25: v1a110 lost at 40:02; raiders in our base were left alone at a wrong price

Salt Reef 1.1, four Cortex against four Armada BARb hard_aggressive, code 4a9f7ae. Our longest 4v4 so far (v1a105 35:07).

- **Result:** lost 209,413 metal (plain metal cost), 88,252 of it after 35:00. Commanders died at 18:28 (T3, Stout), 31:14
  (T2) and 37:49 (T1); T0 was last.
- **Extractors ours/theirs, basic and advanced:** 5:00 28/26, 10:00 42/40, **15:00 27/58**, 20:00 25/70, 25:00 21/77,
  29:00 20/80.
- **24 extractors lost from 10:00 to 15:00, 16 of them to Pawns (10) and Rovers (6)**, most inside our own base. One Rover
  (#9956) killed three; stopping it was forecast to save 5 to 20.
- **Advanced extractors:** 29 orders, 16 built (T0 8, T1 7, T2 1, T3 0). In v1a106 to v1a109 one in all.
- **Not shared:** all four teams ordered their own Advanced Vehicle Plant (8:26, 9:39, 11:07, 11:49). T1's stood at 13:25, T2's
  at 16:33, T0's at 18:46, T3's never. T0 ordered first, but `[ANV-PRIO]` ranked it lowest for ten minutes while T0 built 26
  Pounders ([spectator](docs/spectator/v1a110.md)). One advanced constructor reached an ally (13:59).
- **Largest losses:** Pounder 48,840 (222 of 224), Tzar 16,500 (10 of 11), Incisor 12,120 (101 of 101), Solar Collector 9,300
  (62 of 79); 137 builders 25,325, 21 of them dead by 10:00, 12 of those to Falcons.

**Why the raiders were left.** To 29:00, 58,859 hunts were refused as not worth it, 12,714 of them only for the hunters'
time away from the army (`away=`), 2,796 at a price over 100,000. Three faults:

1. A fighter's share of what the army at home holds off was divided by our own metal there: the emptier the base, the dearer
   each fighter. Now over the larger of the two armies, and nothing where there is no body (`body_share`).
2. The walk back to the army read as a billion seconds where the ground gave no way from the meeting point. It is now never
   longer than the walk out, as a unit can come back the way it went (`way_back`). First I took fault 1 for the cause of the
   billions; the replay disproved it (1,221 before, 1,194 after).
3. Fighters that can't hurt the raider were sent after it: an anti-air Valiant "won" against a Rover through an aircraft in
   its pack, and a hunt doing no damage never ends (1,539 prices over 100,000 left after 1 and 2). Now only who can hurt it
   is one of its hunters (`that_hurt`).

| v1a110's four teams replayed to 15:00 | before | 1 fixed | 1 and 2 | all three |
|---|---|---|---|---|
| hunts refused as not worth it | 23,359 | 20,273 | 20,555 | 15,578 |
| of them for the time away alone | 6,425 | 2,967 | 3,371 | 4,565 (up again: hunts refused for more than one reason before) |
| of them priced over 100,000 | 1,221 | 1,194 | 1,539 | 81 |

A replay can't show how such a hunt ends, as the recorded units don't follow the new orders. The next real game does. Still
open: `saved=` is far too low for a raider that goes on to kill (5 to 20 for three extractors), and about 50,000 hunt lines
in 15 minutes, most of them the enemy's main army weighed one unit at a time.

**The advanced lab** (same commit, first seen on v1a109):

- A lab short of energy was struck out before it was weighed; it is now weighed with its energy (`tier_options`). Replayed on
  v1a109 to 15:00, the `labs held: energy` lines went from 12, 7, 11 and 10 to none, but no lab was ordered: its own value was
  below nothing (T2 3:52 v=-10,187).
- That value left the allies out. Each team now tells what advanced constructors from an ally's lab would be worth to it
  (`tell_wish`), and a lab counts those orders as far as its build time has room (`asked_of`); nothing where an ally has or
  builds one. In v1a109's replay T1 asked for 31,493 on 4,400 metal at 2:24, T2 28,901. **Its effect is not measured:** teams
  are replayed apart, so each read no allies (`asked=0`).
- Not checked: the whole test set, the gate, `perf_check`. The three wish tests were not seen failing without the change.

## 2026-12-25: v1a109 lost at 23:48; Tidal Generators were never asked about walls

Angel Crossing 1.5.1, four Armada against four Cortex BARb hard_aggressive, code f13a56b. Spectator's page:
`docs/spectator/v1a109.md`. Metal is plain metal cost. v1a106 (same map and factions, lost at 26:20) in brackets.

- **Result:** lost 85,058 metal, killed 32,259. All four Commanders died (14:51, 22:41, 23:23, 23:42).
- **Extractors ours/theirs:** 5:00 20/22 (22/21), 8:00 32/28 (33/27), 10:00 26/34 (24/32), 15:00 20/55 (23/48), 20:00 10/70
  (13/65). None upgraded by our own order.
- **f13a56b brought almost nothing:** 51 extractors finished to 10:00 (48), and it lost more on the way: 13 builders dead
  on such trips (4), 22 builders lost on all work, 2,905 metal (7, 935). 71 trips were called off (49), 47 of them for
  another extractor (22).
- **Corrected:** I first told the owner 82 of these trips were built. `trip.py` gave one finished extractor to several open
  trips. Its other counts, those of v1a107 and v1a108 below among them, are too high in the same way or unproven.
- **The three largest faults:** fighters sent out one after another (183 Blitzes built, 183 lost, 20,130 metal, 163 of
  them on our half; 35 of 35 Pincers, 7,000); builders (103 lost, 13,665 metal, every one of 59 Construction Vehicles);
  extractors neither held nor replaced (287 orders, 81 built, 79 lost; 76 orders made 13 between 10:00 and 15:00).
- **The shared advanced lab never stood.** First ordered at 15:41 after about 65 holds, mostly "energy short"; begun by
  team 1 at 20:01, at 64% when lost at 23:42. Team 1 finished 6 Pincers and 4 Blitzes meanwhile. Team 2 paid team 0 523
  metal for goods of a lab team 0 never had.
- **Blitzes killed 16 extractors of ours.** The enemy is Cortex; probably our own wrecks brought back. Not proven.
- **Seven buildings walled ground in:** three Tidal Generators of team 3, four extractors.
- **Why the Tidal Generators did:** they took the nearest free stand in the water and never went through the site search,
  so nothing asked about walls. At the order our own wall test already said they shut ground in.
- **Fix** (`water_stand`, `nearest_clear`, site.rs): the nearest free stand that shuts nothing in. v1a109's team 3 replayed
  to 9:35: all three walled orders are gone.
- **Disproved:** that the ground changed after the order, and that a remembered site had missed an ally's new building
  (that fix was replayed, changed no order, and was taken out).
- **Left:** an extractor stands on its fixed spot and is never tested for walls; (3584,3536) and (7936,3168) still are.
- `[ANV-WALL]` now also says whether the quick wall test sees the wall (`quick=`) and when the builder got its job (`given=`).
- **Checked:** `water_stand_tests` (one of the two fails without the fix), the replay, the comment gate. **Not run:** the full
  tests, the gate, `perf_check`, the added time of the wall test on water stands.

## 2026-12-25: v1a108 lost at 19:10; extractor trips are called off on the way

Pinewood Derby, four Legion against four Cortex BARb hard_aggressive, code c76bb1e. Spectator's page:
`docs/spectator/v1a108.md`. Metal is plain metal cost.

- **Result:** lost 31,168 metal, killed 8,934. The shortest of these team games but one (v1a101, 18:54).
- **c76bb1e did not raise the count.** Extractors ours/theirs, v1a107 in brackets: 5:00 6/9 (7/9), 8:00 6/10 (6/10),
  10:00 3/10 (7/10), 15:00 2/14 (4/10). All five outer frames begun were shot.
- **Most trips are called off on the way.** New extractors chosen to 10:00: v1a108 34, of them 7 built, 25 turned to
  something else, 2 builders dead. v1a107 22, 6 built, 16 turned. (Counted with `trip.py`, found
  wrong since: see v1a109.)
- **What calls them off:** 9 of the 25 "walk stopped" under a newly seen foe; of 7 of them read line by line, 5 had
  `frame=0.00` (no frame stands), one a risk on its own, one the enemy's extractor there. The rest: replanned, or not traced.
- **That forecast tells nothing apart** (v1a96-108, 350 trips that ended with a raider able to be there first, 237 built):
  told no frame stands, 72% built (39 trips); told it stands, 60% (257). By the seconds open to a raid: under 15 s 83%,
  15-30 72%, 30-60 68%, 60-120 58%, over 120 8%; about one lost per 130 s. Trips called off
  are not in these figures.
- **Fix** (`raid_comes`, econ.rs): the chance a raid comes in those seconds, at the rate ours are lost in this game, for the
  frame and for the builder's risk, in the builder's job and in the lab's worth of a constructor. Their tower or defender at
  the spot counts as there. Too fearful before for short waits, too hopeful for long ones; it goes both ways.
- **Second fix** (`spots_before`): the time other builders need was worked out at the speed of walking constructors, so a
  team with aircraft alone divided by nothing (`other=15770583040`, T3 2:14) and its Commander took every spot itself.
- **Disproved:** that an ally reckoned to come first keeps the count down. It alone decided 10 refusals here, 7 of them
  really ordered by the ally in time. (The spectator's page counts 42 of 58 refusals to 2:00 with an ally first: those spots
  were refused for other reasons too.)
- **v1a107's shared lab frame crawled, corrected:** its holder was team 0 (told as team 2 before: wrong). It had 1-2
  extractors, 4.0-5.9 metal/s made, a store near nothing, and the forecast of 461 s gave the frame that whole income.
  Meanwhile it finished 7 Pounders, 6 Valiants, 9 converters and more. Allies paid 491 metal of the 580 each ordered
  constructor costs, 14 orders in 17 minutes. Two causes in `team.rs`, the second fixed in 645fc17, the first open: `pay` sends only what stands in the
  store at that moment, about 10 metal, as our own jobs drain it first; and an order taken back and asked again owes its
  whole price anew, so what was paid is forgotten (team 3: 86 paid by 7:13, 580 owed again at 9:09).
  In v1a108 the frame was at 0.12 after 4:19 and shot; allies paid 97 metal and had no order for the coming lab.
- **Checked:** `frame_tests`, `stood_tests`, the comment gate; the new test fails without the fix. **Not run:** the full
  tests, the gate, `perf_check`, a replay. Not yet judged in a game.

## 2026-12-25: why four teams had 4 extractors, and the fix

Owner: "most importantly you ... had 4 extreactors for the entire team the whole game again" / "you will stop nothing with
4 extractors". Measured on the picks of v1a104-107 and the losses of v1a96-107 (all real 4v4s). Judged in v1a108: the count did not
rise (above).

- **From 1:29 to 5:02 four teams finished no extractor** (v1a107), with open spots on their lists at a value of 0 or less;
  Wind Turbines worth about 0 went up instead. The same-map 1v1 winners have 5-6 extractors each at 5:00.
- **The commanders left spots to constructors who did not come.** To 12:00, spots left to another builder / ever gone to:
  v1a104 39/15, v1a105 51/4, v1a106 31/6, v1a107 47/6. That builder was counted by its walk alone, whatever it was doing.
- **The constructors refused them as lost at once.** A spot we don't hold was reckoned taken the second a raider could be
  there. Really one extractor was lost per 1,889 s stood to 5:00, 947 at 5-10, 626 at 10-15, 411 at 15-20 minutes.
- **Fix** (`unheld_secs`, `mex_life`, `other_builder_at`): an unheld spot stands as long as ours have stood per loss in this
  game; under their tower or defenders it still yields nothing, and a spot's own record still caps it. Another builder is
  counted from when its present building is done and the open spots nearer to it are built.
- **The measure as a forecast,** told/real losses over the 12 games: 292/14 to 5:00, 96/89, 57/95, 59/136, 25/52, 17/34.
  Too fearful early, up to 2.3 times too hopeful after 10:00.
- **Corrected:** I had put the refusals down to one Tick 3,292 away. In over half of the refused samples it was the spot
  left to a constructor.
- **Checked:** `stood_tests` (3), two of which fail without the fix; the comment gate. **Not run:** the full tests, the gate,
  `perf_check`, a replay, the question counts (a constructor's spots now ask for defenders once a frame each).

## 2026-12-25: v1a107, four against four on Pinewood Derby, lost at 30:00

Four Cortex against four Armada BARb hard_aggressive, code f75e069. Spectator's page: `docs/spectator/v1a107.md`. Metal is
plain metal cost, no energy converted in.

- **Result:** lost 48,378 metal, killed 22,787. Extractors ours/theirs 7/9 at 5:00, 7/10 at 10:00, 4/10 at 15:00, 5/10 at
  20:00; 36 ordered, 13 built, 13 lost.
- **The shared advanced lab** was ordered at 3:20 and stood at 20:19 (forecast 461 s, about 1,017 s taken; why its frame
  crawled: under v1a108). Allies had ordered and paid before it stood, as f75e069 meant. It died at 23:13 with one
  advanced constructor delivered. No extractor was upgraded.
- **Energy:** holds on the advanced constructor 4 lines, longest 3 s (211 lines, 244 s in v1a106). All `[ANV-EWAIT]` lines:
  563 against 926. An earlier note of mine that they rose compared 563 with the 211 of one lab: wrong.
- **Largest faults** (they overlap): fighters 18,524; four Commanders 10,800; one Leveler in enemy hands 6,750 (the lab, the
  advanced constructor, a Commander), which our hunts judged "no win" 94 times and had nobody free for 84 times.

**Why our armies almost never attack, measured over v1a102, 103, 105, 106.**

- 2,194 army rounds, 26 with an attack weighed to the end. The fight paid in 15; the raid on our base meanwhile stopped 7.
  My guess that this raid is what stops attacks is **disproved**: the rest drop earlier, on the target's guard.
- The least guarded target outweighs the body at home 11 to 58 times (medians). That body is a median of 3 to 7 units: the
  others are on hunts and posts (v1a106, mean units: 5 at home, 22 hunting, 4 on posts).
- **Weighed whole it is no better:** `[ANV-WHOLE]` in v1a102, 105, 106, 107: 1,443 looks, an attack that pays in 5.
- All four teams' bodies summed outweigh that guard in 12 of 58 and 34 of 64 half minutes on Salt Reef (v1a102, v1a105), 1 of
  45 on Angel Crossing (v1a106), 0 of 53 on Pinewood (v1a107). Distance and time to gather are not in these sums.

**Raiders refused because each team weighs alone.** `[ANV-HUNT]` refusals where the raider's company outweighs the team, and
those of them where the allies who weighed the same raider within 10 s would tip it: v1a105 29,461 and 25,585; v1a106 86,138
and 56,955; v1a107 17,067 and 9,266 (343, 392 and 256 raiders). Every look counts, and the allies' walk doesn't: an upper
bound. Next: one team leads a hunt and names the allies' fighters.

## 2026-12-25: allies order and pay before the shared lab stands; the energy decision lets a worthier unit go first

**v1a106, real 4v4, Angel Crossing 1.5.1, 4 Armada against 4 Cortex (BARb hard_aggressive), db0b1d2: LOST at 26:20.** Full
account: [docs/spectator/v1a106.md](docs/spectator/v1a106.md). Metal lost 95,899, killed 29,870. Largest faults (they overlap):
fighters 44,321, buildings 31,723, the 25th minute alone 20,885 (one Commander's blast killed 24 of our own), builders 11,755.
From 10:00 on 166 extractor orders, 23 built, 44 lost. No advanced constructor was ever finished, so the upgrade fix below was
not tested. One wall of 464 squares (an Energy Converter at (1480,2184), 15:00), not explained. One ally sat on a full metal
store for minutes beside two with none. 810 frames over 33 ms against 415 in v1a103; how much of that is the quick build is not
measured.

**Why the shared lab gave nothing, two causes, both changed:**

- **It had no order when it stood.** T3's Advanced Vehicle Plant was idle 16 frames after it stood and began a jammer worth less
  than nothing; the first ally asked 42 frames after it stood and waited 68 s behind it. Now an ally asks as soon as it is told
  of a coming lab, the lab takes the order when it stands (`taken`, `Order.lab` 0), and builds it at what it is worth to the
  ally. The price is sent from the order on, not from the first piece built (`buy`, `price_left`, `pay`). Owner: "they can send
  metal to each other" / "that's the usual practice". A lab that passes the order over, or is lost, gets no more.
- **The energy decision refused it.** T2's plant had its Advanced Construction Vehicle refused 211 times in 4 minutes, 67-400
  energy short, beside a Janus and a jammer worth less, with up to 3,316 metal in store. Now a short unit is asked again with the
  energy of the running work worth less, which goes on low for it; only what that work still has to draw counts (`e_unit`,
  `gives_way`).

Checked: the three new tests fail without the changes and pass with them; the comment gate passes. Not checked: the full tests,
`gate.py`, any replay. The next real game judges it.

**Found, not fixed: an attack's forecast is closed against too many kills.** `did_of` sums what the attacking *kinds* killed
anywhere on the map while the attack lasted; the losses are those of the units sent only. So attacks read better than they were.
The same sums, metal with energy converted into it, were called plain "metal" in chat until 2faaacc took the figures out (owner,
2026-12-25: "when you were chatting metal cost in the past, your calculations were wrong").

## 2026-12-25: fast prototyping, extractor upgrades keep their build power, fewer walled-in buildings

**How we work changed.** Owner: "Aren't you spending too much time on tests or on compilation?" / "I need fast prototyping."
/ "Make it as fast as possible. And we only do the proper release for the GitHub release." To 17:17 that day: tests 6.1 h,
replays and practice games 4.4 h, installs and their checks 1.1 h, real games 1.6 h. One offline replay took about 4.5 min,
3 min 23 s of it compiling. The new `quick` profile (core-rs/Cargo.toml, 12 cores) runs all 347 tests in 110 s from nothing
and in 19 s after a one-file edit (that edit was only a comment). The installed DLL and the replay in `e2e.py` are built
with it too. Not measured yet: how much slower the AI's own frames are in the quick build.

**v1a105, real 4v4, Salt Reef 1.1, 4 Legion against 4 Armada (BARb hard_aggressive), b0624ce: LOST at 35:07.** Full account:
[docs/spectator/v1a105.md](docs/spectator/v1a105.md). Metal lost 160,650, killed 53,667. Largest faults: the army (93,201;
198 of 199 Satyrs), builders 29,305, buildings 27,344; between 10:00 and 20:00 86 extractor orders, 15 built, 28 lost;
9 advanced extractors against 56 at 33:00; our own Commanders' blasts 11,534; one ally on a full store from 23:00 to 33:00
while another had no metal.

**Extractor upgrades crawled because their builders were left on low priority** (v1a105 14:25: 145 s on low against a
forecast of 78 s for the whole job; 17:32: 218 s against 81 s). Jobs not begun counted their full draw, jobs already on high
kept the budget though worth a third as much, and a dear job was passed over for cheaper, worse ones. Now only begun work
is ranked, the least worthy on high give way where that makes the room, and it is decided again when a frame is begun
(`Brain::priorities`, `high_low`, `prio_due`). Offline replay of v1a105, old to new: high draw held by jobs that never moved
31% to 46% on one team (of a far smaller draw, 3,876 to 279) and 40% to 15% on another; half the draw held by worse jobs to
none. Not explained: that first team's lines show no upgrade at all any more. The next real game judges it.

**Walled-in buildings: four causes, fixed** (27 `[ANV-WALL]` and one `[ANV-DOOR]` over v1a96-v1a105, pockets of 1 to 260
squares): a planned neighbour excused a building; two bodies with cut corners close a nook; two walls that both end at the
land close a ring far off; the units of a lab only planned were not counted (`may_wall`, `joins_by_land`, `Brain::shuts`,
`walkers`). Practice 4v4s to 20:00, one each: Salt Reef 1 to 0 and doors 1 to 0, Pinewood 3 to 1 and doors 0 to 1. Those two
left (a Tidal Generator at (2120,2488), an Advanced Vehicle Plant's door at (984,1475)) are not explained yet.

**The opening where spots are few (v1a104, first lab 3:04): two trials, neither a cure**: `ANV_X=1` made another team lose its
labs, `ANV_X=2` still built none early.

**Transports** (owner: "Because all players do it"): the code has none. In 1v1s 32 of 109 games used them, first at 10.4 min
(median), for Construction Turrets, advanced constructors, Sumos and the Commander. 12 public 4v4 replays were downloaded
(`runs/replays_team4/`); 2 of the library's 21 4v4s are loaded, the rest wait until no game plays.

Not run on this version: the gate, `perf_check`, mutation proofs. The full test set passes.

## 2026-12-25: v1a104 lost, and hunts forecast who is really beside the raider

**v1a104, real 4v4, Pinewood Derby, 4 Armada against 4 Cortex (BARb hard_aggressive), 4dd402c: LOST at 20:31** (v1a98,
the same sides: 27:05; one game each). Full account: [docs/spectator/v1a104.md](docs/spectator/v1a104.md).

| at | extractors, ours / theirs | army metal | metal/s |
|---|---|---|---|
| 5:00 | 7 / 9 | 781 / 2,278 | 22 / 26 |
| 10:00 | 5 / 10 | 1,950 / 5,420 | 19 / 32 |
| 15:00 | 4 / 10 | 1,732 / 8,462 | 17 / 36 |
| 20:00 | 0 / 15 | 42 / 11,617 | 4 / 51 |

- **The opening lost it.** There are two or three metal spots a team here. Of the first five minutes' metal, team 0 put 635
  into energy, 590 into its plant, 300 into builders and 276 into fighters; team 2 1,150 into two labs and 480 into
  builders, and had no army at 5:00. Team 1's Vehicle Plant stood at 0:33, team 0's at 3:04, from the same stores: team 0
  built three Solar Collectors, two Wind Turbines, a radar and a Tidal Generator 58 s away first, and threw away 10,040
  energy before 3:00. Being worked on.
- The other large faults: four Commanders (10,800 metal), each logged as staying with seconds to live; 36 builders (7,165);
  three Vehicle Plants never ordered again, while team 3's Commander stood with `no work` and 651-991 of 1,000 metal from
  17:00 to 20:24; teams 0 and 3 fell while team 2 kept 12 units on its own extractors.
- **Hunts did not lose it**, as I first thought: 246 fights sent were forecast to lose 35,963 metal and kill 39,826; they
  lost 5,950 and killed 32,059 (`fight_close.py`). The forecast of what a hunt meets is far too fearful, in this game too.

**Fixed: a hunt no longer expects every foe that could come** (`in_pack`). A foe is in the fight when its reach and our
hunters' overlap where the raider is or will be met; one whose place is less sure than that counts for the share of its
possible places that are. A new foe calls a running hunt off only when it is that near, where before it had only to be able
to get there. Measured on v1a102 and v1a103, metal really beside the raider 10, 30 and 50 s later against the forecast: the
new count is right within half to twice in 65-83% of cases and sums to 0.98-1.06 of the truth; the old, 41-84% and
1.09-2.33.

| replayed, same record | hunts sent | `no win` | `not worth it` |
|---|---|---|---|
| v1a102 team 1, to 15:00 | 43 to 156 | 9,112 to 4,194 | 690 to 4,272 |
| v1a103 team 0, to 16:00 | 21 to 194 | 7,598 to 4,749 | 0 to 421 |
| v1a103 team 1, to 16:00 | 25 to 160 | 8,058 to 4,916 | 1 to 497 |

These are replayed decisions, made without the change to calling hunts off; not results. Tests: a far army is not in a lone
raider's fight, a raider's company is, and a running hunt stands when the newcomer is far; each was seen failing on a
mutated copy. To watch in the next game: the metal hunts lose, since the hk practice games lost more when they hunted more.

## 2026-12-25: v1a103 lost, and why raiders are left to eat our extractors

**v1a103, real 4v4, Angel Crossing 1.5.1, 4 Cortex against 4 Legion (BARb hard_aggressive), f9ea145: LOST at 29:07**
(v1a100 on this map: 20:31, other factions; one game each, no verdict). Full account:
[docs/spectator/v1a103.md](docs/spectator/v1a103.md).

| at | extractors, ours / theirs | advanced ones | army metal | metal/s |
|---|---|---|---|---|
| 5:00 | 18 / 25 | 0 / 0 | 1,984 / 2,570 | 64 / 58 |
| 10:00 | 26 / 33 | 0 / 0 | 8,568 / 9,225 | 51 / 77 |
| 15:00 | 15 / 44 | 0 / 0 | 9,181 / 18,978 | 29 / 105 |
| 20:00 | 12 / 52 | 1 / 6 | 11,741 / 26,433 | 31 / 172 |
| 25:00 | 7 / 42 | 1 / 23 | 7,193 / 40,975 | 23 / 298 |

- Even on army at 10:00. From 10:00 to 14:00 our extractors fell from 26 to 15, largely to single raiders. From 8:00 to
  16:00 hunts were refused 23,196 times as `no win`. Goblin #21434 was refused 242 times, took six extractors and was
  never killed. 59 raiders were refused with no other near; 20 of them then destroyed 41 of our things (2,792 metal).
- 83,433 metal lost. Largest faults, overlapping: T3's fall from 21:00 (about 38,000, with 8,041 of 8,050 metal unspent at
  25:00, why is not traced); Pounders, 65 of 65 lost (14,300); constructors, all 65 lost (12,340).
- Three teams began advanced labs of their own; no ally got an advanced constructor. Two advanced extractors, both lost.
- Builders helped the first advanced labs (T0's took 320 s against 293 forecast, T3's 210 against 108). Not shown that
  the helpers made them faster.

**Fixed: the search for how many hunters to send** (`fewest_that_win`). It asked all of them first and gave up when that
lost, though the nearest few could win before the raider's friends came. Now it asks all, half, a quarter and so on. The
tests fail on the old search, and hold that a pack too strong at any size is still left. Same record replayed (v1a102, team
1, to 15:00): hunts sent 17 to 43, `no win` 9,512 to 9,112. Those are replayed decisions, not results. Engine questions to
16:00 of v1a103: team 0 about the same; team 1 up by some 5,300, about 350 a minute, as more units are given orders. Our own look-ups were
not compared past the first minute, and both versions fail the asking gate there.

**Found (fixed since, see above): a hunt expects every foe that could come.** The remaining refusals count every armed foe that could
reach the meeting in the 30-80 s until the hunters are there: 5,000-9,000 of strength for the one Goblin (335). Scored from
the logs of v1a102 and v1a103 (the places of the raiders listed each 10 s stand for their army; those no longer listed
later are left out, so this is a sample):

| who is beside the raider 40 s later, by | right within half to twice | too few | too many |
|---|---|---|---|
| everyone who could come (as now) | 40% / 49% | 0% / 0% | 59% / 50% |
| those beside it now | 75% / 72% | 7% / 12% | 16% / 14% |
| the course each holds now | 46% / 41% | 50% / 56% | 3% / 1% |
| beside it now, or by its course | 75% / 72% | 6% / 12% | 17% / 15% |

It is the same at 20 and 60 s. An earlier trial in this direction (hk, in `hunt`'s comment) counted only what comes
while the fight lasts, and lost more: so what stands at the meeting is to be counted as well as what goes with the raider.

**The check after an install judged the wrong code.** `e2e.py` built its replay from the main folder, which I was already
editing: f9ea145 was told as 9 of 10. Built from its own commit the replay matches line for line (2,343 of 2,343). It now
takes `--core` and refuses to judge with edited code (tested).

## 2026-12-25: helpers for a team's first advanced lab (committed, not yet played), and v1a102 lost

**v1a102, real 4v4, Salt Reef 1.1, 4 Armada against 4 Cortex (BARb hard_aggressive), d488053: LOST at 30:43.** Full
account: [docs/spectator/v1a102.md](docs/spectator/v1a102.md).

| Salt Reef 4v4 | extractors at 5:00, ours / theirs | army at 5:00 | metal/s at 5:00 | length |
|---|---|---|---|---|
| v1a96 | 19 / 25 | 1,163 / 2,873 | 38 / 58 | 28:35 |
| v1a99 | 20 / 28 | 1,010 / 3,332 | 49 / 65 | about 29:43 |
| v1a102 | 29 / 26 | 2,274 / 1,969 | 47 / 60 | 30:43 |

- The metal spots shared out in turn (d488053) worked at the opening: the first game with more extractors than theirs at
  5:00 (39 against 30 at 8:00). One game each, different factions: no verdict.
- From 10:00 to 14:00 ours stayed at 36-38 while theirs went from 38 to 59 (64 at 15:00). 97 extractor orders were given
  from 10:00 to 15:00 and 11 built. Traced (each order to the builder's next log line of note): 49 ended when the builder
  was sent elsewhere, about 32-41 s in. In the seven of those read in full, five were called off on the way by a foe come near
  (`[ANV-WALK] ... under a new foe`), one frame was killed, one waited 1,259 frames idle. **So it is the way there that
  isn't held, not the orders that are missing.** Not fixed: raiders on the outer spots are to be cleared first.
- Raiders near our spots were refused, not overlooked: 27,602 `no win` in those five minutes, 19,691 of them for 111 Grunts
  (Grunts killed 34 of the 66 basic extractors lost). 61% of those refusals were for a Grunt with nine or more others within
  600, and each team weighed it with its own 22-40 free fighters, never the four teams' together. (Read then as missing
  teamwork. Only part of it: the search and the forecast below refuse them first.)
- Largest faults by metal lost, overlapping (spectator): bases fallen one at a time 48.6k; light fighters 28.0k (183 of 183
  Blitzes, 145 of 145 Pawns); energy buildings 18.4k; aircraft 15.0k; constructors 14.4k.
- The shared advanced lab gave one advanced constructor to an ally in the game (18:04, 166 s against 20 s forecast); the
  other allies built their own labs at 18:20, 18:52 and 24:56. Five advanced extractors of ours; theirs had 33 at 30:00.

**Helpers for the first advanced lab.** The side's split gives a building to one builder, and another went to a lab's frame
only when none of its own jobs paid. v1a102's was forecast with 630 of build power (`bp=630`); the seconds of it were 254,
and one Construction Bot (80) did most of it in 347, 8:26-14:13.

- **Now** (`assist_lab`, `sooner` in `jobs/nano.rs`): a builder weighs the frame of our first lab of a tier above beside its
  next job. Worth: what the lab's own builder was given it for, a second of the horizon, times the seconds this builder
  brings it sooner, less the danger; set against the seconds its own job waits. The metal limits it: a frame that takes
  all we earn is brought no sooner by one builder more.
- **Corrected:** I had said the lab was ordered at 6:56 and stood nearly alone for seven minutes. At 6:56 it was planned
  behind an extractor's upgrade; its builder set out at 8:26.
- **Tests** (`sooner_tests`): v1a102's frame gains over a minute from a second bot; the opposites, a lab taking all our metal
  and a builder arriving too late, gain nothing. Three broken versions, each caught by one of them.
- **Gate `slowlab`:** a team's first advanced lab not done by twice its forecast. It fires on v1a96, 97, 98, 99 and 100, and
  passes v1a101 (over before the time was up) and v1a102.
- **Not covered:** the metal a helped lab takes from other jobs is priced by its share only; labs of allies are not helped;
  the old way to a frame when no job pays stays beside it.

## 2026-12-25: a plane shot down has a killer again (committed, not yet played)

- **Found (v1a101, Pinewood Derby 4v4, Legion v Armada):** 111 of our aircraft were lost with no killer named (`by=-`), so
  what kills them never reached `did`, and the labs went on buying them: 69 Noctuas and 19 Mosquitos, all lost.
- **Cause, from the engine's source:** a plane shot down is first set falling and takes no more damage. On the ground it is
  destroyed with no attacker and the cause -8 (`DAMAGE_AIRCRAFT_CRASHED`; HoverAirMoveType.cpp, StrafeAirMoveType.cpp). We
  threw that cause away. The fall takes 118 frames (median, 257 at most); our list of hits is kept for 30.
- **Now** (`killer_of`, world.rs): each unit keeps who hit it last, and a death by crashing is that one's. In v1a101 109 of the
  111 had one, mostly Crossbow (at least 42) and Whistler (at least 16). Any other death without an attacker still names nobody.
- **Not covered:** a shooter that died before the plane came down is no longer known, so that one still reads `by=-`.
  Practice games send no cause, and old recordings hold none.
- **Tests:** `killer_tests` (3). Each of three breakages fails one: as before, blaming every death, the cause not read. 334 pass.

## 2026-12-25: allied teams share the metal spots out; joined armies tried and set aside

Owner: "i said that 4 teammates only built 3 of them on 20 minutes..." / "cooperate".

**The spots.**

- **Found (v1a101):** a spot nearer an ally's start than ours was the ally's, for the share `k/(n+1)` of the time played. At
  0:00 no time is played, so it was worth nothing to us. Team 2 started 434 from team 3, nearer to none of the three spots of
  their corner: it opened with an Aircraft Plant and never built an extractor.
- **Now** (`ally_shares`): the free spots fall to the teams in turn. The team holding fewest is next and takes the one nearest
  its start; extractors standing count for the team that owns them. An ally still loses a spot it leaves for long.
- **The other side, tested:** starts well apart keep their own spots.
- **Not covered:** a spot that team's builders can't reach still falls to it. A team that has lost its extractors is next
  again, so a spot beside our base can fall to a far ally until the time played makes it ours.
- **New gate `nomex`:** a team without an extractor a minute after an ally held two. It fires on v1a101 (2:00) and on none of
  v1a96 to v1a100.

- **Checked:** the four faults put into it on purpose were each caught by its tests. Not played yet, in memory or real.

**The armies: tried, not in the code.** Kept as `runs/kept/joint_armies/joint.patch`.

- **Found, and still open:** each team weighs a raider with its own fighters only. Raiders refused for "no win", and those of
  them refused by two or more of our teams within 10 s: v1a98 274 and 215, v1a99 609 and 524, v1a100 271 and 220. In v1a99 at
  13:38 the four teams had 73, 48, 35 and 47 fighters free.
- **Tried:** a raider our own fighters can't beat was weighed again with those the allies have free. Ours were promised to it
  and set out only when every ally's fighter counted on was promised too.
- **It didn't act.** Practice 4v4 on Angel Crossing (`runs/sim/joint_ac`, seed 1, 20 minutes): 128 raiders weighed, 550 asks,
  15 goes, and no raider that two teams set out for.
- **The likely reason,** read from the logs of two raiders: every team weighed the fight for itself and took the fewest fighters
  that win by a hair (#2309: 1,729 against 1,688). A look later the raider had moved and the others found "no win".
- **The game ended worse** than the version before (`lab1c_ac`) at 20:00: income 43.8 against 131.3, metal lost 51,183 against
  42,503, killed 21,903 against 22,412. That version also lacked the pace fix, and one game each decides nothing.
- **Next design:** one team makes the plan and names the fighters, and the others send those named, as the chain of command
  has it inside one team.


## 2026-12-25: v1a101, four against four on Pinewood Derby, lost at 18:54

Four Legion against four Armada BARb hard_aggressive, code 5606b5e. The quickest 4v4 loss so far. Spectator's page:
[v1a101.md](docs/spectator/v1a101.md).

- **Too little metal:** 11 extractors by four teams in the whole game, all lost; team 2 had none (above). From 4:00 the metal
  stores stood near empty at 3 to 10 metal a second a team, with the energy stores full.
- **No advanced constructor was made,** so the pace fix was not tested. Three Advanced Aircraft Plant frames were lost.
- **One army at a time:** team 1 lost 20 Satyrs from 12:56 to 13:41 while the other three stayed home. All four together were
  worth 4,084 against 8,085, so joining might not have won it.
- **Lost for nothing seen:** all 69 Noctuas, 45 Satyrs, 19 Mosquitos and 7 Decurions died. 17 Construction Aircraft were lost
  with no attacker named; what killed them is open.


## 2026-12-25: an extractor is timed at the pace our own switch gives it

Owner: "dont forget to invest heavily into metal extractor upgrades first (build math around it if needed)" / "keep in mind
the incredible importance of advance metal extractors". No 4v4 has built one yet.

- **Found (v1a99, v1a100):** an upgrade was forecast as one more sharer of the income, though the switch (`Brain::priorities`)
  runs the jobs worth most per metal first. In v1a99 it was timed at about 343 s where the builder needs 122 s, and no lab bought
  an advanced constructor. In v1a100 the first one built (15:45) had its upgrades timed at 213 to 249 s.
- **Not enough by itself:** `first_secs` counted every running job before it. Over 87 `[ANV-PRIO]` lines of v1a99 (14:26 to
  18:20) an upgrade fits beside all of them 12 times, and in the income alone all 87 times. So its rank must decide.
- **Now:** `first_over` finds the worth per metal it must beat, `runs_first` compares its own. It then gets full pace, else the
  shared one. Read by a constructor's value in our labs, an ally's order for one, and the builder's next extractor.
- **The other side:** a job worth less than the running ones, or one the budget can't pay alone, still shares.
- **Left out:** a job on high keeps its place to the end of its work, so ours can wait that long. The builder's own choice
  ranks by the metal it is kept for over its cost, its risk left out. Energy jobs in a constructor's value still share.
- **Checked:** 329 tests. `first_secs_tests` fails with the rank ignored, as before the fix. No game or practice game has
  been played on it at the time of writing.

## 2026-12-25: v1a100, four against four on Angel Crossing, lost at 20:31

Four Cortex against four BARb hard_aggressive Armada, 076875c ([page](docs/spectator/v1a100.md)).

- **One shared advanced lab** (T2, 14:32) where v1a99 built five; T0 also began its own, lost as a frame at 17:07. It made two
  Advanced Construction Vehicles: T2's (15:45, dead 17:09) and T0's (asked 14:36, given 17:25, nine seconds after T0's
  Commander died). No upgrade was begun: at home a raider stood 3 s away (kept 0 s), so it was sent to far spots worth 0, a
  new one each time (15:46 to 16:29).
- **Extractors** 18 v 24 at 5:00, 23 v 37 at 10:00, 15 v 54 at 15:00, 4 v 75 at 20:00. 42 of 44 built were lost. Of some 120
  orders from 4:00 to 13:00 about half went on to the next extractor: raids and dead builders cost them, not changes of mind.
- **Metal lost by killer** (58,003): Gunslingers 6,491, Banshees 6,040, Centurions 5,800. Banshees took 3,433 of the 8,821
  lost from 5:00 to 10:00, T3's Commander with it (9:20). T0 made 18 Valiants, all lost; T1 and T3 had next to no anti-air.
- **One army at a time**, as in v1a99: T3 fell from 7:22, T1's Commander 14:37, T0's 17:16, T2's 20:24. One raider was answered
  for an ally all game; T2 held 5,500 to 6,800 of army while T1 and T0 fell. This is the next work.
- **Tools:** the harness's killed and lost counters freeze at the first Commander's death (9:20), and `/api/flags` calls that
  the end. Still open. The interface no longer runs out of memory. New: `tools/mex_fate.py`.

## 2026-12-25: allies order advanced constructors from one shared advanced lab

Owner: "learn to share t2 lab and share advanced constructors, cooperate". Every 4v4 until now had three to five advanced labs
of ours, none shared (v1a99: five, 14,100 metal).

**The decision.** A team that weighs an advanced lab now weighs, beside its own, the constructors an ally's lab could make for
it. It orders one there when that is worth more, the lab's holder takes the order only where it is worth more for its cost
than the lab's own best pick, the constructor is handed over when finished, and the buyer pays its cost out of what its own
jobs don't need. How: [decision-chain.md](docs/wiki/decision-chain.md).

**Two faults and two holes found in the first practice game, all closed:** the practice world ran one frame behind
the AIs and dropped what an ally had just told (practice only; `told_by`); an order the lab had begun was weighed again and
given up; one whose half-built constructor died was waited for forever; one finished between two looks was never paid (this last has no
test of its own).
All 8 new tests fail with their rule broken (one run, 320 passed, 8 failed); 328 pass as written.

**Practice, 20 minutes, Angel Crossing, tape v1a97, seed 1** (one seed: a hint, not a verdict):

| at 20:00, our four teams together | before (10a8287) | first try | as committed |
|---|---|---|---|
| metal income a second | 110.8 | 88.4 | 131.3 |
| army, metal | 19,875 | 10,665 | 22,195 |
| metal killed | 28,196 | 20,027 | 22,412 |
| metal lost | 44,314 | 50,037 | 42,503 |
| ordered from an ally's lab, delivered | - | 4, 2 | 4, 4 (after 13 to 93 s) |

**Not solved:**
- Still no Advanced Metal Extractor in any of the three. That is the next work.
- Team 0 ordered a spy bot (125 metal, 8,500 energy) as a reclaimer: energy was being thrown away, so it cost nearly nothing.
- Team 2 built its own Advanced Aircraft Plant at 14:35 though team 1 had begun one by 11:00.
- Two allies may order at one lab in the same round; the wait told doesn't count other allies' orders not begun yet; aircraft,
  transports and basic constructors aren't shared yet.

**Tools:**
- `tools/team_logs.py`: a practice game writes each team's log to its own file, and the three closing tools read only team 0's.
- `tools/lab_close.py` (each order: asked, waited, delivered) and the gate `loner`.
- The gate `duplab` counts each allied team alone: v1a99's four Aircraft Plants read as one team's second at 0:57.
- **Real games ran with BAR's whole interface loaded.** The list of widgets to switch off was read only beside the script, and
  the second checkout our games are played from has none. All 247 loaded, and the chat widget kept our 250,000 log lines until
  LuaUI was full (v1a99, 27:16). The list is read beside the game's own record too now, and a game that finds none says so.
- The HUNG note names what the game was stuck in, no longer always the AI (`hung_in`).

## 2026-12-25: v1a99, four against four on Salt Reef, lost at about 29:43

Four Legion against four BARb hard_aggressive Cortex, 10a8287 ([page](docs/spectator/v1a99.md)). The end is read from the
Commanders' deaths (T3 27:13, T0 27:14, T1 28:27, T2 about 29:43): the harness wrote no result, because the interface's Lua
memory reached its 1,536 MB at 27:16. The run's HUNG note blames our AI's update; the log shows it still playing. The cause
is found and closed (the entry above).

To 27:00 we lost 66,496 metal and killed 32,004. Income was level at 10:00 (91 against 97 metal/s), 83 against 199 at 20:00.
Extractors 40 against 42 at 10:00, 18 against 73 at 20:00, none of ours ever advanced. Faults by metal lost:

1. **The armies fought one at a time.** Team 1's base fell from 20:14 to 20:42, 11,752 metal, while its three allies held
   14,600 of army. At 19:49 all four judged the same kind of raider, three of them the same Thug, "no win", each with its own
   45 to 61 fighters. That they never add up their forces is the spectator's inference and fits the hunt's code, which
   weighs only `free`, our own fighters. Next to be worked on.
2. **Thugs killed at least 29,251 metal of ours, and we killed 48 of them.** 182 of 182 Satyrs died (10,920 metal).
3. **Five advanced labs, 14,100 metal, none shared**, no advanced constructor and no upgraded extractor. Noctuas and
   Mosquitos, 12,490 metal, all lost.
4. Team 3 blocked its own Vehicle Plant at 10:33. Team 1 asked 75,294 questions in its first minute. Both open.

Help between allies went against 61 raiders, 42 of them died, and only three were sent after 15:23.

Gates changed by it:

- `deserted` missed team 1's fall, because one unit sent at 20:46, after the base was gone, counted as help. Help now counts
  only when it was sent before the middle one of that minute's losses had fallen. It fires three times on v1a99 now (21:00,
  26:00, 27:00) and still not on v1a96. Test: `test_help_sent_after_the_fall_is_no_help`.
- `loner` is new: a team began its own advanced lab after an ally had begun one, and never asked an ally for a constructor.
- Open: `duplab` reads our four teams as one and told a second lab that was another team's.

## 2026-12-25: allies help a falling ally and don't walk to the same metal spot

Owner: "fix the game between runs" / "cooperate". Both are answers to v1a98 (below).

- **Raiders at an ally's base are hunted as ours are.** The hunt counted only our own buildings as ground we hold, so a raider
  in an ally's base was nobody's work. Now an ally's buildings count. The first team to go tells the others, and they leave
  that raider to it. Asked from the log: v1a96, v1a97 and v1a98 sent help to an ally **0 times**.
- **A metal spot belongs to the team whose builder set out first.** Allies saw each other's extractors only once begun. Now
  each builder's trip is told, with the time it was forecast to be done by; after that the spot is free again.
- **An order without an answer wakes the round, once.** Team 0's Commander stood 66 s on a spot team 3 had taken: its idle
  waited for the order's answer, the answer is read only in a round, and nothing started one until an enemy scout came by.
  Now the first update after the slowest order's delay starts it.
- **Tests:** 320 Rust tests; the three new ones each fail with their fix broken. They ask the rules; that the hunt and the
  extractor list read them is shown by a game, not by a test. New gate `deserted` and closing tool `help_close.py`: it tells
  v1a98 (17:00) and v1a97 (14:00), and passes v1a96, whose team fell slower than half its base a minute. The gate `unshared`
  is stricter: a store is full when it has no room until the next decision round, no longer the next second.
- **The start-up check (e2e) failed on the version before**, 77475d4: a replayed game parted at line 490. What our allies
  need was read outside the world read, so the replay didn't know it. Now read inside.
- **Practice game** (help1_ac, Angel Crossing 4v4, 20 minutes, seed 1): team 0 sent 28 hunts to allies' bases, 23 of the 30
  raiders hunted died, the middle one after 91 s; two builders turned to another job when an ally took their spot. Team 3's base fell all the same.
- **The Pinewood practice game stopped at f=150**: BARb asks what an ally has in store before it shares, and the practice
  world had no answer. It now answers as the engine does (-1 for a team that is no ally). Not replayed yet.
- **Juno, looked at and not changed.** Owner: "simpleDefenderAI uses juno, you can check its code for inspiration". It
  (`ai_simpleai.lua`) picks one at random among all turrets and fires with a plain attack order at the ground under the
  nearest enemy in range, the order we also send since 2026-12-24. Ours builds none: in v1a96-98 a shot is priced at 407
  and the best target at 26 to 367. The price counts energy in full while we throw energy away.
- **Not known yet:** whether help comes in time, and whether it costs the helper its own base.

## 2026-12-25: v1a98, four against four on Pinewood Derby, lost at 27:05

Four Armada against four BARb hard_aggressive Cortex, 77475d4 ([page](docs/spectator/v1a98.md)). Income was level from 6:00
to 12:00, our army two thirds of theirs. Faults by metal lost:

1. **Bases fought alone, 8,100 metal of Commanders and the game.** Team 1 fell at 16:01-17:48, three allies 7-20 s away with
   about 6,000 metal of army. It called 57 times for help, to nobody. Fixed above.
2. **Builders, about 4,325:** 32 lost.
3. **Kinds bought again after dying without killing:** Blitz 37 of 37 (4,070), Banshee 29 of 29 (3,915, 12 of them in 24 s
   over team 1's fallen base), Mace 30 of 30 (3,900). Open.
4. **Team 0's opening:** one extractor and no lab until 8:00, about 1,000 metal idle from 1:52. The Commander's 66 s are fixed
   above. Open: the first lab was planned behind a far tidal generator, and it gave 982 metal away at 4:06 with no lab yet.
5. **No advanced extractor in any team, one advanced lab at 20:55.** 15 extractors built, 15 lost, 5 of them to Grunts. The
   shared advanced lab is the next step.

Sharing: 5,354 metal in 23 gifts, 3 metal thrown away; 3,191 of it only after team 1's Commander was dead.

## 2026-12-25: allied teams send each other metal and energy

Owner: "learn to share t2 lab and share advanced constructors, cooperate" / "fix the game between runs". First step of it.

- **What it decides** (`brain/team.rs`): after each economy round a team tells its allies what its jobs lack and what one
  more metal or energy is worth to it. What its own forecast never touches goes to the ally who gets the most from it, if
  that is more than it is worth to us. A team saving for a planned job keeps its metal; builders without a plan mean the
  forecast doesn't know their next job, so then only what would be thrown away is sent.
- **Why:** in v1a97 team 2 stood at 0-9 metal at 13:00, 14:00 and 15:00 beside team 3 with a full store.
- **Tested:** 316 Rust tests; two of the three new ones fail with the rule broken. New gate `unshared` and closing tool
  `share_close.py`, which tells v1a97 (13:00-15:00) and passes v1a96, where all four teams were poor.
- **Practice game** (Angel Crossing, 4v4, 20 minutes, seed 1): team 0 sent 219 metal in 20 gifts and 2,199 energy in 9.
  All four teams were short of metal, so little moved. 10 of the 20 metal gifts were regretted (the giver had none a minute
  later): the forecast doesn't hold jobs not yet thought of. One game: it shows that it acts, not that it wins.
- **Not seen yet:** practice games write only team 0's log lines, so what teams 1-3 sent isn't told there. A real game
  tells all four. Our energy is thrown away in all four teams at once (28,000-42,000 each by 20:00): too much energy built
  for the metal we have, which sharing can't mend.
- **Also in this version, a small correction:** an extractor's build time is forecast from what the builders ahead of it
  leave over (`Brain::first_secs`), not from an equal share. Median error 159 to 153 s in v1a90 and 33 to 19 s in v1a91,
  no case worse. It isn't the cure for our few extractors.

## 2026-12-25: v1a97, four against four on Angel Crossing, lost at 23:37

Our four Legion teams against four BARb hard_aggressive (Armada), code dbe967a. Spectator: `docs/spectator/v1a97.md`.
Level at 10:00 (36 extractors to 34), 11 to 68 at 20:00. Faults by metal lost, of 63,026 in units (39% no named killer):

1. Our bases fought alone, one after another: 27,590, four Commanders in it. All 49 calls for help went to nobody.
2. Satyrs: 191 of 196 lost, 11,460, still made at 23:11 against Bulls and Fatboys.
3. Crocodiles killed at least 10,963 of ours, two Commanders among it.
4. Builders: 92 lost, about 10,600.
5. One Tyrannus, 5,600 metal, sent alone and dead in 90 seconds.
6. Noctuas: 126 of 126 lost, 5,040.
7. Metal thrown away: 4,638, while team 2 had none.
8. Team 2's Advanced Bot Lab left at 72% and decayed: about 2,000.

34 of our 42 extractors were destroyed, none was upgraded. The change that opens allies' spots acted: 96 of 144 extractor
orders were nearer an ally's start than our own.

## 2026-12-25: bombers learn from each run

- **Asked** (owner): "you should have some feedback mechanism about bombing - and adjust unit composition and size as needed
  if you choose to continue.. you cannot keep sending 3 bombers against aa the whole game".
- **The fault:** v1a96 (4v4, lost) flew 7 runs, 6 of one bomber, and lost 7 of 8 bombers against 151 metal forecast; v1a95
  lost 6 of 7. Every run was priced on the guns known, and a loss changed nothing in the next forecast.
- **The change** (`brain/bomb.rs`): a run's losses beyond the known guns raise the next forecasts; the size, the target and
  the lab's bombers follow from that. How it works: [army.md](docs/wiki/army.md) (*Bomber runs*).
- **On v1a96's recording** (team 1, to 28:00): 4 runs before, 1 after. The first lone bomber took 584 damage from guns not
  known (20.7 a second), and the run that died next was not sent. The replay drifts from the game after a different order,
  so this shows the mechanism, not a better result.
- **Tests:** 5 in Rust and 3 for the tools, the Rust ones each seen failing with its part broken.
- **The closing tool** `bomb_close.py` crashed on every real game (it wanted `truth.txt`); it now closes them. **New gate**
  `bombed`: two or more runs that together lost more metal than they took.
- **Not done:** escorts; one book per place; sharing it between allied Anarvās. Not yet played in a real game.

## 2026-12-25: the README made short, its pictures drawn again

- **Asked** (owner): the README and all its graphics updated, and made much less complex.
- **The README went from 1,883 lines to about 300, 162 of them visible** (the gate list is folded away): what Anarvā is, how
  good it is, install, how it decides, the live page, how it is developed, links.
- **Nothing was dropped; it moved** to `docs/wiki/`: [how-it-decides](docs/wiki/how-it-decides.md),
  [live-page](docs/wiki/live-page.md), [development](docs/wiki/development.md), [gates](docs/wiki/gates.md),
  [tools](docs/wiki/tools.md), [models](docs/wiki/models.md), [replay-findings](docs/wiki/replay-findings.md),
  [background](docs/wiki/background.md); the engine questions into [engine-questions](docs/wiki/engine-questions.md).
- **Every gate stays listed in the README**, one plain line each; the numbers and the owner's words are in `gates.md`. The
  test now asks for every gate in both.
- **Pictures drawn again from today's data:** `live_page.gif`, `replay_research.gif`, `simulator.gif` and `winprob.png` (v1a95),
  `our_game.gif` (v1a87), `replay_analyzer.gif` (replay 9ec6016b), and `units_timeline.png`, `top_killers.png`,
  `winners_vs_losers.png`, `winprob_boost.png`, `heatmap_feast_of.gif` (109 top-player 1v1s).
- **Removed:** the Comet Catcher build heatmap (3 winners only; Feast of Hades has 15) and the unused `_final.png` stills.
- **What the new numbers say:** the simulator's error 30 s on is 466 metal and 922 energy on v1a95, against 175 and 378 on
  v1a14, and its energy forecast is 684 too low on average. That is a forecast that misses, and is open.
- **The drawing tools** read the run folder in `ANV_RUNS` if set, open the databases read-only and use the in-game names.
- **Not done:** `docs/wiki/site.html`, the committed copy of the wiki page, was not built again.

## 2026-12-25: a real win on Angel Crossing, and the 4v4 goal

- **The goal now** (owner): "keep playing vs barb hard aggressive and iterating improvements in a 4v4 on the maps that are
  hard for anarva such as salt reef, angels crossing and the other one. learn to share t2 lab and share advanced
  constructors, cooperate, dont forget to invest heavily into metal extractor upgrades first (build math around it if
  needed)". The other one is Pinewood Derby.
- **v1a95 won** (d871639, Angel Crossing 1.5.1, 1v1, Armada v BARb hard_aggressive as Cortex): their Commander died at 26:20.
  One game, so no verdict on the version. Report: [v1a95](docs/spectator/v1a95.md). Metal decided it: 110,628 made v
  80,065, of it 25,837 from wrecks v 1,148. Its faults, largest first:
  1. **Not one Advanced Metal Extractor**, and the Advanced Vehicle Plant only at 24:16 (priced below nothing from 11:23,
     first ordered 16:20, its frame killed 17:23), with 3,000-5,800 metal idle for much of 17:00-26:00.
  2. **Crocodiles bought to the end and fed to what beats them**: 121 built, 77 dead, 20,790 metal.
  3. **Builders and extractors lost singly**: 8,905 metal of builders, 60 of 96 extractors, 43 of those to Grunts.
  4. **A Thug push met in pieces** at 15:00-16:10: 5,736 lost for 2,466 killed, with the larger army.
  5. First lab at 2:04, the same-map winner's at 0:41.
- **v1a96, the first real 4v4, was lost at 28:35** (d871639, Salt Reef 1.1, four Anarvas as Cortex v four BARb
  hard_aggressive as Armada). Report: [v1a96](docs/spectator/v1a96.md). Owner: "i said that 4 teammates only built 3 of
  them on 20 minutes..." Its faults, largest first:
  1. **Far too few extractors.** At 14:00 ours stood at 3, 18, 5 and 5, theirs at 13, 17, 12 and 17. Two causes:
     - *Spots kept for allies all game* (fixed, below): 24-63 spots a team closed as an ally's, none open to three of the
       four from 5:00 on.
     - *Extractors refused* (1,272 refusals, open): raiders really seen on the way, and builds of 22 s that a shortage
       stretched to 69-224 s.
  2. One ally with half our income fell alone at 17:35 while another stood by with an army of 4,200-4,400 metal.
  3. 84 of 84 Pounders lost, 18,480 metal.
  4. Five advanced labs and none shared, one Advanced Metal Extractor built against their 40.
  5. Bombers sent one at a time, 6 of 7 runs lost whole (7 of 8 bombers).
- **A metal spot on an ally's side is open to us until the ally would take it** (econ.rs `ally_shares`). It was closed all
  game. Its income now counts for `t * k / (n + 1)` seconds: `t` the time played, `n` the extractors that ally has on its
  side, `k` the spot's place in the row from its start. An ally that took `n` spots in the time played takes the next at
  that pace, so beside an ally at 0:40 with two a spot is worth 13 s, and one left alone for ten minutes is worth five to
  twenty minutes. Read by the builders' job, the constructor's worth in the labs, the towers' and labs' forecasts. Three
  tests; with the spots closed as before two of them fail. Open: two of ours may walk to one spot, as claims are not
  shared between allies yet. Not yet played.
- **The page says which BARb is played** (owner: "why doesnt it say on the page what barb it is"): "BARb hard aggressive",
  read from the game's own start script; "level not recorded" when the script has none. Test in `LivePage`, seen failing
  on the old code.

## 2026-12-24: the question rework, and where the lost games stand

- **Every question out, then back one by one.** On a branch, not installed. What was tried, the numbers, what was disproved
  and what is left: [question-rework.md](docs/wiki/question-rework.md). Main and the installed version (4149e4e) still fail
  the calls limit in every late game.
- **A gate around questions** (owner: "ADD GATES AROUND QUESTIONS"), on the same branch: a question needs the decision that
  goes wrong without it and the event that makes it ask again. It fails on three that have no event.
- **My strip took a builder's reach off twice** at three doors, so builders read as nearer than they were. Fixed in 666e955,
  with tests that fail on the old code.
- **The practice games are still not the real ones.** With the BARb fault below fixed, they still kill about twice what the
  real games do from 11:00 on. No practice result says how a version does against a real opponent.

- **Questions in at most one frame of any 30** (owner: "do that now,1 per 30 max gate"): the gate `asking`, counting our own
  look-ups and the engine's (`[ANV-ASKING]`). Nothing keeps to it yet. The stripped branch replayed: v1a94 asked too soon
  in 8,200 of 10,376 asking frames, v1a80 in 15,761 of 17,384. Every gate run and every new game fails on it until all
  asking is done in one shared frame.

- **The Juno never fired** (owner: "youve never used juno"). It was told to with the D-gun's order, which the engine drops
  from a unit without `canManualFire`: 85 shots told in 9 games (v1a62-v1a78), 0 kills. It fires by an attack order at a
  place now, as players do (replays 2195046b, f29a046b). The practice world took a third order of its own, so it never
  fired there either; it follows the engine's rule now. A shot's 200 metal was left out of its price, and a place already
  shot at drew the next shot (v1a74 f=69967, f=72367). New gate `dud`. Not yet seen in a real game.

### The owner's three lost games against players

Pinewood Derby (29:44, to Dragons), Angel Crossing (28:41, to Razorbacks) and Salt Reef (30:59).

| Fault | State |
|---|---|
| Lab doors blocked by allies' buildings | fixed (4489f8d), installed; the way out beyond one lab's depth is still not priced |
| Builders shut in or caught on a building | fixed (96427ec, 70cba3a), installed. Open: builders standing still with an open way, builders wedged by our own units |
| Buildings far apart, no room left | closer since 49f289d, installed; no room for labs on Salt Reef is open |
| Lone artillery sent to scout | fixed (5ed76f7), installed; whether dear units still go alone has not been read from a game |
| No anti-air | written, not finished and not on main |
| A T2 lab each instead of one for the team | not started: the engine's gifts between AIs are not used |
| High ground, slopes | not started |
| T1 units fed into Razorbacks | not started |

### Found and not fixed

- **A Construction Turret was given the same fight order 145 times and more** (#31889, `turret_stands` in `econ.rs`).
- **An attack is valued up by wrecks it will not hold.** `army.rs` adds the wrecks on the field by how likely we are to stand
  there, so attacks that killed nothing were sent.
- **Fighters shuttled between posts.** In a practice game with the hunt fixes 24 fighters went between posts three times
  while 9 Blitzes razed the base: a post is judged against one raider at a time, not against the pack that comes.
- **A lab fed frames under fire** in the same game: Construction Bots begun one after another and shot in the lab.
- **What a hunt saves is forecast 60 to 160 times too high** (`saved`).
- **v1a92's faults** (1v2, Comet Catcher Remake, Armada, lost 19:12): the fight at the base at 16:40 lost 5,080 metal and
  killed 756; BARb raised 43 of our dead; the Commander stayed in a fight it was forecast to lose; the Advanced Bot Lab made
  nothing. [Spectator](docs/spectator/v1a92.md).
- **v1a93** (Pinewood Derby, Cortex) was stopped at 28:15 and is no result. [Spectator](docs/spectator/v1a93.md).

### Ten points of issue 156, read from v1a92

| Point | What the game showed |
|---|---|
| Opening extractors sooner | no |
| No army that can't reach the enemy | none seen |
| Which unit can attack which | 2 orders at something the unit can't hit |
| Lost extractors rebuilt | yes, until 11:12 |
| D-Gun off our own units | none lost, but 7 of 9 shots were accepted though they would hit ours |
| Solars closed when hit | not checked |
| No two Fusions, Solars or advanced labs at once | not on main; two Solars twice |
| No needless constructors | no: 16 bought, 16 lost |
| Chat with unit names | yes |

### Measured on the way

- **2026-12-24, the questions, cut by cut.** `ask.walk`, worst game minute / whole game, team 0 of the recorded real games
  replayed: at 3e61df6 v1a94 93,287 / 1,461,417 and v1a80 191,437 / 2,216,675; with the builder split, labs, raider's way and
  tower sites cut 91,905 / 1,441,951 and 179,670 / 2,071,939; with 4149e4e 86,193 / 1,547,095 and 171,312 / 2,155,969 (it
  changes orders, so the games' later minutes differ). The limits, 35,000 all together and 390 for any one part, still fail.
- **2026-12-24, a walk's length hung on what was asked before (4149e4e).** The search ran from whichever end had a field
  kept, so the same walk read two lengths. Now the ground alone says which end. Both `root_tests` fail on the old rule.
  Four practice games on Pinewood Derby (1v1, Legion v BARb hard_aggressive): all lost, 27:36, 30:09, 43:05, 24:06.
- **2026-12-24, eight practice games void.** `pine_q3e61_1..4` and `pine_split1_1..4` ran without the units' scripts; a build
  without them is refused since. The valid games of 3e61df6: lost 24:20, 49:55, 52:12, 16:18.
- **2026-12-24, too few sent on hunts (07668d4, not on main).** A raider was judged at the fewest that win, who win by a hair and lose
  nearly all of themselves: 2,169 of v1a94's 2,210 such refusals were even fights. Now more are weighed where the fewest
  are not worth it. Four practice games on Pinewood Derby: lost 54:11, 44:32, won 19:07, lost 37:28.
- **2026-12-24, hunts sent to the wrong place.** Closed on 800 hunts of real games (`hunt_close.py`, not on main yet): the raider came
  within 400 elmos of the place sent to in 30%, of where it stood in 70%. A raider with something of ours in reach is still
  near 20 s on in 55% (moving, 22 cases) and 75% (standing, only 4); a moving one with nothing in reach in 21% (252 cases).
  So units slower than the raider go only while it has something of ours in reach, and to where it stands.
- **2026-12-24, the start on Pinewood Derby.** We start beside two extractor spots; all four player-games of its two 1v1s
  stand beside the cluster of three in the north-west. Closed over 268 real games, the start's forecast has the third
  extractor at 69 s and it stood at 255 s. Paying for metal and energy together moved Hooked and Comet Catcher away from
  where players stand and lost more: not kept (`runs/kept/start_wip/payment.patch`). Open.

## 2026-12-24, evening: every distance counted, two thirds of them cut

- **The counts told until now were wrong.** Only named questions were counted. With every distance counted, two real games
  replayed (v1a80 on Comet Catcher Remake, v1a94 on Pinewood Derby) measured 327.6 and 150.8 million, up to 39.9 million in
  a minute. Now 93.0 and 37.4 million (231.4 and 114.0, 155.9 and 51.6, 108.4 and 46.2 on the way), the worst minute 10.7
  million. The limit is 35,000, and 31 of 31 and 40 of 41 minutes are over it. On a branch, not installed, not played. All steps,
  tables and gaps: [question-rework.md](docs/wiki/question-rework.md).
- **What the distances are measured for, by decision** (`[PART]`, v1a80 replayed to 31:11; an inner part is counted in the
  outer one too). The builders' job list 40.2 million in 679 runs, 59,248 a run; in it the pricing of labs 22.0 million
  in 1,287, and in that the raids of our own a lab's unit would make 13.5 million. Extractor spots 9.9 million in 26,276
  runs. Towers 5.5, extractor jobs 5.2, an attack's cover 3.5, radars 2.2. On v1a94: the job list 14.5 million in 875
  runs, the scouts' next place 5.3 million in 337, of which one line 5.2.
- **A test that proved nothing, found by breaking the code on purpose.** `a_step_touches_only_the_edge` compared the sight
  before and after a step, which is the same however much is rewritten. It now counts the squares written.
- **A test that proves less than its commit says.** `a_search_that_stops_early_answers_as_a_full_one` was seen failing with
  `past` and `reached` broken, not with `nearest_in` broken: measuring on past the first answer still passed. The message
  of ef1a539 claims all three. Tightened in e9df05f: each is counted by itself, and seen failing broken.
- **Each length is measured once and handed to all who need it** (lens1, 028f566, branch `strip-questions`, not installed).
  Named questions 10.3% fewer in v1a80 (1,218,060) and 4.5% in v1a94 (978,221); orders identical. 346 tests pass. Not played.
  Before it, coarser ground pieces for far fighters (grain1) were tried and taken out: v1a94's questions rose 4.6% because
  decisions changed. In [question-rework.md](docs/wiki/question-rework.md).
- **Who answers a raid is looked for from the raid outwards** (arm1, cfeedf2, branch `strip-questions`, not installed). Named
  questions 1.8% fewer in v1a80 (1,357,549) and 0.6% in v1a94 (1,024,815); orders identical. Our longest range and fastest unit
  set how far it looks, so much is still measured. 344 tests pass. Not played. In
  [question-rework.md](docs/wiki/question-rework.md).
- **A hunt asks whether anything is nearer, not which is nearest** (any1, 7a3eae1, branch `strip-questions`, not installed).
  Named questions only 0.2% fewer in v1a80 (1,382,809) and 1.2% in v1a94 (1,031,080), against a ceiling I put at 6% and 4%:
  most raiders have nothing of ours nearer, so all in range is still measured. Orders identical. Not played. In
  [question-rework.md](docs/wiki/question-rework.md).
- **Four lengths measured again and again are kept** (keep2, a17013b, branch `strip-questions`, not installed). Named questions
  5% fewer in v1a80 (1,385,909) and 2% in v1a94 (1,043,834), over 35,000 in 17 of 31 and 3 of 41 minutes; orders identical in
  both. I forecast 105,000 fewer in v1a80 and got 73,000. 343 tests pass, two of them new. Not played. Counted on the way: a
  shared job list alone would save 9% and 5%, so the first pricing of each job must get cheaper too. All in
  [question-rework.md](docs/wiki/question-rework.md).
- **Each stop of a raid is measured once** (turn1, 39c2755, branch `strip-questions`, not installed). The distance from a
  raid's stop to a place was measured up to four times. Distances 7% fewer in v1a80 (67.8 million) and 3% in v1a94 (29.2
  million), orders identical in both; named questions 1,458,946 and 1,065,228, over 35,000 in 18 of 31 and 3 of 41 minutes.
  341 tests pass; the hand-over has no test of its own. Not played. Two ideas were found wrong on the way: pricing a spot as if
  safe first skips almost none, and forgetting only the places near the news would save little (read from the code, not
  measured). Both in [question-rework.md](docs/wiki/question-rework.md).
- **A walk length is kept with the thing it belongs to** (walks1, 2ff97cc, branch `strip-questions`, not installed). A lab's
  trips to the metal spots, a raid's next stop, a radar's warning and a helper's trip were measured and then asked again.
  Named questions 12.5% fewer in v1a80 (1,478,365) and 7% in v1a94 (1,075,617), orders identical in both; over 35,000 in 19
  of 31 and 3 of 41 minutes (21 and 4 before). 341 tests pass, two breaks each seen to fail one. Not played. How it works:
  [question-rework.md](docs/wiki/question-rework.md).
- **A job's danger is weighed only while the job is still worth something** (undone2, 0a9ffd5, branch `strip-questions`,
  not installed). Half the danger weighings in v1a80 and 77% in v1a94 were of jobs already worth nothing. Named questions 4%
  fewer in v1a80 (1,689,592) and 10% in v1a94 (1,156,656); over 35,000 in 21 of 31 and 4 of 41 minutes (21 and 10 before).
  Orders differ from 11:12 and 9:12: in v1a80 because a kept answer (when a lost place is won back) reads its fighters and
  foes at the first ask, so it depends on who asks. That fault is older and still open. 340 tests pass, three breaks of the
  rule each seen to fail one. Not played. How it works: [question-rework.md](docs/wiki/question-rework.md).
- **Where labs, radars and extractors can stand is worked out once for the side** (sites3, eff42d2, branch
  `strip-questions`, not installed). Distances 7% fewer in v1a80 (75,279,250) and 3% in v1a94 (33,901,868); named questions
  unchanged (1,758,401 and 1,286,869), still over 35,000 in 21 of 31 and 10 of 41 minutes. v1a94's orders are the same;
  v1a80's differ from the first pick. 337 tests pass; sites all read, edge length ignored and a radar with no hit and
  one measuring every place were each seen to fail a test. A shared lab search centre at the farthest builder's reach was tried and dropped: a worse
  first lab. Not played. How it works: [question-rework.md](docs/wiki/question-rework.md).
- **A tower site's fight kept until what it came from changes** (tfight, 6e32fe5, branch `strip-questions`, not
  installed). Tower fights worked out: v1a80 46,497 to 35,685, v1a94 23,801 to 17,431. Named questions only 1.1% and 2.4%
  down (1,750,638 and 1,288,393); distances unchanged. Still over 35,000 in 22 of 31 and 10 of 41 minutes. 335 tests
  pass; a fight kept through another raid, other fighters or other towers was each seen to fail its test. Orders differ
  from 15:26 and 32:04. Not played. How it works: [question-rework.md](docs/wiki/question-rework.md).
- **One list of tower points; a muster measures only who moved** (towmus1, e6f4756, branch `strip-questions`, not
  installed). Named questions: v1a80 2,108,642 to 1,769,847, v1a94 1,416,496 to 1,320,148. A builder weighed once asks
  1,044 to 799 and 546 to 467; builders were also weighed less often, which is not this change's doing. Still over
  35,000: 22 of 31 minutes (21 before) and 10 of 41 (14 before). Orders differ from cov1's from 5:10 and 2:04. 334
  tests pass; keeping nothing, never forgetting and an empty square index were each seen to fail theirs. Not played.
  How it works: [question-rework.md](docs/wiki/question-rework.md).
- **Cover kept by the point that asks** (cov1, 786b3b8, branch `strip-questions`, not installed). Asked for the nearest
  cover, 157,818 to 54,282 times in v1a80 and 237,961 to 45,503 in v1a94. All named questions: v1a94 1,603,191 to
  1,416,496; **v1a80 rose**, 2,086,286 to 2,108,642, as orders differ from 14:10 on and builders are weighed 757 times,
  not 689. 21 of 31 and 14 of 41 minutes are still over 35,000. 332 tests pass, two of them seen failing without the fix.
  Not played. Tables: [question-rework.md](docs/wiki/question-rework.md).
- **Walks measured once, plans keep theirs** (near12, 4f6c34c, branch `strip-questions`, not installed). Named questions
  2,302,419 to 2,086,286 in v1a80 and 1,895,163 to 1,603,191 in v1a94; they alone break the limit of 35,000
  in 21 of 31 and 18 of 41 minutes (near11: 22 and 26), the distances in 31 and 40. Distances did not fall: 80.8 to 81.7 million and 36.5 to 35.8 million. **It changed decisions**, which was not
  intended: orders differ from 5:10 and 6:11 on, because fighters are timed to tower sites from the middle of their square.
  Not played, so whether it plays better or worse is not known. 330 tests pass; the question gate fails on the three
  questions with no event (ask.field, ask.land, sum.line). Tables: [question-rework.md](docs/wiki/question-rework.md).
- **A raid's distances kept per pair of places** (near11, 52fb614, same branch, not installed). Every tour of every kind and
  count of ours measured the same buildings and guards for itself. v1a80 to 31:11: 93.0 to 80.8 million, worst minute
  10.7 to 8.5 million; v1a94 to 41:55: 37.4 to 36.5 million, worst 2.29 to 2.25. All 9,847 and 9,569 orders are the
  same, so those checks told it nothing new. Two broken versions of the kept lists were seen failing their test. The
  worst minute is still over 200 times the limit: repeats are not the main fault, pricing every job afresh for each
  builder is (about 47,000 distances a time). Owner: "I really doubt you were meaningfully using any of those answers".
  Next: one job list for the side. An order comparison run as `--orders` without a file name compared no orders.
- **Each fact measured once** (near10, e9df05f, same branch, not installed): a building's edges against its neighbours, what
  killed our extractors, whether two starts are one, an attack's cover in one pass. The builders' job list fell from 40.2 to
  31.8 million on v1a80 and from 14.5 to 11.6 on v1a94. Tried and hardly worth it: tour guards split into standing and
  walking, 7.0 to 6.9 million. The new site-order test passed with its sorting removed until it also asked from the other side.
  Such cuts bring 1.1 to 1.4 times less each; the limit needs decisions that run only when something they read has changed.
- **The page shows them** (owner: "are those 40 milion questions docunented on the page?"; they were not). *Churn* on the live
  page now has every kind of question with every asker, and the distance checks of five versions replayed. It also left out
  kinds this checkout has no name for. A game whose version didn't count its distance checks says so. Still missing: distances
  worked out by hand in the code, and any count in an installed version.
- **An advanced lab as a held aim** (`[ANV-LABAIM]`, same branch): set, kept until it stands or an event ends it. In replays
  it acts: v1a80 set 9:16, stood 13:08; v1a94 set 8:06, lost its site 9:10, stood only 26:24. Open: the site is still lost
  to other buildings, the old lab rules it replaces are still in, and it has no gate. Why it was needed: on Angel Crossing
  one of ours wanted the lab from 5:05 and finished it at 20:25, because two prices contradicted each other, 1-3% margins were
  decided again and again, and kept sites were dropped.
- **Dead code**: 291 lines out, 14 in (owner: "you wrote a bit too much code for playing ass"). A new decision replaces the
  rules it makes unnecessary; lines out are told against lines in.

### 72 Pounders on Angel Crossing (owner's game, deep capture `ours-owner_angelcrossing_2026-12-24`)

Owner: "building 60 motherfucking pounders on angels crossing and then getting crushed by t3 IS NOT A STRATEGY".

- Our three teams built 72 Pounders from 6:36 to 24:11. All died; they killed 17 units. 27 died to Recluses (18:57 to
  26:08) and 18 to Razorbacks (24:15 to 27:36).
- Their four had advanced labs at 7:17, 8:23, 9:32 and 11:08, and T3 factories at 20:18, 20:33 and 26:22. Ours had advanced
  plants at 9:06, 20:25, 21:53 and 24:02, and never began a T3 factory.
- Not fixed. Needed: see ahead what they will field, stop buying a kind that dies without killing, and pay for the answer in
  time. The gate "no kind paid for many times with none of it killed" did not catch it: 17 kills are not none.

### The price of ground (owner: "also space!!!")

A site is only asked for after the job is chosen: is there one or not. Ground has no price. Energy made per square covered:
Advanced Solar 5, Fusion Reactor 34, Advanced Fusion Reactor 83. Build power per square: Construction Turret 22, Gantry
12.5, advanced labs 7.4, Vehicle Plant 4. Squares covered by minute, PRO_Hayaji (replay e6a9f96a, Canis River, won) against
ours (v1a94, Pinewood Derby, lost); two maps, so a hint and not a measure:

| | 5 | 10 | 15 | 20 | 25 | 30 | 35 |
|---|---|---|---|---|---|---|---|
| PRO_Hayaji | 364 | 925 | 1816 | 2610 | 3259 | 4034 | 4594 |
| ours | 267 | 496 | 592 | 784 | 1175 | 1457 | 1559 |

Next: free ground near the base as a stock like metal and energy, each building charged for what it keeps out, next to
nothing while there is plenty. Not coded.

### Written down late: 23 and 24 December

- **The live page charts the churn by minute** (f49cf31, 19a22d1; owner: "make sure that every other possible part of the
  churn is well charted on that site"): questions by kind and by asker, orders refused, sent again or come to nothing, plans
  worked out again and why, rounds, slow updates. `/api/view/churn`, `/api/view/asks`. **It does not show everything**: the
  distances and the questions counted since 308a0de are missing, promised to the owner ("leave nothing out"), not started.
- **One report of every gate** (19a22d1): on v1a90 546 lines became 73, no limit changed. The decision gate had judged every
  map by Comet Catcher's winners; it takes the game's own map now.
- **The live map shows the game's own unit icons** (8ffcf2d, 835b992; owner: "i have no idea what is what"), each named, and
  readable in the light theme.
- **Only a commit that compiles goes to main** (`push_main.py`, 3e61df6). Main had stood on 70cba3a to 66cf951, which did
  not compile: the missing line was in the tested tree and never committed.
- **The lab trial** (not merged, `runs/kept/lab_trial/split_worth.patch`): a lab's output valued by what its mix of units is
  worth. Practice games on Pinewood Derby, seeds 1-4, all lost: 47:20, 46:58, 48:57, 46:37, against 24:20, 49:55, 52:12, 16:18
  for its base 3e61df6. Two games lasted longer, two ended sooner, none was won: no verdict for it.

## 2026-12-24: chat in a player's words

- Owner, of our lines in the game: "what are those comments? how much metal was traded? you are a fucking nerd, fix it".
  They read out forecasts, metal and map coordinates ("I expect to kill about 156 metal and lose 191").
- Now: "attacking their Bot Lab, top left", "raiding bottom right with 2 Pawns", "help top! 3 Grunts on my mex". No figures;
  those stay in the log. An attack gets a word to everyone only when it is a dunk and bigger than the last one told.
- One Anarva greets for its side, and every line begins "Anarva:", since the engine sends it in its host's name.
- Tests: no line holds a figure, metal or a forecast (fails on the old attack and kill lines); only a dunk is told (fails
  when every attack is); one greets for the side.

## 2026-12-24: cliffs and allies' buildings count when a building would shut ground in

- Three games of the owner's against players were lost that night: Pinewood Derby (29:44), Angel Crossing (28:41), Salt
  Reef (30:59). On Pinewood Derby our buildings and a cliff shut constructors in from 11:14 to the end; 22 of the 24 sites
  our builders gave up on could not be reached. On Salt Reef 2 of 9 were closed by the ally's buildings alone.
- The walling test saw our own buildings only. It now takes cliffs, water, the map's edge and allies' buildings as walls.
  Tests in `land_walls_tests`, among them 400 random bases against a full flood of the ground.
- Not yet seen in a real game. Not covered: buildings stand 2-4 squares apart where players' touch (share touching at
  10-20 min: players 26-98%, ours 11-67%).

## 2026-12-24: an ally's buildings count in a lab's doorway (n68)

- The owner's Angel Crossing game, three Anarvas against five players, lost at 28:41: "AGAIN YOUR T2 LAB IS BLOCKED". The
  Advanced Vehicle Plant finished at 9:06 had an ally's Solar Collector and later three Guards in its lane; its longest
  waits between units were 40 s and 49 s.
- What stands is now ours and our allies' when a lab's site and facing are chosen, an ally's lab keeps its doorway free of
  our buildings, and a site held for a lab of ours is let go when an ally builds on it. Three tests; two of them fail
  without the allies counted.
- New stop gate `door` (`[ANV-DOOR]`): a building in a lab's doorway. Its first practice games told an Aircraft Plant, whose
  units fly out; only labs whose units leave over the ground count now.
- Not covered: the way out beyond one lab's depth, and the walling test, which sees only our own buildings.
- Not seen in a real team game yet.
- The same game asked up to 1,109,797 questions a minute of one Anarva, 2,874,653 of all three (minute 21): open.

## 2026-12-24: the practice games' BARb was not the real one: it was told of no enemy team

- The owner: "you win every game in memory and lose every game in real" / "find out whats wrong, focus on it". The
  engine's list of enemy teams (`getEnemyTeams`) holds Gaia, the map's own team; BARb counts the list less one
  (`SpringCallback.cpp`, `GetEnemyTeamSize`). Our world answered without Gaia, so every BARb it hosted counted no enemy.
- Read in BARb's source, two things follow. In 1v1 and 1v2, `adaptive_threat_range` (90 enemies a team before it starts,
  down to 0.4) divides by that count: our guns' reach was taken at 0.4 from the first unit seen; in the real game it is
  whole until 90. In 1v2, a BARb with fewer enemies than half its side becomes the other's helper and gives its fighters
  away, which our world did not carry out: they stood at their lab for ever.
- So every practice result before this one, 1v1 too, was against another BARb than the real games'. None of them says how
  a version does.
- Fixed: `Play::enemy_teams` answers with Gaia. Test `a_hosted_barb_counts_its_enemy_teams_as_in_the_engine`: fails on
  the old answer (236 pass, 1 fails), passes with it (237).
- Still open: how much of the gap this closes (the practice games are replayed next, beside v1a92); units given from one
  AI to another are still not carried out.

## 2026-12-23: what a raider left alone would take is wrong both ways (measured, nothing changed yet)

- v1a91 f=24607: 56 of ours went at a Stout and what stood with it, near even (6,051 v 6,013), because that one Stout was
  told to take 32,118 metal of our buildings (`tour_takes`, `parts[3]`).
- Six real games (v1a81, 87-91), each raider once a game minute, buildings it was told to take v those it then killed:
  - left alone, told 2,000 or more: 78 looks, told 339,899, true 5,727 (0.02x); most lived on for minutes;
  - left alone, told nothing: 371 looks, true 21,829, and 135 of them did kill a building;
  - told under 500: 30,096 v 13,633; told 500 to 2,000: 130,683 v 17,951.
- The hunts sent at near even odds (up to 1.05 to 1): 13 met, 2 killed more than they lost, 14,742 lost for 6,828.
- Not yet known: why. To trace before any change: the horizon, our army standing in the way, the towers' hold, raiders
  read as on their own half. A raider seen in several minutes counts in each.

## 2026-12-23: practice games against two BARbs

- v1a88 to v1a91 were four real losses to two BARbs, and every practice game was against one (owner: "you didnt play any
  in memory 1v2s?"). The practice game now hosts each team the start script gives to BARb (`play::barb_teams`, its test
  fails on the last-team-only rule), each with its own seed. A 1v1 is unchanged: same record of hits and deaths.
- The first, Legion on v1a91's setup, was won at 19:14 where the real game was lost at 23:00: the world in memory is
  still too gentle, so a practice 1v2 says nothing yet about a real one.

## 2026-12-23: a raiding party no longer turns back from what is hardly there (n66)

- In 16 practice games of n57, 17 of 64 turn-backs had less than one foe expected, and a foe named was truly near in 2 of
  them. The fire on a walk counts a share of a unit as one whole unit, so a 2% Commander beat a lone raider for certain.
- Now the chance of being beaten is weighed: it times the party's worth, against the rest times the spot's (`beaten_odds`,
  `turns_back`; tests `turns_back_tests`, two of three fail on the old rule, the third on a rule that never turns back).
- Installed on the owner's word with five of eight practice games played. All eight: 7 won, 1 lost. Cortex 36:35, 31:49, 17:26,
  18:34 (n57 36:35, 35:05, 17:26, 18:34); Armada 15:17, 20:58, 23:03, lost at 28:36 (n57 15:17, 20:58, 28:11, won 30:02).
  A real game is still to judge it.
- Not touched: 19 of the 47 turn-backs with one foe or more expected had none near either.

## 2026-12-23: v1a91, lost at 23:00 (be33501; Legion alone v two Armada BARb hard_aggressive, Comet Catcher Remake)

- Commander killed by a Bull at f=41424. 15,485 metal lost, 10,334 killed (harness). Extractors 9 at 10:00, 3 at 15:00, 2 at
  18:00. Faults: [docs/spectator/v1a91.md](docs/spectator/v1a91.md).
- **Unseen-extractor forecast: invalidated here.** The three guessed spots a raiding party reached were empty.
- **Largest fault:** f=24607, 56 units hunt at home on `ours=6051 theirs=6013`, told `lost=4344 killed=1195`; the hunt was taken
  for what it saves (`saved=9977`). 3,600 metal lost from 14:00 to 15:00, the only Advanced Bot Lab among it.
- 37 Mosquitoes built, 37 lost. 31 constructors built, 27 lost.
- **Opening:** third extractor 1:45 against 0:31, 0:48 and 0:52 for the three same-map 1v1 winners; the third
  was lost to a Rover at 2:39, and the next stood at 4:16. First tower 5:39.
- The game had 0.05 s of processor in 5 s up to f=11784: both engines pin their main thread to core 14 (fixed in a18e37f). Its
  milliseconds before that are waiting.

## 2026-12-23: raids went to extractors that were not there

- In the lost 1v2s v1a88-v1a90, 7 of the 33 raiding parties went where an extractor of theirs stood. The forecast of their
  unseen extractors was read as certain: to 12:10 it held 1.38x, 1.74x and 2.83x what stood.
- **One forecast** for the lab, the party, the army and the scouts (n55-n57, `their_claims`); two of them had guessed "as
  many as we hold". n57: 8 of 8 practice games won.
- **How long a killed one stays gone** (n58, `dead_for`): told 49 s, was 170 s (0.29x, n57 and three real games); with
  the game's own record 140 s against 152 s (0.92x, the four n58 Armada games). In 412 player games: about 4 minutes
  early, 15 later.
- **Odds** (n59, `unseen`): told over true to 12:10, certain against odds: practice Armada 1.31x, 1.02x; Cortex 1.41x,
  0.98x; v1a81 1.40x, 1.04x; v1a87 1.13x, 0.80x; v1a88 1.38x, 0.77x; v1a89 1.74x, 0.96x; v1a90 2.83x, 1.55x. On the
  tapes of the three losses 6 of 10 targets stood, against 3 of 11.
- Tests seen failing without each: `an_extractor_nobody_came_back_to_stays_gone`, `a_later_claim_is_less_likely_to_stand`,
  `claims_known_make_the_next_likelier`. New tool `gone_close.py`.
- **Practice results, 8 seeds a side** (not wins over the real opponent): n57 Armada 8 of 8, Cortex 7 of 8; n58 8 of 8 and
  4 of 8 (three lost, one undecided at 58:00); n59 7 of 8 and 6 of 8. The truer forecasts have won less so far. Split in
  two on Cortex seeds 0-3, the dead time read by the labs won 3 of 4, read by the raiding parties 1 of 4; both lost seed 0.
- **The raid record is wrong** (corrected in n60, `RaidOut`, and out again, see n62): a party that died to the last unit never ended in it (51 of 178
  Cortex parties of n59, 31 of 188 Armada), and 31 of 46 Cortex kills were booked as nothing taken. Worth taken over worth
  told, Cortex n59: 0.03 in the record, 0.41 in truth. Test `an_extractor_that_fell_was_taken` fails on the old rule; the
  `unclosed` gate now fails a party never set against what it did (fails on n59 and v1a90).
- **The odds are too hopeful for the later guesses**: Armada n59 told 0.87 at the choice, 0.69 stood.
- **A radar is paid for the commander's trips it shows** (`eye_trips`). Taken out for a while as changing nothing: on the
  tapes of v1a88 and v1a90 to 10:00 no order moved, one later did (f=26432). Two tapes were too few to say so: without it
  (n63, eight games) Cortex seed 0 was lost at 43:32, won with it at 36:35. It is back.
- **n60 (n59 + the corrected record) is kept out**: seeds 0-3, Armada 3 of 4 (16:06, 34:26, 30:52, lost 30:27), Cortex 2
  of 4 (lost 35:32, 26:19, 14:49, lost 45:49); n57 won all eight. Stopped there.
- **n62 (n57 + only the corrected record) is kept out too**: Armada 4 of 4 (19:40, 13:40, 16:12, 33:28), Cortex 2 of 4
  (lost 27:04, lost 32:26, 17:26, 21:48). Its Cortex book is near the truth (0.09 of the worth taken, true 0.12; n57 0.02
  and 0.19), and it sent 42 parties where n57 sent 63. So all three corrections are out (saved in
  `runs/kept/n61_raid_forecasts`) and their faults are open, listed in docs/wiki/raid-model.md: first the parties must
  stop dying on the way.
- **n57 is what goes in**: rebuilt from this code, its 748 orders on the tapes of v1a88 and v1a90 are n57's, every one.
  n63 (without the trips' price) won 7 of 8: Armada 15:17, 21:58, 28:11, 15:53; Cortex lost 43:32, then 43:10, 17:26,
  18:34. 229 tests pass; each claims test was seen failing with its old behaviour put back, and
  `one_seen_elsewhere_is_no_faster_side` only after its walk was corrected.
- **Where raids strike first, to 10:00** (deep recordings; first kill by a raider's kind in a minute): in 76 player cases
  the building nearest their base .25, our extractor farthest from our start .30; in our last five real games .12 and .53
  (17 cases). They raid us 5 times a game (median), where the warning a radar is paid for counts one raid. "What dies
  before help comes" was tried as the reason and disproved: .20 in the player cases, worse than distance alone.
- Still open: v1a90's forecast is too hopeful even so; parties of one or two out of 8-28 free; the first at 5:06-7:48.

## 2026-12-23: the killing shot was missing from every deep recording

- The recorder writes a second's damage after the deaths in it, and `replay_deep.py` had by then forgotten the dead unit:
  167,354 of 941,259 damage rows had no victim, 92,998 no shooter. Any time-to-kill read from `d_dmg` before today is too
  long, most of all for frail units. Our own brain's live hit rates come from the engine's event and never had the hole.
- Fixed (`held`), and the table redone from the kept captures (`redamage`): the same rows and the same damage in all, 0
  without a victim, 58,605 without a shooter. Tests: `DamageKeepsItsVictim`; the killing-shot test fails on the old code.
- A lone raider in reach of exactly one Guard, first 15 minutes, 40 games. Visits; share never hit; share dead within the
  visit or a second after (by anyone); mean seconds: Tick 20, 0.40, 0.95, 1.9; Rover 72, 0.29, 0.71, 3.8; Grunt 65, 0.12,
  0.85, 2.0; Blitz 225, 0.27, 0.60, 3.3; Incisor 165, 0.28, 0.50, 5.9; Thug 19, 0.21, 0.47, 3.6. No raider is safe there.

## 2026-12-23: v0.4.1 lost its second 1v2 too (v1a89, Legion)

v1a89: Legion alone against two BARb hard_aggressive (both Armada), Comet Catcher Remake 1.8. **Lost at 24:13**, our
Commander killed by a Gunslinger. Faults: [docs/spectator/v1a89.md](docs/spectator/v1a89.md).

- **The second extractor stood at 2:52** (the same-map winners' at 0:16). At f=421 the plan was made again and took a
  Solar in the extractor's place. The game's own tape replayed: 0.4.1 orders the Solar again (v=3597), main (87d3b94)
  orders the extractor at f=422 (v=17482). So the opening fix acts on this game's real inputs; no real game has played it.
- Largest faults after it: 26 of 26 extractors lost (one Tick took four, 4:50-6:11); fighters sent in small parties,
  10,573 metal lost; no answer to their Bulls (4,163 metal killed by them); all 25 constructors lost; our Commander sent
  1,850 through their army at 24:01 for an extractor worth 16, the way priced at no risk.

## 2026-12-23: v1a90, the fixes' first real game, lost at 15:05 (80401ea installed)

Cortex alone against two BARb hard_aggressive (both Armada), Comet Catcher Remake 1.8, the starts of v1a88 (lost at 17:37).
Lost sooner. Second extractor 0:41 (3:27 there), but the third only at 4:09 (winners about 1:00). At 14:00: no extractor
against 33, army 140 against 5,117. Faults: [docs/spectator/v1a90.md](docs/spectator/v1a90.md).

- Largest: all 15 extractors lost, 8 of them to single Ticks and Rovers; no tower ordered all game (Guard priced below 0).
- D-Gun on our own units: failed. Three Construction Bots and an Energy Converter, known in the order (`ours=150`).
- Several Solars open at once: failed (`join_first` is not on main).
- The Commander went out for an extractor with the way priced at 0.00 and died standing (`wins=false`, `stay`).
- First radar at 8:55, no camera in any game: the radar job leaves cameras out (`d.radar > 0`), and its warning counts only
  fighters who could come, never a walk not made.
- **The commander's risk closed on real games** (`com_close.py` reads the recording now). Trips priced under 0.2 that truly
  cost over 0.5, v1a87-v1a90: of about 1,020 foes met, 48% were unseen when the trip was weighed, 37% in sight, 14% on radar.
- A lost army kept as "could be there" (`hidden_from`, not committed) brought the price no nearer on v1a89: mean error 0.24
  with and without, over the 83 trips both versions weighed. Sight comes before a better guess (owner, 2026-12-23).

## 2026-12-23: v0.4.1 lost its first 1v2, and what was fixed from it (installed since as 80401ea)

v1a88: Cortex alone against two BARb hard_aggressive (both Armada), Comet Catcher Remake 1.8. **Lost at 17:37.** At 17:00
we had 1 extractor against 44, income 6.7 against 129, army 226 against 11,533. The second extractor came at 3:27 and none
was built from 7:27 to 12:46. Faults: [docs/spectator/v1a88.md](docs/spectator/v1a88.md).

- **Opening.** Second extractor at 98 s instead of 157 s in memory on this map (`Line`, `unspent`, `moved`). On Acidic
  Quarry, where the new opening starts with an Aircraft Plant, 4 of 4 memory games were won (19:53, 20:29, 20:28, 30:11).
- **Extractor spots refused for raiders who had gone elsewhere** (`tour_failed`). On the game's tape, blocked entries fell
  from 183 of 241 to 64 of 125. Better, not solved.
- **Constructors bought with nothing to build** (`frame_deal`). The lab counted 73 spots as jobs that every builder refused,
  because only the builder asked whether a raider reaches the spot before the extractor stands. Both now ask the same
  function. On the tape from 7:27, constructors fell from 4 of 12 lab picks to 1 of 22. The tape is fixed, so this shows
  the choice changing, not a game won. `frame_tests` fails with the rule off.
- **Solars that shut when hit**, theirs and ours, are in the world in memory and in what a raid is worth.
- **Not checked yet:** a real game, `gate.py`, and full memory games with `frame_deal`.

## 2026-12-23: our Commander's D-gun killed our own (on main, not played)

- **v1a88, read from the tape's damage events:** the order flies 30-35 frames after it is given. The shot that killed our
  last extractor and a Solar was f=13380 (`gain=2822 ours=461`), not f=13410; the one that killed seven Construction Bots was
  f=31320 at a Centurion (`gain=2307 ours=1502`). The f=31350 shot killed its Gunslinger and none of ours.
- **Cause:** a foe's share of the Commander's hp counted as that share of the whole game, also in a fight the Commander's
  laser was winning, or one no shot would turn; our extractor counted at its 59 metal and not the 3,339 with its income; the
  game was priced at the jobs' prices (17,811 to 474,805 in a second) against ours in bare metal.
- **Now** (`dgun_saves`, `dgun_worth`; [commander.md](docs/wiki/commander.md)): replayed on v1a88's tape, f=13380, 13410 and
  31320 are refused, and the shots at the same Blitz (f=13425, `ours=-0`) and the Gunslinger (f=31365) still go. The tape is
  fixed, so this shows the choices, not how the game would have gone. No game played, in memory or real.
- **Open:** the line is judged where all stand at the order, not when it flies; our army's fire beside the Commander isn't
  counted in its fight.

## 2026-12-23: chat names units, asks for help and says gg (not installed, no real game yet)

- **Names:** every remark had a blank unit name, as the engine's name is empty for all of BAR's units. They are now read once
  at load from the game's own `language/en/units.json`, and kept on the tape; without the file a unit goes by its code.
- **Wording:** "-0 lost" is gone. An attack is judged on what it left us, killed less lost, against its forecast. v1a87 11:36
  (59 killed for 26 lost, forecast 140 for 29) now reads "paid off, but less than I expected".
- **New, to human allies:** an attack's place and target, and a call for help once for each raid the hunt has no answer to.
- **New, to all:** a commander or anything worth our own commander killed by us, each bigger than the last, and "gg" with the
  last commander of either side. Not covered: other end rules than `deathmode` com, and a team game lost.
- Tests in `names.rs`, `remarks.rs`, `tape.rs`. Shown only in a real game: that the engine hands over the file, and how the
  calls for help read.

## 2026-12-23: v0.4.1's first real game, won, and the start's forecast closed

- **Installed:** v0.4.1 (n42) on the owner's word ("no you can install it np"), without the gate's pass. v1a86 was a 1v2
  stopped by us at 0:00 and is no result.
- **v1a87:** won at about 28:00 as Armada against BARb hard_aggressive (Cortex) on Mariposa Island, the map and sides of the
  v1a83 loss. Killed 37,862, lost 70,629: a bad trade, carried by income (227 against 136 a second at 25:00). The load
  freeze fell from 61.2 s to 6.0 s; the start was the same, so the start fix doesn't explain the win. One game each.
- **Real games of n41 and v0.4.1 so far:** 5 won, 1 lost.
- **The start's forecast is too early in every game read** (v1a81-v1a85, v1a87; `runs/sim/start_close.py`): about 2x from
  the 8th extractor on. v1a87 promised the 8th at 215 s and the 21st at 255 s; they stood at 382 s and 595 s.
- **Disproved:** the pace of new constructors is not why the corner wins on Mariposa. Slowed 2, 3 and 5 times for both
  sides, the best start stays within 130 elmos of it.
- **Largest faults of v1a87** (`docs/spectator/v1a87.md`): the army lead fed into defended ground (20,707 lost for 4,790
  killed, 19:00-22:00), hunts of single strong units that killed nothing (6,915 in the four largest), own labs reclaimed
  (3,250).

## 2026-12-23: units that can't get to the enemy (candidate n43, on main, not installed)

- **Real game v1a85 (n41):** won 29:19 as Legion on Shore_to_Shore_V3 against Cortex. It says nothing about beating BARb:
  the enemy put up its first lab at about 16:00 and never had more than 73 metal of army. Aircraft and 7 Cetuses killed
  its Commander, while our army of 56,839 metal had killed 1,864: most of it stood across the water from the enemy.
- **Cause:** `map_reach` read every land unit as reaching all 60 spots. The walk's start was moved to the nearest ground
  that leads to the goal, over the sea or the cliff between. It now asks `Coarse::gets_at`: the same part of the map as
  the start, or none. A Decurion reaches 0.25 of the spots there, an amphibious tank all.
- **Memory, 4 seeds of v1a85's map, 30 minutes:** cut-off units fell from 296 of 937 made (n42) to 160 of 1,433 (n43),
  most of the difference made as aircraft. Won 2 of 4 with each, the other two undecided: no gain in wins is shown.
- **Open:** the first lab is still a Vehicle Plant there, orders to places a unit can't reach still go out, and no gate
  names either. Tests: `a_plateau_shuts_its_units_in`, `a_step_off_the_ground_shuts_nothing_in`; none covers `map_reach`
  itself. gate.py was not run.

## 2026-12-23: v0.4.1 (candidate n42) released on the owner's word, without the install gate's pass

- **The order:** "release the current code as 0.4.1 latest because it is much better". n42 is n41 (c2166c0) and the
  start search's ring fix (7de1543). The installed AI is still n41.
- **Real games of n41 against BARb hard_aggressive:** v1a81 won 32:12 and v1a82 won 24:23 (Armada, Comet Catcher Remake),
  v1a83 lost 37:03 (Armada, Mariposa Island), v1a84 won 25:32 (Cortex, AcidicQuarry; BARb idle about ten minutes and our
  ground army shut in on the start plateau, so it proves little). n42 itself has played no real game.
- **Gate:** the calls gate fails (n40: 128 parts at 390 calls a game minute or more); gate.py was not run on n42. Tests
  182 of 182, comment and line gates pass. CI stops at clippy's style warnings.
- **Old releases and tags deleted on the owner's word:** v0.1.0-v0.3.0, both streak tags, and the win tags of v1a44, v1a61,
  v1a62, v1a74, v1a75, v1a76 and v1a79. Their commits are all on main.

## 2026-12-23: candidate n41 installed for 5 real games on the owner's word, without the install gate's pass

- **Gate:** the calls gate FAILS (128 parts at 390 calls a game minute or more on v1a80's tape, 4.16M walk questions in
  31 minutes for n40). The gates after it (36-minute game, stop gates, ratchet, perf) were not run. Tests 179 of 179,
  comment and line gates pass. No stamp was written.
- **In memory** (Armada, seeds 0-3): n40 18:20, 21:43, 15:08, 19:30; n41 18:20, 24:24, 15:08, 19:30. Not wins against BARb.
- **In it since v0.4.0:** late orders refused only on proof, refused places barred, upgrade base offset, anti-nuke wired
  back, all chat, start at the rich spots, health read right, stuck rule, musters, fire read by each gun's reload.

## 2026-12-23: v0.4.0 (candidate n19) installed and released on the owner's word, without the install gate's pass

- **Gate:** FAILED at the calls gate (168 parts or questions at 390 calls a game minute or more; the walk questions alone
  833,132 in the worst minute). The comment, line and decider gates and both test suites passed; the later steps were not run.
- **Speed**, v1a80's first 31:11 replayed, build `in` (installed 2026-12-22 11:43) -> n19: slow frames 813 -> 300, job planning
  49.1 s -> 21.8 s. The walk questions went from 48.6 million to 6.3 million over the redesign.
- **Real engine**, Armada against Cortex, BARb hard_aggressive (its load line seen), Avalanche 3.4, stopped at 15:00, four each:
  `in` lost two (13:17, 12:49) and was behind in the two unfinished; n19 won one (6:17), lost one (10:47), two unfinished.
  One more n19 game stopped at 12:00 was far behind (13.0 against 63.5 metal a second; lost 3,314, killed 630). No spectator.
- **In memory** (not wins against BARb): 16 of 16 seeds, mean 21:24.
- **Known open:** orders that land late and are written off in long large games, the calls gate, fights that trade badly.

## 2026-12-22: v1a79, the first real win against BARb hard_aggressive (v0.3.0)

Won at 23:55 (`[HARNESS] RESULT winners=0`, f=43236), Armada against Cortex on Comet Catcher Remake 1.8; BARb's load line
names `script\hard_aggressive\init.as`. The installed v0.3.0 played (core 26a1f2b; `code.json` names 5d26feb, whose brain
is the same): nothing of the uncommitted work of 2026-12-22 was in it. One game, so no verdict on the version: its other
real game against this profile, runs/owner_1221, was lost.

| minute | our metal income | theirs | our army metal | theirs | killed | lost |
|---|---|---|---|---|---|---|
| 4:00 | 12.2 | 13.5 | 251 | 318 | 120 | 181 |
| 8:00 | 29.5 | 22.7 | 1,765 | 1,975 | 547 | 764 |
| 12:00 | 62.0 | 31.5 | 5,612 | 4,270 | 1,027 | 1,790 |
| 16:00 | 79.3 | 43.3 | 10,976 | 4,530 | 3,957 | 5,346 |
| 20:00 | 179.6 | 38.7 | 15,100 | 1,660 | 14,162 | 13,211 |
| 24:00 | 228.9 | 0 | 14,344 | 0 | 31,615 | 29,534 |

Under the same-map winners' median from 1:00 on metal income and extractors, 2:00 on army. Gates failed: `idle` (the
Commander, 3:02), `repeat` 3:42, `dither` 5:36, `unfinished` 13:14, `churn` 14:56, `duplab` 18:31. Spectator's note:
`docs/spectator/v1a79.md`.

## 2026-12-22: six versions on the same seeds; the commander's danger forecast is wrong both ways and not fixed

Memory games of 60 minutes against BARb_det hard_aggressive, seeds 0-3, one game a seed (deterministic). They are not wins
against BARb.

| version | what it changes | seed 0 | seed 1 | seed 2 | seed 3 |
|---|---|---|---|---|---|
| nR | before | won 33:04 | won 23:15 | won 31:18 | lost 41:29 |
| **st** | a building's site weighed by what is lost there (`stand_loss`, `goes_back`) | won 18:34 | won 18:17 | won 17:53 | lost 44:38 |
| es | on top of st, dropped | won 25:18 | won 22:16 | won 19:49 | lost 34:34 |
| rq | experiment: an extractor's raid refusal at 0.14 of its weight | won 18:21 | won 17:19 | won 17:40 | lost 32:54 |
| w3 | experiment: the winners' opening held | won 21:06 | stopped at 34:00 | stopped at 33:00 | lost 36:03 |
| op | an unseen raider counted at one of our places, not at all of them | lost 13:51 | won 17:43 | won 26:27 | lost 25:04 |

- **st is the best so far** (seeds 4-7 won too: 17:17, 16:56, 20:44, 27:38) and is what the working copy holds. Spending
  energy more slowly (nE) went 5-3 over 8 seeds and is out.
- **Less fear did not bring extractors sooner.** rq and op both lowered it; standing at 10:00 rq had 22, 23, 22, 26, op 23,
  20, 25, 21, st 27, 25, 26, 25.
- **Finding, open: `com_risk` is far too fearful at home.** Closed against the truth (an armed enemy within 400 of the
  site before the job's end), 4 seeds: at home it said 0.18 at 1:00-6:40 and 0.10 at 7:00-20:00, and one came in at most 1
  of 1,863 rows. In sim sb_0 every home job was refused 3:46-5:50 (`com_risk=29577` for a Solar 4 s away). Away from home
  it is near the truth later (said 0.55, came 0.51) and too high in the opening (0.46 against 0.31).
- **Four models tried on those rows, none holds over the whole game** (squared error, opening / 7:00-20:00): now 0.140 /
  0.123; one of all our places 0.094 / 0.148; the raid's road past the site 0.239 / 0.151; places met first 0.265 / 0.158.
  op was built on the opening's rows alone, and its seed 0 was lost to what those rows did not hold: 28 of theirs coming
  as one group on the commander at (2894,432), 13:50.
- **Finding, open: the commander's stake follows the energy price of the second.** Everything we own is priced at `p_e`
  now, so the same life read 398k at 3:14 and 16k at 3:23 (st_0), and 76k at 10:44 and 13.6M at 11:46 (op_0).
- **Where the winners' extractors come from** (sims sb_0-3, 1:30-6:00): our constructors put up 9-13 extractors at 45-56 s
  each and 4-7 Solars; the winners' 9-16 at 33-40 s and 1-3 Solars, their commander building 8-9 of the Solars.

## 2026-12-22 (later): the commander's risk against a raid it can't see

Memory games against BARb_det hard_aggressive, not wins against BARb. Each version is built on the one before it.

| version | what it changes | seed 0 | seed 1 | seed 2 | seed 3 |
|---|---|---|---|---|---|
| sr | the spots weighed one a frame after a constructor's news | won 21:55 | won 27:10 | won 25:31 | won 44:01 |
| ev | a lab's constructor asks again on spot news | won 17:30 | won 18:33 | lost 41:00 | lost 14:15 |
| un | a unit made idle by its commander's own refusal is ordered again | won 17:30 | won 22:04 | lost 41:00 | lost 13:55 |
| pr | a builder's priority raised as soon as its draw fits | won 20:51 | won 19:10 | not ended at 43:00 | lost 49:22 |
| wh | the walk home later is not priced as if the raid gave no warning | won 20:39 | won 21:55 | lost 34:49 | lost 44:40 |
| mt | the unseen raid met by the ground swept (`raid_met`) | won 18:34 | won 17:42 | won 21:06 | playing |

- **Forecast invalidated:** `com_risk` priced every fighter that *can* be at a place as being there, at every place at once.
  Closed by the new `tools/com_close.py`: 0.63 of the stake said, 0.05 true (6,829 trips, 20 games). In pr_3 the
  commander left one Grunt 21 s away to kill five extractors (`worth=6201 cost=9438`, 5,838 of it the walk home).
- **The model:** the chance a fighter is met is the ground the trip sweeps over the ground it can be on.
  - It ranks a deadly trip above another 79% of the time (now 70%); on held-out seeds 90% against 89%, 17 deadly trips only.
  - Its squared error, 0.050 against 0.526, proves little alone: no risk at all scores 0.045. It still errs to fear (0.13 said).
- **Yardstick's limit:** the truth is the game as played, so units that would have turned on the commander are not in it.
- **Test:** `chance_met_tests`; the showing case fails with the old premise, the two opposite cases hold in both.

## 2026-12-21: the owner's game owner_1221 lost about 27:30 to BARb hard_aggressive; gates `against`, `undone`, `redecided`

- **The loss:** v0.3.0, Armada against BARb hard_aggressive (`script\hard_aggressive\init.as`), lost at about 27:30.
- **Orders sent against their own forecast:** 384 builds were carried out at a value under zero (Energy Converters 171,
  Advanced Solar 109, Advanced Metal Extractors 39, Solars 26, Construction Turrets 13). From 23:16 the Advanced
  Aircraft Plant was eaten (`h=632`) and ordered again at f=41897, inside its own horizon. Advanced Bot Labs were then
  forced 9 times (v=-1620..-2573) and Advanced Aircraft Plants 4 times (v=-14017..-20100).
- **One site decided many times:** 310 extra decisions over 75 sites from 13:10. The Advanced Solar at (7280,336) was
  decided 69 times by 8 builders and ordered once.
  - Root: each free builder runs the ladder (`decided`) for itself. The plan (`split`) refuses the offer, or the energy
    decision holds it, so the builder stays free and the next builder decides the same site again.
  - `churn` and `[ANV-RATE]` count only orders and cannot see this.
- **New gates:** `against` (an order given at a forecast loss), `undone` (a decision undone within its own horizon) and
  `redecided` (one site decided more than once). All three fail on the owner's game.
- **In memory, 4 seeds against BARb_det hard_aggressive (memory games, not wins against BARb):**
  - all three versions fail the gates: `against` 6-598, `redecided` 0-476 extra decisions;
  - **the raid change (blip, uncommitted) does not meet raids.** It fails `slow` and `raided` on all 4 seeds, exactly as
    the code before it (base) does. At 3:00, 0 of the first 2 raiders on our half were met before they harmed
    (the same-map winners' lowest share is 9%). At 4:00-5:00, 1 of 2 harmed us and was never met (the winners' highest
    is 0-8%). Its game-end times say nothing about raids and were reported without this check;
  - base seeds 0 and 1 were cut short by a fault in BARb.
- **Outvalued fix: reverted.** A losing branch pick was set against every option. Its first version picked jobs the
  side's energy could not pay: the Radar Tower at (3840,3200) was decided 160 times in ov_1. With the energy test
  (ov2) it lost seed 0 at 34:30 and seed 3 at 28:31, was behind at 36:00 on seed 1, and `against` and `redecided`
  stayed high (seed 3: 74 Advanced Bot Labs ordered at a loss).
- **Finding kept, not fixed:** in blip_3 the Advanced Bot Lab given to #2029 at f=23014 was decided 46 more times by 11
  builders while #2029 walked to it under fire. The tier branch counts only lab units (`ours`), not a lab given to a
  builder that has not yet put up its frame.
- **BARb fault in memory:** it is deterministic, at the same minute again when replayed.
  - `CThreatMap::GetThreatAt` from `CScoutTask::FallbackScout` (+0x1b770) in ov_0 22:00, ov_3 26:00 and base_0 27:00.
  - The pathfinder's threat function (+0x125b04) in base_1 28:00.
  - BARb indexes its threat map by a unit's place unchecked, and the world model did answer a place that is none:
    Thunder #5291 (sim off_3) read NaN from f=30900 for the rest of its life. Cause: the uncommitted steering at a
    walk's end (`walk`, `fin`) ran for aircraft too, whose turn rate is 0 (`set_off` divides by it). Fixed: ground units
    only. **blip_0, blip_1 and blip_2 had such aircraft** (283-1,097 truth lines), so their results are not a baseline;
    it is replayed on the fixed world (n0). Whether every BARb fault above came from it is not shown.

### Why a fight deals half its forecast (blip_0-3, unit by unit)

- 566 fights: the units sent dealt 0.52x their forecast; 72 of 349 joins (21%) landed within half to twice. Those that
  fire deal 0.84x. The gap is the units that never hit: 1,931 of the 4,937 forecast to fire (25% of the damage).
- Largest cause (9.3% of the forecast damage): **the unit goes idle and stands.** The engine drops an attack four slow
  updates after its foe leaves the radar; the fight's hold (`joins`) kept the unit under micro to the priced end.
  Platypus #5389 stood from f=37699 to 39366 (blip_1).
- Then: the foe's clump dead before its shot 4.8% (no fault), died unfired 5.2%, in reach without a hit 2.4%, still out
  of reach at the end 2.1%.
- 188 of 275 "cannot aim" verdicts (`[ANV-NOREACH]`, never cleared) were given with the foe out of reach, so the kind
  was never sent at that foe again.
- Under test, on 4 seeds: A, the hold ends with the order; B, no verdict from out of reach.

## 2026-12-21: correction - every real win so far was against BARb hard, never hard_aggressive

- **BARb's load lines:** v1a74-v1a78 ran `script\hard\init.as` (plain hard): `batch.py`, `swing.py`, `run_match.py` and
  `e2e.py` defaulted to `BARb:hard` while the memory games play hard_aggressive. The wins v1a74-v1a76 are wins against
  plain hard; v1a78 was lost against plain hard. **No real game has been won against hard_aggressive.** The owner's
  game on v0.3.0 (BARb `script\hard_aggressive\init.as`) is the first real one against it.
- **Fix:** every real-game default is now `BARb:hard_aggressive`, the same as memory.
- **Found in the owner's game:** the Advanced Aircraft Plant picked at 11:04 (`v=4727`, `split=armaap 10xarmaca
  +armhawk`) with Crashers in view. A new constructor kind's life is read from the deaths of our builders so far
  (`constructor_value_now` `life`), never from the anti-air they field. The turret first at 7:02 (`v=8383`) was
  put off for a lab help (`v=445`) counting on #12858 to take it in 2 s (`taker=#12858@2`): **forecast invalidated**,
  #12858 was given an extractor and its turret waited 40 s on energy.

## 2026-12-21: v0.3.0 released (26a1f2b): picks count only the build power that helps

- **The owner's game own1911 (Cortex, lost 19:11):** metal store empty 13-19 and 29-33 min with planned draw 2-4x
  income; 22 frames open at once; the Experimental Gantry picked at `bp=1970 t=71` was 16% done 11 minutes on with one
  builder. **Forecast invalidated:** each pick counted every free builder as its helper (`spare_bp`) while the same round
  (`split`) gave each of them a frame of its own. New closing tool `pick_close.py`: in memory (kn_0-3) 21-24 of 69-77
  jobs per game finished over twice as late as forecast, 1 early.
- **Fix:** only construction turrets in reach are counted. 4 seeds vs BARb_det hard_aggressive: kn 0 won, seed 1 lost
  29:59; ko won 25:45 (seed 0) and 33:39 (seed 3), seed 1 behind at 36:00 (68.6 vs 531 m/s), seed 2 ahead (475 vs 219).
  Late jobs about 37% to 22%. The gate's own 36-minute game was lost at 35:32: **installed, tagged v0.3.0 and released
  without the stamp on the owner's word** ("install it anyway, tag and release"). e2e_v030: 9 of 10 (no army line in 3 min).
- **Open:** frames never finished (ko_3: 13), metal banked late (4,006-8,651 at the end), the tier-above lab still
  counts the whole crew (`team_bp`) that the round does not send; COB script runner done by an agent, not yet copied in.

## 2026-12-19: 436c147 (raid stake + lab doors), real: 3 of 4 won (v1a73-v1a76); labs bought on fighters they refuse

- **v1a73 loss at 43:51 (a Goliath on the Commander); v1a74 win at 60:02, v1a75 win at 47:00, v1a76 win at 48:29.**
  Installed without the gate stamp on the owner's word ("Install, play 4"). eb31df2 had won 0 of 4. Trade 0.20, 0.54,
  1.00, 1.04 metal killed for metal lost. BARb opened with a Bot Lab in v1a75-v1a76, a Vehicle Plant in v1a69-v1a74.
  v1a73 lost 62k to nukes (no Anti-Nuke, never priced) and 46k of air to anti-air; v1a75-v1a76 took no such loss.
- **Lab doors held** in all four: no lab in another's door. **The raid stake** acted in v1a74 and v1a76 (the first
  Blitz done at 2:09-2:18, 2 constructors before it) and not in v1a73 and v1a75 (3:28-3:40, 5 before it). Raiders met
  before harm to 12:00: 13%, 27%, 13%, 20%, against the 3 Comet Catcher winners' 35-48%; `slow` and `raided` fire in all
  four. Extractor picks still priced a raider in sight at risk 0 (`priced` in v1a74-v1a76). The start stall did not
  move: 151-177 s with the metal store under 50 in 1:00-5:00.
- **Labs eaten by our own reclaim:** 9-17 a game, the soonest 11-50 s after done; the 17 captured 1v1 winners ate at
  most 2, the soonest 63 s after. A new stop gate, `eaten`, judges it (fires on v1a71-v1a76; counts reclaims only, not
  v1a75's Vehicle Plant killed by our own Commander's D-gun at 7:05). The cause: a builder's lab pick took its split's
  fighter without the `outclassed` filter the lab's own pick and `fight_of` apply. The Aircraft Plant was bought on
  Banshees (v1a74 f=35869 `split=armap 5xarmca +armkam`, v=1657), read idle on `armkam:outclassed`, eaten 9 s after it
  was done and bought again. Next: the filter on the split's fighter, judged in memory on 4 seeds against the base.

## 2026-12-19: the start stall in real games (v1a69-): the lab's pace at the metal share it is paid; labs kept off our labs' doors

- **Why not the od119 code.** gate.py's 36-minute memory game lost (od119 at 24:48; od118 no win either), so nothing
  was stamped. On the owner's order (2026-12-19, "Last code + lab fix") the real games run a9abba0, the code of
  v1a59-v1a68, plus one change (eb31df2, branch `start-stall`), installed without a stamp. The od109-od119 work is kept
  on branch `od119-wip` (af9d4b2).
- **The change.** The lab ranked units by pace, counting its own order's whole metal draw as paid: `rate=m13.2` with 6.6
  coming in and the store empty, so the Blitz's shorter build won (pace 117.8 against the Construction Vehicle's 115.3,
  v1a68 f=4275), 15 Blitzes by 6:00. Now the draw counts at the share income and store pay (`paid=`).
- **v1a69: loss at 27:19** (Cataphract on the commander; trade 0.38). The lab acted as meant: Construction Vehicles at
  1:30-3:42, the first Blitz at 3:56 against 2:21. **The stall did not end**: the store under 50 for 150 s of 1:00-5:00
  (v1a68 149); extractors 5 and 6 at 5:00 and 6:00 against the 3 same-map winners' 10 and 15, metal income 15.8 against
  34.1 at 6:00. The builders it made walked out unguarded: Incisors (first at 2:00) and a Rover killed 3 Construction
  Vehicles (4:04, 4:50, 5:57) and 5 extractor frames 1,000-2,900 out. The pick priced it at none: f=5853, 12 Incisors
  616 from (1200,3328), `held=0.90 rh=inf risk=0` (`raid_turn` sends them to the building of ours nearest them, 477
  off, and never to the spot). The winners keep Rovers on their extractor field from 1:24 and a Light Laser Tower at
  far extractors.
- **The lab shut by our own lab, fifth game.** The Bot Lab went up at (1056,2448) in the east door of the Vehicle Plant
  at (944,2448); the plant made nothing 7:43-22:56. A lab's site was tested against metal spots and walls, never
  against standing labs' door lanes (`lab_sites`; every other building is kept off them in `site_ground`). Fixed on
  branch `lab-door`, played after this version's 4 games.
- **v1a71: loss at 62:33; v1a72: loss at 48:44. eb31df2 is 0 of 4.** The metal store stood under 50 for 150-202 s of
  1:00-5:00 in all four (the paid-share pace did not shorten the start stall). v1a72's Bot Lab again went up at
  (1056,2464) in the Vehicle Plant's door (the plant idle 10:29-18:07). Our Construction Turrets reclaimed our own T1
  labs by about 18:00 (v1a71), and the Anti-Nuke was never priced (93-100k metal lost to nukes).
- **Raids met after they harm.** `raid_stop.py`: of the raiders on our half to 12:00, v1a69-v1a72 met 4-21% before
  they harmed anything, the 3 Comet Catcher winners 35-48% (Rovers, Blitzes and Light Laser Towers 1,000-3,000 out).
  v1a72's lone Rascal killed 6 extractors, a frame and a Construction Vehicle 6:57-8:45, never met. The lab's raid
  stake counted only finished buildings, not the builders and frames a raider kills first (branch `raid-field`,
  305d40c). On the owner's word ("add a gate around slow reaction and lack of reaction") two stop gates judge it:
  `slow` and `raided`. All four games fail both, `slow` at 3:00 and `raided` at 4:00-7:00.
- **Next version:** raid-field + lab-door (436c147), through gate.py. gate.py on raid-field alone failed on the Bot
  Lab idle in the plant's door (f=12330), the fault lab-door answers.

## 2026-12-18: a hunt met at the raider's firing stand (od108, in memory): taken out; 20 seeds do not judge a change

- **Noise.** BARb's worker threads answer on whichever frame they finish, so a seed never replays (fc_od104_0 run twice
  parts at f=2667). od104 (od103's code and log lines only) on od103's 20 seeds traded 0.659, W5 L4, against od103's 0.749,
  W7 L3. A 20-seed mean moves by about 0.1 between draws, more than most changes; od98-od103's verdicts were each on one
  20-seed draw. A change is judged on 40 seeds from here.
- **od108: a hunt meets a raider where it stands to fire,** at its reach from our building on the side it comes from, not at
  the building. In fresh_od103_6 a hunt of 15 waited for Catapult #7686 at our base (2544,3056) while it shelled it from
  (4727,2629); the hunt ended `raider not met` and the Catapult killed 25 of ours. Over 40 seeds od108 traded 0.600, W5
  L13, against od104's 0.655, W6 L8. Catapult hunts fell from 425 to 197 (20 seeds): met at its stand, a Catapult stands
  in its own army's cover and the hunt is not won. Catapult kills of ours 756 against 715. Taken out.

Open: a Catapult is reached only by what survives getting to it or sees it first (scouts, radar, bombers), not by a hunt
walking into its army.

## 2026-12-18: out-ranged units, closing on the gun (od105-od107, in memory): tried and taken out

Forecasts closed with what happened (`fight_close.py`, fc_od104 seeds 0-3, 191 fights) lost 0.44x and killed 0.24x what
they forecast; 70% of the metal lost went to foes known when the squad was sent. In seed 1 (f=31297), Goliath #4221
(reach 650) killed 20 of a 24-unit strike while they shot Thugs and Grunts in their own reach, and it lived.

- od105: a unit firing in its reach also closed on a gun hitting it from beyond, when that gun's threat over the
  walk and its kill time beat the target's. Seeds 0-3 at 20 min traded 0.65 against 0.71. In seed 0, 65 units died within
  20 s of the step, 25 to Banishers and 21 to the Goliath. The steps went in one by one, into guns covered by the army.
- od106/od107: the closing check also counted every known gun reaching each closer's place. Alone (od107), 4 seeds traded
  0.79. Over 20 seeds at 36 min it traded 0.648 against od103's 0.749, with W2 L4 against W7 L3. The held-off steps
  (`[ANV-OUTSTEP]`) went from 3,113 to 19,415: the micro pulled units out of fights the stance had sent them to, and
  they stood at the edge of the target's reach, still under its cover. That is two deciders pulling against each other.
  Taken out.

Open: the stance's fight forecast, not the micro, is where a covered gun has to be weighed. The forecast's kills run 0.24x
what happens.

## 2026-12-18: the stance weighs a fight at the squad's arrival (od98) and steps up the pressure (od100, in memory)

All on v1a68's tape, 20 seeds, 36 minutes, against hosted BARb; trade is metal killed for metal lost.

- **od98: a fight weighed at the squad's arrival.** Every foe that can walk to the place while the squad does is in the
  fight. Before it, single units were sent on 30-80 s walks (`defend walk=79s ours=395 theirs=227`, fresh_od97_4).
  Trade 0.761 against od97's 0.580, 4-2 both; lone strikes and defends 656 against 2,097.
- **od99: pressure, timed by the strongest squad alone.** The army weighed as one body, the strongest squad stepping
  toward their nearest building as far as its fight is won, the others joining it (owner: "introduce a concept of
  stepping up the pressure" / "at the right time"). It pressed from 5:06 with lone units 42-71 s away (fresh_od99_1).
  Trade 0.641, 2-6: taken out.
- **od100: pressure at the last squad's arrival.** The body's walk is the longest of every squad's own. Trade 0.825,
  6-2; our losses to Catapults 274 against 397. Kept (a99c7ab).
- **od101: the frontier walked over the ground point by point** (the line gate refused the straight line). Trade 0.519,
  1-6. A point of the line on a cliff or in water read as no way, and each point made a new ground field. A memo-only
  variant (od101m: 0.704, 5-5) put the fault on the frontier. od102 times a point as its share of one ground walk to
  the goal.
- **Gate faults found on the way.**
  - `reader`: the energy-wake read cleared the economy memo and left the metal store out; the next ask went to the
    engine outside the world read. Each answer is now kept until a read asks it again; a breach names its question
    (`[ANV-READER-ASK]`).
  - `dear`: the commander built a Solar planned before the first Construction Bot stood, where the Advanced Solar gave
    energy at 0.0097 metal against 0.0120. A plan whose next job became the dearer route is now dropped.
- **od102** (frontier as a share of one ground walk): 0.635, 4-6; without the press (od102n) 0.687, 2-5.
- **od103: no defend against a raider the squad cannot catch.** A defend counted all a raider could destroy over the
  412 s horizon as saved by meeting it; a faster one walks off and raids on (fresh_od102_4, 31:43: 12-18 units sent
  35-42 s after one Instigator, `gain=64133`, our army 4.5 times theirs, the game lost). Trade 0.749, 7-3; defend acts
  303 against 969. Kept (1bada65).
  - Still open: a Construction Vehicle sent to forward extractors, each dropped under a new foe on the way, 4 in 52 s
    (gate od101 u=1112, the `unfinished` stop); the gate game not won within 36 minutes.

## 2026-12-18: memory ran an older game than the real games; the `diverge` and `tape` gates

- **Memory against the real game.** `diverge.py` sets each real game against at least 4 memory games of its own code on
  its map (`mem_of.py`). It judges metal, energy, army, buildings, extractors, constructors, kills, losses, stalls, the
  army's modes, every `[ANV-*]` tag's rate and each kind built. A real median outside every memory game's range fails
  (the `diverge` stop gate, and `gate.py` step 3c).
- **Its first finding.** v1a59-v1a68 against od37's memory games: 80 of 857 quantity-minutes outside. Every real game
  opened with a vehicle plant and Blitzes; every memory game with a bot lab and Hammers. Same code, same start.
- **The cause: the tape's game version.**
  - The memory games ran on v1a35's tape (game test-32189); the real games ran test-32279. The newer version numbered
    the move types one higher above 18 and changed 7 unit defs.
  - On the old tape the plan saw a far extractor (1360,5264, 83 s away) the real game did not. Its first lab values,
    1% apart, turned over.
  - On v1a68's tape, 4 of 4 memory games open as the real games do: vehicle plant, 6-10 Blitzes, 5-6 constructors.
- **What changed.**
  - `gate.py` plays v1a68's tape. Its new `tape` step refuses a tape older than the newest real game's version.
  - `mem_of.py` takes only a same-version tape (`game_of`).
- **What it costs.** od70-od87 were judged on the old version: they stand as memory-against-memory only. Canis River
  has no tape of the current version (v1a29 is test-32189); the next real game there records one.
- **od87** (Catapult shells told apart from fire past our reach, the army holding against shelling): tried and taken
  out.
  - Comet Catcher: 0 W 9 L, trade 0.496, Catapult kills of ours 559. od86: 3 W 1 L, trade 0.624, 451.
  - Canis River: 2 W 9 L, trade 0.574, Catapult kills of ours 144. od86: 4 W 9 L, trade 0.483, 95.
  - 20 seeds each, old tapes.

## 2026-12-18: the stance reworked (od70-od79, in memory); repeat orders fight-walk (od78 kept)

- **The stance** (`brain/stance.rs`, [stance.md](docs/wiki/stance.md)): every group weighs strike, defend, advance,
  join, hold and fall back by metal a second over its walk on the ground, one assignment for the side, orders only on
  change of the group's place. Compared on fixed seeds, rebuilt with the fork's sim fix (trade = metal killed over
  metal lost, wins and losses against BARb in 36 minutes):

  | version | Comet Catcher, 8 seeds | Canis River, 8 seeds |
  |---|---|---|
  | od70f | 0.657 (1 W, 1 L) | 0.431 (2 W, 1 L) |
  | od76 (repeat orders a plain move) | 0.559 (1 W, 3 L) | 0.404 (2 W, 4 L) |
  | **od78** (repeat orders a fight-walk) | **0.768 (2 W, 1 L)** | **0.480 (2 W, 3 L)** |
  | od79 (od78 with the slot test back) | 0.511 (1 W, 4 L) | 0.366 (0 W, 6 L) |

  Churn on both maps, all seeds: od76 0, od78 1, od79 14. od77 (out-reaching guns valued as raids) was taken out at
  0.583 against 0.695 on 4 Comet Catcher seeds. A builder with no job no longer stops in the fire when safety walks it
  (od76: armrectr #3590 took 13 orders in 1,671 frames in sim seed_od75_1).
- **Catapult answers in the stance, tried and taken out** (8 seeds each map, against od78): od80 made their armed units
  off our ground strike targets valued by the fight alone; groups hunted Gators, Raids and Goliaths, never a Catapult
  (trade 0.652 against 0.768 on Comet Catcher, 0.476 against 0.480 on Canis River with 0 wins against 2). od81 counted
  the walk in under guns that outreach ours in the fight model; falls rose 341 to 512 without leaving their reach and
  Catapult kills of ours rose 102 to 146 (0.520 and 0.422). We hear the Catapults (`[ANV-HEARD] read as corcat by its
  weapon`); the lab's answer is next: the Merl is dropped as `outclassed` by their tier-3 units, and Titans were 27,000
  of the 80,498 the Catapults killed in sim gate od78.
- **od82, aircraft `outclassed` only by kinds that can hit air**: tried and taken out. Over 20 Comet Catcher seeds it
  made 33 bombers against od78's 8, but Catapult kills of ours were 335 against 356 and the trade 0.566 against 0.684
  (5 W 6 L against 4 W 7 L). On 8 seeds it had looked like a halving (46 against 102): per seed the trade spreads
  0.20-1.47 (sd about 0.4), so 8 seeds judge nothing finer than about 0.3 and od80/od81 verdicts are within that too.
  The hosted BARb crashed at `+0x2ec596` on seed_od78_13 and canis_od82_7 (FAULT 0xc0000005); those seeds are
  unfinished.
- **od86, a lab refuses kinds whose frame its yard's fire outgrows, once a frame was killed unfinished there**: kept.
  A lab whose last frame died unfinished in its footprint (`yard_shot`, let go when it finishes a unit) weighs the dps
  of their guns in reach of the yard against the frame's health growth (health times build power over build time) and
  refuses a kind that would die unfinished, before the energy check. 20 seeds per map against od78: Comet Catcher 0.624,
  3 W 1 L against 0.684, 4 W 7 L; Canis River 0.483, 4 W 9 L against 0.475, 3 W 9 L. Mobile metal dead where it was
  begun, per game: 270 against 1,196 and 1,634 against 2,397. Two steps before it were taken out:
  - od84 asked the fire after the energy: the idle lab's least-lost fallback then executed energy-refused kinds
    unasked, and the Experimental Gantry restarted 48 Razorbacks under Karganeths (canis_od84_10, yard deaths 10,005
    a game on Canis River);
  - od85 asked it on every yard, counting every gun in reach as firing on the frame: a lone raider near a Bot Lab
    refused its defenders, Canis River 0.358, 1 W 16 L.
- **od83, od80's hunt of their armed units off our ground with od82's aircraft let out**: tried and taken out. On 20
  Comet Catcher seeds Catapults killed doubled (30 against 15, by Titans 10 and Mortar Trucks 7, none by aircraft) and
  their kills of ours fell (263 against 356), trade 0.698 against 0.684 but 2 W 4 L against 4 W 7 L; on 20 Canis River
  seeds 0 W 12 L against 3 W 9 L, trade 0.441 against 0.475.
- **Open, by metal lost:** Catapults kill 14-19k of ours a game from 1,100-1,380 away while squads walk through their
  fire; the gate's 36-minute game is not won (BARb stands at 36:00; stop gates flee 13:06, stall 16:15, idle 18:17,
  dear 18:26, spill 32:00), so nothing is stamped.

## 2026-12-17: a scout's look valued by the unseen ground their first lab can stand on: tried and taken out (sim od68)

Why: in od62, 7 of 20 games never saw a lab of theirs in 36 minutes. In seed 3 the Rovers went five times to
(7351,3698) while their start was (6899,684), because each look's gain was the whole hold of a start, and nothing a look
had already seen was taken away. The change: a look from a spot is worth the share of each remaining start's lab ground
(its commander's build reach plus its walk before the lab) that it sees and no earlier look saw, times that start's
value.

Result over 20 seeds, against od62: trade 0.501 against 0.821; won 3 and lost 11, against 6 and 2. Catapult kills of
ours were 426 against 361; Catapults we killed were 2 against 29. Seed 3 now walked the Rover down x=7189 through
(7189,635), and it died at (7276,1986) — the search reached their side, and the scouts were lost into it. Taken out; the
diff is kept outside the repo. The unfound base is still open: a search that walks into their army costs more than it
finds.

## 2026-12-17: a scout no faster and no farther-seeing than the last one held back: tried and taken out (sim od67)

- **Why:** over od62's 20 seeds, 103,275 metal of scouts died on the way, 64 of them Maulers (sight 330, speed 48),
  along with Marauders, Merls, a Vanguard and a Titan. A trip that saw nothing held back only its own kind, so the next
  fighter in line went.
- **Change:** after an empty trip, the next scout to that place had to be faster or see farther.
- **Result** (20 seeds, against od62): trade 0.574 against 0.821, 3 won and 6 lost against 6 and 2. Scout metal lost
  fell only from 103,368 to 90,427, and Maulers sent from 71 to 50. Taken out (diff in the session scratchpad, od67.diff).
- **What it showed:** the larger scouting fault is where scouts go, not which kind goes. In 7 of od62's 20 games no lab
  of theirs was seen in 36 minutes. In seed 3, Rovers went 5 times to (7351,3698) in the first 9 minutes while their
  commander began at (6899,684); no start was ruled out all game, since a look ruled a start out only when it held the
  start's whole lab ground (build reach and the walk before the lab), wider than any scout's sight. Worked next as od68.

## 2026-12-17: a shooter known by its shells made an attack target: tried and taken out (sim od66); where Catapults fire from

- **od66**: an armed unit of theirs heard by its shells, and unable to have left the body's sight since, became an attack
  target like one on radar. Over seeds 0-19 the trade fell from 0.821 to 0.552 (4 won, 9 lost against 6 and 2), and
  Catapults killed went from 29 to 4. The body went for every heard shooter from early on, 16-22 units at (4960,1616)
  inside their guard, and Bulldogs died to Goliaths, Banishers and Shivas (seed_od66_9).
- **Where the Catapults fire from** (od62, seeds 0-19, measured on the sim's truth: shooter position at each shot against
  our radars' and their jammers' radii read from the tape). Catapults are the largest killer, 210,230 metal of ours,
  before Goliaths' 161,407. Of 3.18M damage they dealt:
  - 1.04M was fired from outside our radar;
  - 0.64M from inside it, with no unit of ours within 10 s of reaching the Catapult;
  - 1.06M from inside it, with a unit of ours within 10 s of its reach (its range plus 10 s of its walk);
  - 0.43M from inside it, with a unit of ours already in reach.

  So half of the damage is answerable by units already near, and the open question is why they don't close on it or fire.
  Seed 7 alone holds 288k of that damage, at 26:00-30:00 with our army at 4,617 against their 18,887.

## 2026-12-17: fire on the ground at heard guns, and bombers let past `outclassed`: both tried and taken out (sim od64, od65)

Both answer the Catapults, the largest killer of ours (361 kills over od62's 20 seeds, 29 Catapults killed). Seeds 0-19, 36
minutes, against od62 (trade 0.821, 6 won, 2 lost):

- **od64, ground fire at the spot a hit came from** (owner: "you can target ground too you know"). Trade 0.746, 7 won and 3
  lost, Catapult kills of ours 267, but `[ANV-GROUND]` fired once a game. It can't act by design: the hit spot is placed at
  the shooter's reach, 1,350 for a Catapult, and a ground gun of ours reaches 460-820 (Bulldog, Mauler). The check that
  our weapon reaches the spot fails every time (seed_od64_9: 42 kills, one hearing logged, no ground fire on them). The
  result is seed drift, not the change.
- **od65, `outclassed` counting only their kinds that can hit ours**: the Air Plant's Thunders read `outclassed` against
  Catapults that can't shoot air (seed_od62_7 f=28743). Trade 0.495, 1 won and 9 lost, Catapult kills of ours 597.
  Bombers went only from 32 to 41. Seed 2 made Pawns, Blitzes and Ticks beside the tier-2 labs; the likely cause, not
  yet read in the log, is that `can_hit` leaves out bombs and the D-gun, so a tier-2 kind of theirs that only bombs no
  longer outclassed our tier-1 ground kinds.

Lesson: a Catapult is answered by what reaches it, a unit closing the 1,350 or a plane, not by our guns standing in
place. The `outclassed` fix belongs on the air's kinds alone, if at all.

## 2026-12-17: a hunt in the body's own fight not charged time away: tried and taken out (sim od63)

- **Fault**: in od62 seed 7 the Catapults shelling the defend at (2528,2208) were never hunted. Every hunt read `not
  worth it: saved=17686 loss=108744 ... away=100463` at f=52777, the away charge more than all we owned. They killed
  10 Bulldogs there 28:08-29:08 and 115 of ours in all.
- **Change**: no time-away charge when the meeting lies within the raider's reach of the body's place.
- **Measured** over the same 20 seeds (0-19): trade 0.65 against od62's 0.82; 5 wins and 7 losses against 6 and 2. In
  seed 10 both traded the same to 24:00; after it od62 traded 1.95, od63 0.14. Under od63 there were 31 hunts on Catapults
  after 24:00, against none, and we still lost more to them (38 of ours against 24) and more to Banishers (40 against
  none in od62's top five), Karganeths 26 and Shivas 24. A Catapult behind their army is reached only through it: the
  hunters dove into the body that covers it. Taken out (the diff kept outside the repo). The answer to Catapults is not
  a dive. It is to see them (scouts, radar) and to hit them where they stand: our own long range on the ground they fire
  from, or the body's attack when it wins.
- **Rule** (owner, 2026-12-17): every version is now played at least 4 times on the same seeds before it is judged;
  the live page shows each version's count (*Version* card, `/api/view/version`, the `version` flag).

## 2026-12-17: a hunted raider's death re-weighs the hunt at once (sim od62)

- **Fault**, ranked by metal over od54c's seeds 0-9 (lost by killer kind, `trade.py --rows 500`): Goliath 129,059, Catapult
  124,501, Toaster 82,083, Banisher 81,848 of 972,891 lost. In seed 8 the hunt on Banisher #7945 killed it at f=56017 and
  ended `raider dead` only at f=56287: the hunt runs between rounds only when a hunter is idle or a new raider shows
  (`army_parts`), so its hunters walked on to the meeting past the dead raider into Goliaths #6328 and #7735, and four
  Lunkheads died one by one at f=56031-56527.
- **Change**: `on_enemy_destroyed` sets `raid_new` when a hunt is on the dead one: the hunt is weighed again at the next
  army frame.
- **Measured**, seeds 0-9 against od54c: trade 0.45/0.52/0.67/0.44/0.73/1.19/0.54/0.36/1.06/1.37, mean 0.73 against
  0.65; 3 wins and 1 loss against 2 and 2; our units killed by Goliaths 360 against 474.

## 2026-12-17: out of the reach of heard guns, tried and taken out (sims od60, od61)

- **Tried**: od60 counted a walker out of sight that fires on ours now (placed by its hits, within its slowest reload,
  `World::fired_on`) in `tower_reach`, so a member waiting for the others held out of its reach; od61 also stepped every
  member on a defend out of the reach of guns that outrange it (`hold_at`). Cause, sim seed_od60_4: the defend at
  (2528,2176)-(2992,2032) stood 1,100-1,300 from Catapults #6657 and #7021 (reach 1,350), both placed by their hits, and
  they killed 46 of ours there 24:00-32:00.
- **Measured** over seeds 0-9, od61 against od54c: Catapult kills of ours 175 against 276 (the mechanism acted,
  `out_of_reach` 28-520 a game), but trade 0.55 against 0.65, 1 win and 3 losses against 2 and 2. od60 alone, seeds 0-4:
  0.62 against 0.67. A body standing back from the gun leaves the ground and the buildings at the front to it; what the
  Catapults stopped killing, the Goliaths and the rest took (od61 seed 4: 63 of ours to Goliaths, the commander to a
  Catapult at (2970,1881)). Taken out: stepping back is not the answer to a gun that outranges us; killing or seeing it is.

## 2026-12-17: standing under unseen fire priced, tried and taken out (sim od59)

- **Fault** (sim seed_od58_2 f=50407-53557): the body of 41 (38,801 against 18,048) stood at `defend kept (2528,2192)` from
  27:50 to 29:45 under a Catapult and a Toaster at (4077,1894)/(4192,2048) it never saw, `hit=351-5584`; 55 of ours died to
  that Catapult. Their forward group there (Catapult, Banisher, Toaster, 2 Reapers) stood 1,700 ahead of their Goliath
  and Shiva; the whole army read `att=27.1` on it, but went `intercept` on a Muskrat and the rest read `att=-5.1`.
- **Tried**: a defend priced at the metal the unseen take a second where the body stands (`bled`), an attack taken over
  it above `-bled`. Seeds 0-4: 0.88/0.47/0.59/0.25/0.48 (mean 0.53) against od54c's 0.67, seeds 3 and 4 lost.
- **Why it was wrong**: holding is not the only other choice. Stepping out of the shooter's reach costs next to nothing,
  so an attack at a loss is no better for being less bad than standing. Seed 1, 32:00-33:00: bodies of 16 and 7 went to
  attacks read `att=-54.9` / `-25.7` under `bled=140.9` / `26.5`, into the same Catapults' reach, and died (71 of ours
  to Catapults against 22 in od54c). Taken out. The answer still owed is to step out of the hidden shooter's reach or see it.

## 2026-12-17: a raid's warning timed per kind, tried and taken out (sims od58, od58b)

- **Fault** (the gate's game in memory, f=27891, idle stop at 15:30): `warning` timed a raid as one raider with the longest
  reach of all their kinds (a Catapult's) and the speed of the fastest (a Blitz's). Where our sight was shorter than that
  reach the warning was 0, so a Solar 550 behind our base read `caught=1.00 com_risk=111187` of a 145,559 stake. Their army
  was 2,200 off, every commander job fell below zero, and the commander stood idle beside 16 Janus.
- **Fix** (`est/raid.rs` `warning`): each kind is timed on its own walk from their base over the ground (the walk doors), from our sight round the site to its reach, and the raid fires when its first kind
  does.
- **Seeds 0-4, od58 against od54c**: trade 1.54/0.32/0.26/0.61/0.79 (mean 0.70) against 0.43/0.71/0.63/0.36/1.23 (0.67).
  Seed 3 was lost at 31:50, the commander overrun at home by 9 foes, not walked out.
- **od58b** (the same, each kind's walk over the ground instead of the straight line, which the line gate refused):
  0.41/0.40/0.32/0.50/0.35 (mean 0.40). Seeds 1 and 2 were lost, the commander killed at home by a Goliath (31:44) and a
  Korgoth (34:46). Commander idle stops 27 against 16 in od54c. Both versions taken out; `warning` stands as in c0ec0f9,
  and the commander's idle under a phantom raid stays open.

## 2026-12-17: firing at the ground tried and taken out (sims od55, od55a)

The owner: "you can target ground too you know". The sim now models a fire-at-ground order (`Order::Ground`: the unit
walks into its reach of the point and shells it; `fire_to` lands a shell on a point, `was=g` in truth.txt). Two Brain
changes were tried on it, five seeds each against od54c (trade ratio 0.43/0.71/0.63/0.36/1.23, mean 0.67, one win):

- od55, shooters heard but unseen hunted and their ground shelled: 0.29/0.50/0.35/0.46/0.39, mean 0.40, four losses.
  The 105 ground shells dealt almost nothing: seed 1, the hunters ordered at 17:14 onto a Wolverine at (4286,3708) were
  in reach 3-5 s later, by when it had moved 200 on (truth `pos`), and they stood shelling empty ground instead of
  closing to see it.
- od55a, the same hunts without the ground fire: 0.87/0.20/0.79/0.80/0.30, mean 0.59, a win at 15:51 (seed 0); 2 of 17
  Catapults killed.

Neither beat od54c, so both are out of the Brain; the sim keeps the order. The open question is unchanged: our losses
to Catapults (14-59 units a game) come from shells out of the dark, and the answer still has to be sight (scouts over
the army's way, od54c) or a gun that reaches them.

## 2026-12-17: the Catapult hunted, kept on and looked for (sims od53-od54c, no real game yet)

- od53-od53e: a plant held for energy is decided again when the store reaches what it was short (`e_wake`,
  `[ANV-EWAKE]`); an Assist or Repair counts as helping only while an order still carries it; the third extractor by
  2:00 (one-step prune of spots behind a front spot). The gate still fails `idle` on plants held for energy (open
  question to the owner on the energy hold).
- Seeds od53d: BARb made 15 Catapults (corcat, range 1350, speed 48) and **none died**; they killed 139 of ours, the top
  killer in 4 of 5 seeds. Every hunt on one was `not worth it`:
  - the share caught (`hunt_book`) was one book for every raider: a Catapult priced at the escape rate of Blitzes and
    Fleas, `saved` cut to 29-46%. Now two books, by whether the raider is faster than its slowest hunter (od54);
  - `saved` counted our buildings near its path only, never our army: now plus what its kind killed of ours over the
    units of it known (`did`, `World::kind_seen`) (od54);
  - a hunt ended `raider home` whenever a Catapult beside their forward building went quiet: now a foe whose own reach
    covers one of our buildings is on our ground (`reaches_ours`) (od54b);
  - nothing looked where the army walks: planes (`eye_send`) now also look at the ground from the body to its target,
    a point a sight apart; a Catapult stood unseen 9,000 frames and shelled our base (seed_od54b_2) (od54c; owner:
    "thats why scouting units exist (rover, tick, planes)").
- Seeds 0-4, mean killed per metal lost / Catapults killed / ours killed by them: od53d 0.48 / 0 of 15 / 139; od54 0.64
  / 4 of 25 / 160; od54b 0.52 / 3 of 20 / 108; od54c 0.67 / 3 of 11 / 115, **seed 4 won in memory at 26:51** (their
  commander killed by a Zeus).
- Open: Rovers and Ticks still scout only their economy (`scout`), never the army's way; a Catapult placed from a hit
  (a ghost, neither in sight nor on radar) is no hunt or attack target.

## 2026-12-17: od50-od52 tried; the energy forecast frozen; the opening's first lab set against the same-map winners

- od50 (tried, reverted: worse). od51: the hunt logs why it gives no win (`[ANV-HUNT] left ... no win with k of n: ours A
  against B`).
- od52 split the lab's tail draw in the forecast by role (constructor or fighter). The unseeded game's opening came right
  (hunt_od52: 10 extractors and 25 metal/s at 5:00 against the winners' 9-11 and 22.7), seed 4's 30 s metal error fell 975 -> 250,
  but seeds 2-4 lost economy (mean trade 0.43 against od49's 0.57) and the gate's game was lost at 27:16 with the Bot Lab
  idle at 4:14 (22 energy in store, -141/s). Reverted.
- Owner, 2026-12-17: "not sure why you are reformulating the energy formula every day 10 times for 6 weeks". The energy
  forecast is frozen; its present draw matches the engine's (`[ANV-SIM] now flows` against `use` one sample on) and the
  helpers' boost is in it.
- What remains is the opening itself (od49 seed 2 against the 3 same-map winners 57d1df6a, 18a2046b, ea25036b):
  - third extractor at 2:47 against 0:31-0:52; 3 extractors at 3:00 against 5-6;
  - a Bot Lab at 1:06 against a Vehicle Plant at 1:09-1:21, chosen at f=2 by 0.3% (`armlab:259002` against
    `armvp:258170`) and kept for the game;
  - 5 Construction Bots and a Flea by 3:16 against 1-2 Construction Vehicles and 10-20 Rovers; 6-7 builders at 3:00-4:00
    against 3-4; army 21 at 3:00 against 186-380.
  - The winners' Rovers killed 342-2,248 metal (`dmg`), mostly the other side's Rovers and Blitzes and a few extractors.
- Across od49 seeds 0-4 the largest losses are to Goliaths, Catapults and Banishers (tier 2), while we build 49-84 Light
  Laser Towers, 48-105 Energy Converters and up to 62 Construction Aircraft.

## 2026-12-17: the anti-nuke (Citadel) ported, and a reclaim's yield counted only for the builder that lives (sims od46-od48)

- **The anti-nuke** (from the worktree's `jobs/antinuke.rs`): a nuke of theirs is known by its first landing
  (`[ANV-NUKE]`, a weapon the engine calls targetable) or a silo seen; the Citadel is weighed on what it covers. Replayed
  on v1a68 the first landing is read at 39:06 and every pick before it reads `nukes=[]`: the silo was never seen, so a
  Citadel stops only the second nuke until scouting finds silos. In memory (od46, seeds 0-4) no nuke is built, so it
  neither helps nor harms there.
- **Farks killed on reclaim walks**: in sim seed_od46_1, 61 Farks (12,810 metal, 23% of our losses) died, 54 with a
  reclaim as their last order, most 15-25 s out of the lab, walked from home past their Goliaths and Banishers on our
  half toward wrecks at x 4000-4600. The pick priced the walk (`way=0.92`) but counted the wreck's whole yield as if the
  dead Fark took it. od48 counts the yield for the share the builder lives (`v = v0 x (1 - risk/stake) - risk`); the
  risk's parts are now in `[ANV-RECLAIM]` (`site= way= met= turn= fire=`).
- **Seeds 0-4, od46 against od48**: trade 0.39/0.33/0.33/0.46/0.34 (mean 0.37) against 0.61/0.58/0.28/0.43/0.42 (0.46);
  results L L L limit L against limit L L limit L; Farks lost 77 of 83 (seed 1) against 2 of 12.
- Next by metal: the Platypus (armamph) in seed 2, 7,280 lost for 220 killed, mostly to Catapults and Tremors. It is
  picked on its health in the square law and on raid value, and its record barely moves: 0 destroyed for 654 lost
  against Tremors reads 0.80, because the prior is one of *their* units' cost.
- **od49**: each side of a pairing's record against its own prior (destroyed over one of theirs at the forecast, lost
  over one of ours). Platypuses now read `did=0.57[corban:0.33:0/613]` after two lost instead of 0.92. Seeds 0-4: trade
  0.45/0.35/0.30/0.44/1.32 (mean 0.57 against od48's 0.46); limit, L 50568, L 57347, limit, limit (od48: 2 limits).
  Still open: the Platypus is made on its forecast before any record (`armamph=4.788 n=1 raid=476` at f=31606), and
  Goliaths and Catapults are the largest killers on every seed.

## 2026-12-17: ten real games on b0d7e54 (v1a59-v1a68), 2 won; the dearer energy route gated

- **Batch** (Armada against Cortex BARb hard, Comet Catcher Remake 1.8, installed without a gate stamp on the owner's
  order): v1a59 loss 39:57, v1a60 loss 32:05, **v1a61 win 35:45**, **v1a62 win 41:34**, v1a63 loss 32:14, v1a64 loss
  31:38, v1a65 loss 32:43, v1a66 loss 36:12 (two nukes, no Citadel), v1a67 loss 32:21 (Tzar, trade 0.24), v1a68 loss
  41:44. Spectator notes in `docs/spectator/`.
- **Against the 3 same-map winners** (`vs_winners.py --map`, the 10 games): first armed unit at 483 s against 96 s
  (gap 15.2 spreads), 6 extractors at 5:00 against 10, the metal store empty at 3:00-5:00 against 120-217, army 31
  against 341 at 3:00. The opening is the top gap; late we are above on metal, energy and army income with extractors
  half theirs (v1a68 38:00: 13 against 25).
- **Energy mix** (deep capture): v1a62 163 Solars, 73 Advanced Solars, 13 Fusions; v1a64-v1a66 42-59 Solars and 0-1
  Fusion where Cortex had 2-6 Fusions by 17:00-27:00. Cause: a surplus energy was priced at the converter's metal at
  face while costs were at the metal's price (p_m up to 6.21), the Fusion's surplus undervalued ~6x (v1a67 `energy:armfus
  cost=21100 v=-23260`). od44 prices it at `floor_v` (the converter's metal at p_m).
- **The `dear` gate** (owner: "add a new hard gate around this efficiency, chosing the less efficient route triggers
  it"): any `[ANV-DEAR]`, an energy producer ordered where a builder of ours could put up one giving an energy a second
  for less metal (energy at the converter's rate, at face). In memory on od44 it fired 131 times: Solars where the
  Advanced Solar gives it for 5.45 against 7.75 from 1:24, Advanced Solars where the Advanced Fusion gives 3.63 from
  17:00. od45 skips the dearer producer in `job_energy`; being measured.
- Open, by metal lost: Tzars unanswered (v1a67 20,613), the lab built in a lab's door four games running (v1a64-v1a67,
  od43c's lanes not yet measured), nukes unseen (v1a66, v1a67), leanness 71,331 calls a minute (v1a67), the opening.

## 2026-12-17: the raid's stake, hunts kept till an event, and the lab's constructors timed from its spending (sims od25-od29)

- **The raid's near stake** (`army::raid_ctx`, `raid_takes(.., opposed)`): what our commander and towers keep from a
  raid is what it takes unopposed less what it takes past them. Read as "everything it does not reach", a Hammer
  (speed 46) read `raid=268` for guarding buildings no Instigator (85) ever came near; 25 Hammers sat at home while
  Instigators killed 10-25 extractors a seed (od26). After: Hammer `raid=22`, Pawns chosen for the raid (`raid=2319`).
- **Hunts kept until an event** (`Army::hunt_seen`): a hunt is weighed again only when the units of theirs in sight on
  our side change, or a hunter dies. Weighed every round, one Reaper was hunted by 11, 15, 10, 17 ... 13 units in 15
  rounds, 1,086 hunters taken off against 44 raiders killed, 12% caught (od27 seed 4).
- **The lab's constructors from when it spends** (`econ` order search, `expand`): the constructors an early lab makes
  for the open spots are paced from the mean second of its spending in the run (`stood` against `built`), not from its
  finish. Paced from its finish, a Bot Lab beside one Solar won the plan by 73 of 263,317, made Fleas till 1:34 with
  every other unit unpaid for energy, and its 6 Construction Bots waited on metal: 2-4 extractors at 3:00 against the 3
  same-map winners' 6-8. After: extractor, extractor, Solar, Solar, radar, lab at 1:00-1:06.
- In memory (4 seeds each, v1a35 tape, 36 min): od25 0 wins; od27 0 wins, 1 to time; od28 0 wins, 1 to time; **od29 1
  win** (seed 4), 1 to time, 2 losses. Extractors at 10:00: 25-33 (winners 24-28).
- Open: after the lab the commander builds Solars into a full energy store with metal at 0 (od29 seed 2, 1:23-2:44: 5
  Solars, `energy got=35830` against `mex got=35395`); the Bot Lab still beats the Vehicle Plant by 0.3%.

## 2026-12-16: their start ruled out unseen, a commander remembered forever, and the trade counted (sims jq-js, no real game yet)

- **Start rule-out** (`army::look_holds`, `Brain::rules_out`): a look rules a start out only when its sight held the start
  with its commander's whole build reach. Read as sight plus reach, sim jq3's look 670 from their start with sight 635
  ruled it out unseen; their base was read at (5403,1483) from 5:32 to the end and the army fought a Light Laser Tower's
  300 shots on the way (31,477 lost, 11,756 killed). A look that saw a lab near the start keeps it open, in the base
  reading and in its log alike.
- **`ruledout`** (stop gate, `[ANV-RULED]`): a ruled-out start within build reach of where their commander began.
  Batch jr (the fix without the lab rule in the log) fired it at 19:13 and 19:23 in jr4 and jr0, where their Vehicle
  Plant stood 425 inside the look; the log now tests what the base reading tests.
- **A remembered commander ages**: held at its last-seen spot, jr3's army marched to (5212,1397) at 8:08, 11:58 and
  13:08, where their commander had built at 5:08; it stood at (6496,608) and beyond. It is now a target there only
  while `Enemy::uncertainty` stays within the attacking body's sight.
- **`tools/trade.py`** (in `overview.py`): the trade by metal, lost by kind and by killer, killed by kind; units killed
  as frames counted apart by number (9 Bulldog frames had read as 9,000 lost in jq3).
- Batch jr: jr0 win (1.16 killed per metal lost), jr1 STOP unfinished 13:11, jr2 36:00 (0.43), jr3 loss (0.39), jr4 win
  (1.21). Stop gates still fire in every game: stall, spill, duplab, noradar.

## 2026-12-13: a hard gate on unfinished builds (no real game yet)

- **`unfinished`** (game.rs `count_open`, `stop_gates.py`, the sim): a 4th build order to one unit inside a game minute with
  none of its buildings finished ends the game. 3 is the longest such run of the 17 1v1 winners in
  `runs/replays_deep.db`. Judged backwards: 0 of the 17 winners break it, 325 of our 337 captured real games do.
- First catch: sim unfin1 (self-play from v1a35's tape) stopped at 6:02. The commander was sent to a Solar at three places in
  58 s, its order twice read as dropped, and pulled off it by a rescue and a fight; none was built. Cause not fixed yet.

## 2026-12-12: labs, the energy answer and the world's metal rounds (sims rd10-rd16, no real game yet)

Each change was checked on three 30-minute games from the gate's tape (v1a35). The hosted BARb makes every run differ.

- **A lab's own ground** (site.rs): a lab being built keeps its body at its facing and its door lane, so no building
  lands in its yard. Our unfinished lab frames are added to every decision (`with_threat`).
- **The energy answer first** (rd10b, 12:46 stall): with energy decided short and a producer leading, no rider (a
  tower or a radar) is taken in the answer's place.
- **The rescue walk prices its route** (rd11b, lost 27:34 with our army 5-9 times theirs): the commander walked to
  save an extractor through a Toaster's reach that had killed 8 of ours, and died. The rescue now adds `com_risk`'s
  price (`walk=`).
- **Metal thrown while energy is short** (rd12a, 1,005 metal in minute 8): the both-short decision also weighs the
  Construction Turret while metal spills.
- **The assist takes no share of the energy answer** (rd13b, 7:20 stall): the commander and a Construction Turret
  left for the Bot Lab's Warriors on `eFree=86` against their 368 energy a second, over a Solar that answered "energy
  and metal short". While the round answers an energy shortage with a producer (`answering_e`), a lab's helper is
  valued on the energy nothing else draws.
- **A throw is answered only as far as a job spends it** (rd14b, 47 labs, 40 of them in 20:00-30:00, none lost): a
  job worth less than nothing was carried out whenever its loss was below the whole throw. The Aircraft Plant that
  would make nothing (`v=-595 ... made=0`) went up against 3,401 energy thrown. Each job is now credited with its own
  metal and energy cost, up to the throw.
- **The world shares a metal shortage in the engine's rounds** (play.rs; rd15b 19:38, rd12c 19:25, rd15a 18:33):
  - The world paid metal to the oldest builder first, with energy at that share. The Advanced Solars' builders drew
    3,391 energy a second on 188 metal, where the forecast drew 2,230, and the store went 4,751 -> 10 in 3 s.
  - The engine checks both inputs at once (`AddBuildPower`). v1a51 1:00-2:00, with metal at 0, paid 0.34 of the metal
    pulled and 0.35 of the energy (0.73/0.75, 0.38/0.40).
  - A metal shortage now goes through `cycle_paid` as an energy shortage does.

Still open, largest first:
- **Army trading** (rd13a: 50k metal lost against an army of 8-13k; the base overrun at the end).
- **A late energy dip the forecast swings over** (rd16c 18:20: 1,697 of 2,631 income in upkeep; the forecast 0 to
  6,544 by turns, with many builders taking jobs each second).
- **The composition stop at 10:00-14:00**: Falcons, or the tier-2 lab's first units.

**`noradar` now reads at 3:00** (owner, 2026-12-12: "move the radar deadline to 3:00"). The Changes G-I game's first Radar
Tower (done 2:37) now passes it.

**Two stop gates contradict the same-map winners.** I left both as they are, for the owner's word:
- `noradar`: none of the 3 same-map winners had a radar by 2:30. Their first 18-21 buildings are extractors,
  Solars, a lab, Rovers and Sentries.
- `duplab`: the same-map winners put up a second Vehicle Plant at 6:42-13:30.

The install gate on Changes G-I (`runs/gate_ch14.txt`): comment gate, build and the 30-minute game pass. **Won 16:34**
against hosted BARb. Nothing stamped. What still refuses:
- the stop gates: `noradar` only. The first Radar Tower was done at 2:37, 7 s late. The commander's plan put two extractors
  (walks 28 s and 36 s, v=47091 and 27568) before the radar (v=24944, `radar first lost`). The 3 same-map winners built no
  radar by 2:30. The owner's word is needed.
- the ratchet: `decide` 5. Radar Towers below nothing as riders were 28 of these, and Solars below their risk at
  `short=0.8` (f=6211). `swing` 2: `[ANV-ARMY] field=`, where `t_hold` jumps 116 to 328 inside 30 frames with the
  decision unchanged, and `[ANV-EUSE] rest=`. Also `noradar`.
- perf_check on v1a42 to 21:00: calls a minute up to 75,555 against the 15,000 bound, over in 17 minutes. The most
  called parts were `walk_len` 4,022 at 14:00, `rd.com` 3,160 and `cv.spot` 2,883. This was there before this stretch.

## 2026-12-11: the churn and redecide gates in memory (sims ch3-ch10, no real game yet)

The owner's two hard gates (at most 10 orders to a unit a game minute; no decision again inside 10 s) ended every
in-memory game until each sender of orders to a unit went through one held path. The gates, run backwards
(`gates_back.py`), fail 331 of the 336 real games that have an order record.

- ch3, 4:39, the commander: safety's rescue walked, was dropped and picked anew by turns. A rescue's walk and target
  now stand 10 s (`rescue_at`).
- ch5, 12:06, a Hammer: the army re-sent the same place every 10 s, and micro flipped its aim between four targets
  in 135 frames. Now no place within the unit's reach of the last is sent again while it walks there, and micro
  keeps an aim 10 s.
- ch6, 12:55, a Warrior: the chase and micro set its aim by turns. Every aim now goes through `Brain::aim_unit`
  (hunt, raid, safety, micro), held 10 s from the last.
- ch7, 10:44, the commander: safety walked it at a foe three times in 30 frames, then stopped it twice. Safety's
  moves now go through `army_move`'s hold, and a stop goes only to a unit with an order (`stop_unit`).
- ch8, 12:57, a Warrior: the rejoin sent the army's middle to a member standing at its own place, and the
  formation sent its place back. The rejoin now uses the member's place.
- ch9, 16:31, a Resurrection Kit: 11 single-wreck reclaims of 32-62 metal. With nothing that pays, one area reclaim
  now clears the field round the wreck (modelled in the sim; rocks and trees not).
- ch10 wins at 12:58 with no churn or redecide stop. Two stop gates still fire:
  - `spill` at 8:00 (75 metal; the store full with the tier-2 lab held "energy 9 short at 36 s" while energy
    overflowed too);
  - `comp`: Falcons, 8% of the army. They answer BARb's Aircraft Plant at 0:50 and its 47 Shadows, which the 3
    same-map winners never faced.

On the gate's own tape (v1a35), the in-memory game is not the same from run to run (the hosted BARb), so each fix
was checked on two or three runs:
- gate sim, 10:28, a Blink: it took the nearest point of their box every 3 s. A look is now picked only if its
  flight is worth its share of the minute (6 s an order), and one decision queues a route of looks as a player
  shift-clicks one, the whole route's flight against its orders (ch16h, 21:42: a short first leg had made 3 orders
  in 14.6 s).
- ch11 played 30 minutes without a stop but lost army metal 2.6:1 while far ahead. A loss line now names the killer's
  kind (`[ANV] lost <name> t= by=<kind>`).
- ch12-ch18, the commander: the same job sent twice, 15 frames apart. The causes:
  - a reclaim read as gone was weighed at the next slow update (now after 10 s);
  - a foe walking in was news at every slow update (now once per 10 s a builder);
  - an idle meant for the order before cleared the job just given. Only builds were protected; now any job, while
    an order is on its way or in the queue. In memory the finished build's idle comes a command update late, as
    in the engine.
  - a rescue's end stopped the commander, and the pick's order came on top 15 frames later. The stop now goes only
    when the pick finds nothing.
- ch18a-c win at 23:08, 19:29 and 12:07 with no churn or redecide stop.

The gate's own run (19:52) then went 30 minutes without a win: 412 m/s against 12, and 62.9k metal lost against
24.5k killed. Ranked by metal:
- Punishers, 102 kills, and 107 more by guns unseen. A building heard by its shells was placed at the middle of
  its reach round the hit, 400 from it, while the guns stood 1,300 away. The army attacked the empty middle for ten
  minutes. The shot's direction (the engine sends it seen or not) now narrows the ghost to the line toward the gun.
- hr1b, a Punisher on radar at (6064,736): 178 kills in 15 minutes, never aimed at. A member that can't fire now
  walks to its own reach of a known gun that outreaches it, as it already did toward foes in its flat range.
- The commander's churn (hr2a/c, 6:30-6:45): a fight's end stopped it a frame before the pick's order, and an
  order sent just before the event of the order before (a build done) was read as arrived, so the idle with it
  freed the new job and the pick sent it again 15 frames on. 24 such pairs in 12 minutes, now 0.
- hr4a-c win at 15:15, 15:04 and 23:37 with no stop.

The gate's next run (2026-12-11) went 30 minutes unwon again, this time on defend with our army 6.6 times theirs.
The causes, by metal:
- The attack priced their 8.8k army raiding our base for the whole round trip (`home_lost` 116k-186k) as if our 58k
  army never came back. The attack now also weighs turning back to meet the raid (`back=1` in `[ANV-ATT]`) and takes
  the better of the two.
- rb1a churned a member at 9:38: the army's moves and micro's re-aims landed on one unit, 5 aims in 30 s. An aim now
  waits out the 10 s redecide like any other order.
- rb1c churned a Construction Vehicle at 15:59: six reclaims of 12-30 metal wrecks. A reclaim over a paying job is now
  one area order over the wrecks nearer than the map's own features.
- rb2a lost at 27:22. The sim's Fortitude anti-nuke shot our commander dead: the sim read an interceptor as a gun.
  `defs.rs` now reads `WeaponDef_getInterceptor` and zeroes its damage to units (the Brain no longer counts an anti-nuke
  as a tower either).
- The third gate run: 49.4k lost against 30.1k killed by 29:00. 53 of 135 dead at 13:20-17:00 were Falcons, our
  fighters, led into their laser towers in front of every attack. `form_up` placed each member at its ground reach from
  the target, a Falcon's being 0. One that can't shoot ground now stands behind the deepest row that can.
- rb4a-c win at 14:59, 20:44 and 20:10 with no stop.
- The fourth gate run hit the churn stop at 13:17: the commander's rescues of extractors 48 s away and the build pick
  took turns, each holding only its own orders for 10 s (11 orders in 58 s). A new rescue, which saves a building and
  not the commander, now waits until the unit's last order from any part has stood 10 s. gate.py now names a hard
  gate's stop instead of "no end".
- rb5a-c: no stop; rb5b and rb5c win at 16:10 and 29:39, rb5a unwon at 30:00 (167 m/s against 64). Laser towers stay
  the largest killer (Heavy Laser Tower 141 kills, Light Laser Tower 100).
- The fifth gate run went 30 minutes unwon: every attack from 16:40 went at their commander as if it stood still, and
  it was never caught; 52k were lost under a Punisher. Their commander now flees the army at its own speed in the
  attack's weighing, like any unit of theirs.
- 17 builders were sent to one Solar in 350 frames, 14 of them standing at f=19800 while the energy forecast counted
  each one building it. A claimed site (`claims`) is now off the site search too, not only off the wall test.
- rb8a held 676 of 1,086 big-army ticks with 70% of the army waiting. `army_move` may hold a move inside the unit's
  10 s, and the form-up then recorded the place as sent anyway, so the wave's slowest member was never sent again.
  `army_move` now says whether the unit carries the walk, and only then is the place recorded.
- rb9c lost at 22:38: metal short with the near spots taken, the commander was sent to the only extractor left, in
  their base, at `v=-435489` against a gap of 2,253, and died there. A job carried out as the least bad must now lose
  less than the gap it closes, as it already had to lose less than the throw it stops.
- rc0b: 777 of 999 big-army ticks mostly holding at 3-5 times their army. The tower crossing held its members by
  tower; a member last for one tower and not for another held at the second's edge, and the first waited for it
  forever. All towers are now one front: the last member bound walks, the rest wait for it.
- Gate run 7 churned a Resurrection Bot: 11 area reclaims of radius 96 (its build reach) on wrecks 100-900 apart. With
  nothing that pays, the circle now takes the whole field short of the nearest armed foe's reach.
- rc2a: 138 Banshees made, 84 dead to Slashers, ~4k destroyed for 24k lost, and the lab's record read `did=1.44`. The
  record averaged each pairing's ratio, so kinds that can't shoot air outvoted the one that kills it. It is now the
  ratio of the sums (metal destroyed over metal lost against the mix).
- rc3a-c: rc3a and rc3c win at 15:43 and 16:05; rc3b is unwon at 30:00 (26.8k killed, 70.3k lost). Gate run 8 won
  at 14:04 but hit the `spill` stop at 7:00 (168 metal). Three Construction Bots walked 2 minutes across the map to
  reclaim 30-60 metal rocks while energy was short and no Solar job was found (open).
- Gate run 9 churned on the Advanced Bot Lab's claim: a building placed over a claimed site left the claim standing.
  A new building now voids the claims its body overlaps (`[ANV-CLAIM]`), and the lab sites with them. A job with no
  site or no price is now logged (`[ANV-BELOW] no job of: kind:nosite|:unpriced`).
- rc4b churned the commander at 8:20: safety's fight against two Grunts raiding 1,000-1,300 away and the build pick
  took turns (11 orders in 47 s). A fight now stands 10 s from its order, and a new fight waits until the unit's last
  order has stood 10 s. A walk out never waits.
- rc5b churned a Construction Bot at 28:24: its plan sent it "back to its frame" at the planned site, 32 elmos from
  the frame itself, and the order was refused 10 times. The plan now goes to the frame's own position.
- rc6b churned a Construction Aircraft at 15:29. It put up 8 extractors under a known Punisher (reach 1,245) and each
  was killed. A spot's tower cover was asked of the builder, which a gun that shoots only ground can't hit. It is now
  asked of the extractor; the builder's own cover still decides only its own risk.
- rc7a/rc8a-c win at 22:25, 29:15, 20:27 and 19:15. rc7b is unwon at 30:00. rc7c lost at 23:43: the commander chose
  to fight six Rockos with `taken=2474` against hp 2,680, read "stay, wins=false" on every look after, and its fight
  order walked it 300 elmos on to where a Toaster it never saw (1,390 off) killed it. A fight the look no longer wins
  now ends there: the unit is stopped and freed for the pick.
- rc9c wins at 11:00; rc9a and rc9b are unwon at 30:00 with no stop.

## 2026-12-10: the 8v8 crawl, and the perf gate that missed it (g8v8b, no winner, stopped at 22:51)

Owner: "you dont mind that the \"running\" game is completely fucked? despite your stupid smartass perf gate". The gate
replayed only the 1v1 tape (`runs/v1a42/g00:0`). g8v8b crawled live, and its own tape shows why (t0 replayed, to 22:00):
- before: worst frames 100-255 ms; `army.raidp` 1.3-3.6 s of AI a minute; 33,887 start walks in minute 1.
- `raid_party` weighed every leg of a raid by tick points against every armed foe. Now each foe is first tested
  against the box of the legs, then by its distance to the segments (`seg_dist`). A party is skipped when even its
  ceiling (`worth / (time to walk + time to shoot it down)` less its least body) can't beat the best found:
  `army.raidp` 3.6 s -> 0.3 s a minute.
- `raid_paths`: an empty walk kept after their base moved, and a shut trunk's paths, were walked again on every move
  (14:33, 19:18: 37-41 of 55-60 empty, frames of 194-216 ms). Both are now kept until a building lands near them.
- `their_times` (the start search's view of each side) was worked out again for each ally's marker: it is now kept per
  input for the process (`THEIR_SEEN`), as the start search is, and read off the walk field without filling the walk
  cache. Minute 1 now has no part at 13,000 calls.
- After: the slowest frame is 158 ms at 15:00 (26 new raid path walks under the tower job). The other worst frames are
  42-64 ms (`tower` raid paths, `lab.cv`/`cv.wrecks`, `army.raidp`). Still over the 33 ms line.
- **The gate now replays the 8v8 too** (`tools/gate.py`: `perf_check runs/g8v8b/g00:0 --to 22:00`), so no install
  passes until those frames are under the line.


## 2026-12-10: the jammer's circle (v1a52 measured, no game yet)

Owner: "you can see the fucking red circle and know exactly where the jammer stands based on the size of the radius".
Measured on v1a52's deep capture (`ours-v1a52`), our losses under our radar to a killer we neither saw nor heard:

| killer stood | losses | metal |
|---|---|---|
| inside a jammer circle we had seen | 68 | 11,946 |
| outside every jammer | 27 | 6,610 |

- One Castro (#28536, 105 metal, done 22:07, seen 22:33, alive to the end) hid 81 losses worth 14,310 metal (4,984 by
  23:59, 12,640 by 28:59); 65 of the 68 victims stood outside the circle, a median 660 elmos from their killer (Goliath
  27, Banisher 19, Diplomat 13, Reaper 6). It was in our sight about 50 times in 10 minutes and weighed as a target once
  (`defend of 1: coreter#28536 v=-287`): the attack had no term for what a jammer hides (the pulse's prior: ~200 metal).
- Bounding an unseen foe's whereabouts by a known circle (the other reading of the remark) fits 8 kills (1,610 metal):
  a detail beside the 14,310.
- Change: each loss to an unseen killer within a known jammer's radius plus the killer's reach is charged to that
  jammer (`World::jam_hid`, kept until it dies; `[ANV-JAM]`); the attack, the raid and the pulse value it at that metal
  per second known over the time they need to rebuild it (`hid_worth`). A circle under one radar cell
  (`Defs::radar_cell`, from `Mod_getRadarMipLevel`) jams nothing and is not charged. Replayed on v1a52: the Castros
  reach worth 2,900-4,500 by 28:30. At 24:55 the attack lists Castro #9089 (taken=7,359, v=45), where the old code did
  not list it; it still chose an Extractor and an HLLT ahead of it, because the towers by the Castro make the loss
  large. A Castro is a vehicle, so it moves with their army. Whether the army now goes for it is for the next game. v1a52's tape
  has no mip answer, so its replay still charges a Dragon's Maw (radius 8); real games and the sim answer 32.

## 2026-12-10: v1a52 LOST at 32:44 (streak 0); eyes and the Juno; the owner's 7v7 lag (team games share the map's work)

**v1a52** (code 8061a7b, spectator note `docs/spectator/v1a52.md`): lost at 32:44, commander killed by a Tzar. Metal
lost 104,822 against 12,079 killed. Faults by metal: their heavies took 76,000 of ours (21:00-32:44); a held intercept
lost 21,649 in one minute (30:00); no army 6:00-12:00 while metal banked; 1 extractor before the lab, 26 lost while
the army stood at home. Knowing: `bases=0/1` all game, `guessed=46459 seen=9713` at 26:00: every scout was an army
member walking the road.

**Eyes and the pulse** (owner: "stop fucking estimating and start scouting ... you havent built a single juno yet";
"JUNO + RADAR HELPS YOU SEE"):
- The Air Plant had no site (its units fly, so it has no ground: `[ANV-LABSITE] search armap ... none`), so no Blink
  could exist. It now searches one facing (gate perf: four facings were 4 ms at 1:00 of v1a42's tape).
- An eye (moves, sees, no gun, builds nothing) is sent, when made and each time it stops, to the point of their side
  looked at least lately per second of its flight (`[ANV-EYE]`).
- The Juno: its gun is fired by hand, so it read as unarmed and no job weighed it. Job kind `pulse` now weighs it,
  and the pulse fires when a blast is worth its shot (`[ANV-PULSE]`). Open: on v1a52's tape no known target of theirs
  was worth the 207 floor (`[no aim worth its cost ... best=...]` now logs the best blast): their radars and jammers
  must be seen first, so the eyes come first.

**The owner's 7v7 on All That Glitters lagged at once.** Three causes, all ours:
1. A lobby's `Random` side: the script still says `Random` before frame 0, so no commander was known (`ourCom=-`), the
   start was sent to (0,0) and the ground was read on frame 1. Fixed: `Game::team_side` reads the side the engine drew.
2. Each of the 14 Anarvas built every move type's pieces of the map itself (`walk_pieces=941/6` each on frame 1).
   The engine loads the library once per process, so the pieces are now made once and shared by every AI on the map
   (`ground.rs` `SHARED`, kept by what they rest on).
3. With the commander known (fix 1), a headless 7v7 (`runs/g7v7a`) showed the first AI of each side spend 35 s before
   frame 0 reasoning where the other side starts: from their box, their side was their commander alone (no fighters,
   no constructors), so ~190 places read as ours and every candidate's route search weighed them
   (`[ANV-THEIRSTART] ms: theirs=34850 ... start_route=33460/690`). The box now has their fighters and constructors
   from its nearest point, as a known start has: `theirs=1081`, the same guess (the same seven starts, the same start
   sent), and the 1v1 on v1a42's tape unchanged.
The perf gate checked only a 1v1 on Comet Catcher; a team game on a big map is now recorded to be checked too.

## 2026-12-10: v1a51 LOST at 36:15 (streak 0); a party pays for its time away; a hold ends past its forecast loss

v1a51 (73fdf3c, Armada against Cortex, Comet Catcher Remake 1.8) lost at 36:15 after 27:16 in v1a50. We killed 22,611 and lost 107,089.
Under the 3 same-map winners on economy and army 2:00-11:00, level 12:00-14:00, then our income held at 55-90 to 34:00.

Faults by metal lost (the spectator's capture, docs/spectator/v1a51.md):
1. **Their heavies unanswered: 72.2k.** Catapult 24,611, Tzar 22,450, Cataphract 8,310, Banisher 7,474, Shiva 5,207, Karganeth 4,154.
   The two Catapults were on our radar (`blind`: 89-100%) and read as `corcat` by their weapon from f=48460. The hunt
   weighed them 696 times and skipped every one: `[ANV-SKIP] #17949 ... n=2 of 28 save=15962 loss=756 held=82092 t_kill=168`.
   Each member's worth in the body was charged over the raider's whole time to kill (`per_s * t_kill`), 160 s for
   an artillery piece, while the other price was charged only for the time away (v1a47). **Fix:** both are charged
   for the time the member is away (`away = (t_meet + t_u).min(t_kill)`). The decision replay of v1a51 (leaves the tape at
   13:12, approximate past it) sends posts on the Catapults: `#17949 at (1216,1856) n=3 of 15 save=65403 loss=88 held=60401`.
2. **Intercepts into far larger forces, kept by the hold: 23,916 in 60 s at 33:40** (`intercept (896,688) n=28
   ours=9635 enemy=54571`). Each look read `held: ... none of ours lost`: the hold compared only the count of units, which
   the labs kept up. **Fix:** the hold keeps our lost metal at set-out (`World::lost_m`) and the loss the square law forecast then (the body's metal x (1 - sqrt(1 - (theirs/ours)^2))), and ends once more is lost. Ended on any loss, the gate game in memory reversed 11 times in minute 11.
3. Extractors lost while the army stood home: 9,170 (open).
4. Rocketeers 90 made (10,800) for 1,875 killed, `did=0.20` and still made (open).
5. Labs and the Fusion lost: 13,850 (open); no second Fusion weighed (`nosite=armfus` from f=34576).

Change 1 of v1a50 (their income) acted: 24:00 read 162.6 against the truth 249.3 (v1a50: 70.8 against 210.8); 7:00-13:00
now reads 2-3x high from `com=` (open).

## 2026-12-10: v1a50 LOST at 27:16 (streak 0); their income counts every constructor and the extractors they upgrade

v1a50 (Armada against BARb hard Cortex, Comet Catcher Remake): the commander was killed by a Tzar at (1230,2528), 27:16.
We lost 45,952 metal and killed 5,326; at the end their army was 29,875 against ours at 2,810 and their income 272 against 66.
Faults by metal lost (spectator `docs/spectator/v1a50.md`):

1. **Tier-2/3 vehicles met with tier 1: ~35.7k** (Tzar 19.6k, Tiger 5.4k, Banisher 5.1k, Shiva 4.4k). The cause is in
   their income: `inc=70.8(seen=47.9 com=70.8)` at 24:00 against 210.8 true (harness `mex=43/12 con=27 fus=3`). The
   claim chain walked their commander alone and stopped at the last tier-1 spot. Their army read 7,718 against 13,485.
   **Fixed:** the chain walks at the pace of every constructor of theirs known (seen or killed), and, from the first
   thing out of their advanced lab seen or heard (`Brain::their_t2_at`), goes on upgrading the spots it claimed to
   their best extractor. Replayed (`decide`), their army read vs the truth: 9:00 1,502 / 1,630; 12:00 2,798 / 3,020;
   24:00 12,355 / 13,485; 26:00 15,934 / 22,285. Before the fix it was 7,718 at 24:00. Their income still reads 126 against 211 at 24:00
   (their three Fusions and converters are not counted).
2. **35 Crocodiles (9,450) stuck by the Hovercraft Platform**; open.
3. **Metal banked at 4,000-5,244 from 20:00.** Correction of my reading in chat: it was not a missing lab. Energy bound
   (`pE=0.079`, labs 508 e/s, constructors 454), and the Fusion was weighed at home and refused: `short=0.0` in its own
   value while the same builders' DECIDE read an energy gap of 3,328. These two views of energy disagree; open, next.
4. Raiders ~7.6k (36 extractors); their towers ~3.5k; the commander's `leave` to the home point inside the Tzars' reach; open.

The gate game in memory then flipped intercept / defend 10 times in minute 15 (the rest, n=11, at (2816,2928), nothing
new between looks). **Fixed:** `Army::held` keeps an intercept set out against a bare defend until an enemy event; it may
still turn to attack or raid.

## 2026-12-10: v1a49 LOST at 28:54 (streak 0); a group weighed whole; the anti-swing gate

Faults by metal (spectator `docs/spectator/v1a49.md`):
1. Their tier-2 push, 11,809: the mix read Sumo and Arbiter as 0, and our Advanced Bot Lab made only Welders (open).
2. Pyros, 10,552: 132 Pawns made, every one died (open, needs a gate).
3. Raids unmet, 7,125: every member was weighed as a lone walker against the fire, 35 Pawns read 642 (`force_of`
   now groups by kind and counts every member as a walker sharing the fire; replayed, ours=5661 against enemy=3762).
4. Our wrecks raised by them, 4,803 (open, needs a gate). 5. The second lab blocked while metal was banked, 5,597 (open).
6. The commander ordered to `leave` and not moving (open). The ghost-tower fix of v1a48 did not hold in this game: the
   ghost Guard's hits still landed past its range (open).

The army weighed whole and the rest after the posts now hold their choices apart (`Army::held`, one each): shared, the
rest's `raid` held the whole while it read `intercept`, 13 turns in a minute (the gate game in memory, 14:00). An
intercept on raiders already known no longer ends an attack under way (8:00, 10 turns on a 3% kill margin).
New gate `swing` (owner: "we need an anti-swing gate"), held at 0. The `reverse` gate reads one decision per subject
and frame (owner approved: a builder's `nothing short` / `carried out` was two states).

## 2026-12-10: v1a48 LOST at 29:31 (streak 0); the commander holds its own extractor; a front we lose is not walked to

Faults by metal (spectator `docs/spectator/v1a48.md`, `tools/local_mix.py`):
1. Brutes and Pounders in our base from 12:23 unanswered, 14,954: `[ANV-SKIP]` 93% `loss=inf`, `unmet` 47. A plain
   correction: deaaf27's post price (the front paid for the post's time away) did not get these raiders answered. Still open.
2. Metal banked and thrown with no lab, 10,494; the tier-2 lab not rebuilt after 17:39. Open.
3. Tzars, Banishers and Tigers, 8,721, answered with Januses and Maces. Open.
4. Opening: 3 extractors at 4:00 (same-map winners 7). Cause found: the commander's hold counted only *other* units at
   the site, so it read caught by one Incisor and every extractor about -40,000 (f=4561 `armmex@1184,1856
   risk=42791`). **Fixed**: the commander counts as a defender of its own site (`jobs/mex.rs`). Replayed, it builds 6
   extractors 1:55-3:37 instead of radars and LLTs.

Also in this step:
- the stance retreats only when home is safer than where the army stands (`army.rs`);
- a front where what meets us outweighs us is valued 0, since the retreat would leave it at once (16 defend/retreat
  turns a minute in the gate's game);
- a post where another stands joins it instead of opening a second (at / joined, 10 a minute);
- a ghost tower is never placed on a cell where a known tower of its kind stands (`corllt / gone`, 14 a minute);
- the order line logs its spill to the order's last job (`wm= ws= we= to=`). It changed no choice: the order still
  prefers a converter over the extractor at v1a48 f=4861. Open.
- `local_mix.py`: army composition in its local context, in `overview.py` and the README.

In memory (gate's game, 30 min): team 0 ends with 26 extractors, 10 advanced extractors, 6 Fusions and 21 Pincers;
RATCHET PASS. perf_check: the frame-1 opening search (81 jobs, 131 plans) measured 28-39 ms across runs on the same
code. That is right at the 33 ms bar, so it is open work: the opening search must get leaner.

## 2026-12-10: v1a47 LOST at 32:37 (streak 0); a post priced by its time away; a tier's lab paid from its share; the `unmet` gate

- **v1a47** (c2cd918, Armada against BARb hard Cortex, Comet Catcher Remake 1.8): lost at 32:37. Spectator:
  docs/spectator/v1a47.md. Against the 3 same-map 1v1 winners: level at 3:00; at 5:00 income 15.8 against 22.7,
  extractors 6 against 10, builders 2 against 6; at 10:00 income 27.2 against 54.8, extractors 11 against 24, army 723
  against 3,001.
- **The faults, by metal** (the deep capture): (1) Mammoths, 10,270 metal of ours in 47 kills; the lab's mix read them
  at 0 for 5:40 after the first stood (buildings of theirs seen 2,465 of 18,373 at 15:00; 28 scouts sent, 17 dead), and
  after their tier 2 the labs made 39 Pawns, 6 Welders, 5 Sprinters, 5 Maces. (2) The Experimental Gantry, about 7,600
  metal, begun 19:16 on `paid in 194 s`, 96% at the end, the store at 0 from 19:35 to 24:00. (3) Raiders on extractors:
  Fiends 6,398, Thugs 2,373, Grunts 1,893; 31 extractors made, all lost; 381 posts sent, 156 dropped. (4) Metal banked
  at 602-1,724 from 6:00 to 13:00 with 2 builders. (5) Out-ranged: Sheldons 3,800 (33 made, 2 died), an Arbiter 2,700.
  (6) The raised dead killed 2,728. (7) Thrown away: 8,203 metal, 148,315 energy, two converters all game.
- **Corrected, in plain words.** I wrote that the Gantry was built "against a tier 3 lab they never had": the Gantry
  *is* the tier 3 lab, ours, ordered on a guess that they could have one. And I called the raider skips a matter of the
  defend place: 53 of 55 refusals in minutes 3 and 4 were the front's whole price (`held=2142` against `save=1525`),
  charged to a party of one that was out raiding.
- **Fixed, this step.** (a) A post pays the front for the time it is away (`price_whole x (t_meet + t_u) / h`), never
  for the whole horizon, and no front is priced while the stance is attack or raid. (b) A new tier's lab is forecast
  paid from its share of the income (`lab_draw / (lab_draw + dem_m)`), not from all of it: the Gantry's 194 s was the
  whole income of 37.6 a second while the labs and builders drew theirs. (c) A lab helper whose help outbids every job
  skips the order search (the gate tape in memory, #6075: `sim`/`best` ten times a minute, refused by `reverse`).
  (d) The `unmet` gate: anything of theirs that hit ours and was then refused an answer, by no kind; v1a47 shows 5,
  the in-memory game 10 (there the fight itself reads as lost, `loss=inf`): work, listed.
- **Still open, by size**: the lab's mix blind to what is not scouted and Pawns made into tier 2; the Sheldon ball
  (massed, their accuracy stops mattering: the owner's point, for theirs and for a ball of our own); posts dropped and
  sent again in the same frame; metal banked with 2 builders; converters while energy spills; Lazaruses; the cloak
  emptying the store; the defend place alternating (244 changes in 1,221 looks).

## 2026-12-10: v1a46 LOST at 36:02 (streak 0), by my own change; the half turn; a building stands; the `notrigger` gate

- **v1a46** (d6e3220, Armada against BARb hard Cortex, Comet Catcher Remake 1.8): lost at 36:02. Spectator:
  docs/spectator/v1a46.md. Against the same-map 1v1 winners: below on both from 6:00 (income 22.7 against 34.1, army
  918 against 942); extractors 7/13/13 at 5/10/15 minutes against 10/24/25; income 33.8 at 10:00 against 54.8;
  builders 4 at 8:00 against 9; the army above theirs 14:00-18:00 (7,163 against 3,735 at 18:00) and on defend.
- **Correction, in plain words: d6e3220 lost this opening.** Its `gives` term closed a range gap at the speed
  difference from the first elmo. A Pawn (87, range 180) on a Grunt (81, range 215) took 5.8 s for 35 elmos, longer
  than a Pawn lives, so the army's strength read `ours=0` with 3 to 16 units from 2:43 to 5:23 (`gs_min` and
  `t_fight` in the billions). No raid, no attack: their losses by 6:00 were 43 metal; v1a44 (the tag) took 1,766.
  Set against the tag's code first, as the rule says: the tag had no `gives`.
- **The half turn** (`reach_parts`): what out-ranges must turn about before it gives ground; for `180 / turn_rate`
  seconds the gap closes at our speed, the rest at the difference. In memory (v1a35's tape, both teams): team 0 wins
  at 23:08, no army look with units and `ours=0` in 1,009.
- **A building stands** (`world.rs`): a blip read as a Construction Bot by its speed and then seen as an extractor
  kept that speed, was parked (speed 0 can reach no one) and walked off the map: `cormex#17555@(-10660,20438)`, the
  army's one target from 19:44 to 26:50. What cannot move is kept where it was read.
- **Gates.** `notrigger` (owner: "rules that dont trigger but should"): every log line the code can write against
  what the game wrote, with the book's last games of the same kind and of the other kind. `concept` also names a
  number of a part's own that fell to nothing and came back (it prints `[ANV-ARMY] ours=` on v1a46).
- **Open, by metal (v1a46's capture):** the army at home while larger, then dead there (19,382 lost 20:00-25:00,
  Mammoths killed 9,004 and none of 10 died); the lab after their tier 2 made Maces, Stouts and Platypuses (12,840,
  all dead) on one Mammoth believed where ten stood; 44 extractors made and 44 lost to Fiends and Grunts, posts
  dropped 165 times; 5,528 killed by our own dead raised against us, our Lazaruses raised nothing; 9,632 metal
  thrown away, build power used 40%; 1,854 lost to our own fire; the defend place still alternating look by look.

## 2026-12-10: v1a45 LOST at 28:37 (streak 0); the reach of a group, losses to unseen killers, the defend front's stake

- **v1a45** (60a6ccf, Armada against BARb hard Cortex, Comet Catcher Remake 1.8): lost at 28:37, the commander killed
  by a Tzar. Spectator: docs/spectator/v1a45.md. Against the same-map 1v1 winners: below on both from 4:00; no winner
  went past tier 1, they had won by 18:00.
- **The faults by metal.** (1) 43,082 lost from 17:00 to Tzars (15,423), a Shiva, Negotiators and a Banisher while the
  lab made 20 Welders (range 280) that killed nothing. (2) The army at home for 28 minutes. (3) Pounders 7,742.
  (4) Raiders on every extractor. (5) Metal banked, the advanced lab at 17:38.
- **Fault 1, fixed in the maths.** The reach share was a duel (one walker, one shooter, the target standing): now
  their shooters over our walkers, closing at the speed we have over them (`in_reach_n`). A loss to a killer never
  seen is booked to what out-ranges the kind (`did_rel`). A shot kills at most what it hits (`dps_reach`). `decide`
  on v1a45's tape: Welders after 16:40 from 17 to 0; Rocketeers 20, Recluses 16, Sharpshooters 4, Hounds 4.
- **Fault 2, the defend place and the body.** A front's stake counts what those there go on to and can kill
  (`o=`, `k=`, `s=` in the held log); a post prices the member it takes from the body (`Army::front`); a kept post
  meets its raider at the guarded building; a cloak stays for the whole walk; a walk out begun is walked.
- **In memory** (gate tape v1a35, 30 minutes, both teams): decision gate 35 faults (62 before), ratchet PASS, the
  army attacks from 5:11.
- **A claim corrected.** I had said the lab's record by pairing (`Brain::did`) would turn it from a kind that loses.
  It could not: it booked a loss only when the killer was a unit we knew, and the Tzars fired from past our sight.
- **Back and forth, each found by the ratchet on the in-memory game and fixed at its cause** (no gate loosened):
  - the commander between safety and the rescue on one Sumo (10 turns, 21:00): the verdict of a walk out is kept
    while the foes it left stand unhurt (`Brain::left_foes`);
  - the army between a front and home (11 turns, 20:00): a front costs what meets us there (`m=` in the held log),
    not its share of the threat;
  - the stance between attack and defend (13 turns, 12:00): the same 23 of ours read dps 1,057-1,408 look to look as
    a kind of theirs went in and out of sight and its spacing with it; a kind's spacing is kept from the look that saw
    the most of it (`Brain::spacing_kept`). `[ANV-WHOLE]` prints the army weighed whole while posts stand;
  - a Spy's cloak on and off (17 turns, 17:00): kept while one of theirs can have it in range before it reaches
    cover, the horizon the threat reads; the `off` line prints why.
  Also: the post's raider read at one place by send and keep (`raider_at`); unseen fire kept for the shooter's reload.
- **The gate** (`tools/gate.py`, 2026-12-10): ratchet PASS (work above the bar: concept 13, wrecks 4, banked 4,
  extractors 2, waste, stall, repair, radar, idle 1 each); perf PASS on v1a42, slowest frame 33 ms at 21:00, no part
  at 13,000 (the most 8,922). In that game we lose at 24:01 to our own brain on the other side.

## 2026-12-10: v1a44 WON at 18:37 (streak 1, tag `win-v1a44` = cbca0eb); a march keeps its choice; every game keeps its commit

- **v1a44** (cbca0eb, Armada against BARb hard Cortex, Comet Catcher Remake 1.8): won at 18:37, their commander killed by
  a Centurion. Against the same-map winners: under them on metal income and army from 4:00 (11.2 against 15.8, 432
  against 547; extractors 7 against 15 at 6:00); one of them had won at 10:06. Their economy was dead at 5:54 and the
  game took 12:43 more. Spectator: docs/spectator/v1a44.md.
- Faults by metal (spectator, capture): (1) about 10,350 never mined against the same-map winners 3:00-15:00: the first
  Construction Bot built an Advanced Solar for 130 s, own-half extractors `below nothing` at risk=1156 with their army
  reckoned 573 against a true 86; (2) 7,191 lost in 36 attacks into Guards and their commander, 49 of 90 begun on a
  forecast of losing more than they kill (`taken=10609` where their side had made about 3,000); (3) 3,026 thrown away at a
  full store, 361 `nothing short` lines; (4) 13 builders (1,550) kept at work until killed, repair 0; (5) 1,120 to raids,
  the seven Grunts at 18:00 with no post.
- Not tested: v1a43's largest fault (Catapults and Tzars unanswered). They stayed tier 1.
- Owner: "i bet you never had any t3 either". The record says otherwise for v1a43 (Experimental Gantry at 19:20, 48
  Marauders, 3 Razorbacks), and it is no better for it: the Marauder is the gantry's cheapest unit and nothing heavier
  was made, against Catapults and Tzars. v1a44 had none and needed none.
- Changed: a ghost goes only when its kind is seen where it can stand (`update_ghosts`: `corllt at / gone` 14 times in
  minute 8); no raid party to a building already under our guns (`sent / end` 11 times in minute 17); **a body on its way
  out keeps its choice until something happens** (`Army::held`: the gate tape in memory flipped attack/defend 14 times
  in minute 17 on a fight read won at keep=0.02 and lost by turns with nothing seen; v1a44 12:00 attack/raid 11 times);
  held 111 times in the in-memory game, flip 0, ratchet PASS.
- New gate (owner): `tools/swing.py` refuses a game on uncommitted code, writes `runs/<run>/code.json`, tags a win
  `win-<run>` and pushes it.
- Open: the `reverse` gate reads the scout's `end ... at` / `send ... to` from cell to cell as a reversal (v1a44 8:00); it is a
  walk onward, not a turn back. The gate is not changed without the owner's word.

## 2026-12-10: v1a43 lost 41:16; the posts stay on their raiders; `flip` and `reverse` refuse an install

v1a43 (ed74505+22d0ef3, Armada against BARb hard Cortex, Comet Catcher Remake 1.8): lost at 41:16. Against the same-map
winners' median: level at 3:00 and 4:00 (income 13.5/15.8, extractors 5/7), below on both from 8:00 (32.8 against 41.0,
army 1,212 against 2,843). Faults by metal, from the capture (docs/spectator/v1a43.md):

1. Five Catapults and eight Tzars never answered: 124,509 lost to them, 208 hit points dealt to the Catapults. **Open.**
2. Attacks on forecasts that did not come: 96,059 lost for 15,450 killed (68 of 144 begun with `loss` above `killed`). **Open.**
3. Kinds made that killed nothing: about 49,000 (Centurions, anti-air with no aircraft, 138 hovercraft builds). **Open.**
4. Buildings: 68 of 75 extractors; 23 to single Incisors (the owner: "you let 2 bots raid your southern metal extractors").
   The post of 2 of 33 on Incisor #1566 was let go 21 times (`all let go: the army whole goes out`) and sent again the
   next tick while it took four extractors 19:51-20:34. **Fixed:** the posts stay while the rest still goes out
   (`Army::out`); a guard is not sent where the keeping rule lets it go; a chase that loses is judged where it was sent.

- The `conflict` gate did not catch the attack/defend alternation: it names only a building of ours reclaimed while one
  is ordered. `flip` and `reverse` did, and were printed as work only. Both now refuse an install with `decide` and
  `conflict` (the owner, 2026-12-10). In memory on the gate tape they stood at 1 and 4; at 0 after the post changes, a
  heard building no longer placed where a known one explains the hit, and `[ANV-BELOW]` as its own tag.
- The `diverge` gate: where a game and its in-memory twin differ, the logged inputs set side by side. v1a43, decision 2:
  the game `spend=4.4`, a Solar at 0:13; in memory `spend=8.3`, the second extractor at 0:11. The engine's measure of
  what is drawn holds whatever part of its last update the finished job filled. **Fixed:** the builder's own draw on its
  next job is counted (`decided`, `own_m`); replayed on v1a43's tape, f=391 now goes to the extractor at (1344,2736).
  My earlier word that the horizon alone was the cause was incomplete: the committed spending was the deciding input.

## 2026-12-10: the shortage shared in rounds; the first frame and the enemy's places made lean; the gate tape can't judge the opening

- **No game played: the gate does not pass.** `tools/gate.py` passes everything but one line of `perf_check` on the
  v1a04 tape: `FROZE: no pick in minutes [2]`. The tape (recorded 2026-12-08 by 402a8db) has no answer for what the
  code now asks at the start, so on it the opening holds no energy job, the plant leads, and the commander is told
  the plant again at each of the recorded game's idles; no builder decides anew in minute 2. The committed code passed
  that minute only through a replay artefact (`[ANV-STUCK]` at f=4140). On the v1a42 tape (recorded 2026-12-09 by
  ed74505, 21 minutes) the same code passes every check of `perf_check`, the freeze test included (slowest frame 27
  ms). Asked, the owner chose v1a42 as the gate's perf tape (2026-12-10), to be replaced by v1a43's if that game runs longer: minutes 21-41 are unchecked by the gate until then (v1a04 by hand on this code: slowest frame 32 ms at 34:00, no part at 13,000, the most `Unit_getPos@w.refresh` 12,326).
- **Corrections.** The shortage rule of c3700bd (the oldest builder takes all) came from reading the engine's code and
  v1a42 contradicts it: at 0:25-0:55, the store empty with one producer, the commander got 18% of its steps and the
  Vehicle Plant 19%. `sim.rs` now shares a shortage in rounds, one step a running job in creation order, the last round
  by its part (`sim_check` 30 s ahead, metal |err| before/after: v1a42 117/108, v1a41 92/88, v1a37 242/199, v1a35
  91/84; energy 421/368, 326/303, 414/393, 173/162). My account of the `w.refresh` count (anti-air reach) was wrong:
  no count moved with it. The opener change of 1448605 acted in memory and not in the game (v1a42: the plant first).
- **The first frame**: 34 ms replayed on v1a42 -> 27. The economy run kept its `steady` jump (the last round's part
  ends the short store at exactly 0: 0.137 ms a run -> 0.076), and the commander's walk fields to its extractor stands
  are made before frame 0 (`pieces_ahead`, `mex_stand`: 80 fields, off the first frame). Reading those walks off the
  fields to the spots' middles moved the opening (near walks a piece of ground apart), and was not kept.
- **The firsts of the plan search**: each building's best job by the builder's own time is run first too, beside the
  order search's (a one-move climb whose end turned on walks under a second apart: `got=392234` for the extractor 10 s
  off against `427706` for the one 3 s off).
- **A moving enemy's place** is carried on along its motion while it can't have come within reach of ours, or ours of
  it, since its last read (`World::refresh`, `Enemy::at`): `Unit_getPos@w.enemies` 5,071 -> 1,472 a game minute at
  13:00 on v1a42, questions a unit in use 63.3 -> 42.8 (the first half's busiest 48.3).
- **In memory on the v1a42 tape**: extractor 0:00, extractor 0:12, Solar 0:23, Bot Lab begun 0:33, three Solars,
  Radar 1:21, third extractor 1:29. The same-map winners' lab comes after three extractors, at 70-82 s: still open.

## 2026-12-09: v1a42 lost 21:23; the in-memory world set against the game at the first frame; the twin gate

- **v1a42 lost at 21:23** (Comet Catcher Remake 1.8, Armada against BARb hard, Cortex). Against the same-map 1v1
  winners: army 440 / 110 / 895 at 7:00 / 9:00 / 12:00 against their 1,822 / 2,637 / 3,881; one extractor and 4.3
  metal a second until 2:02, where they have three extractors and two energy buildings before a lab at 70-82 s.
  Largest faults by metal (spectator, `docs/spectator/v1a42.md`): the base taken apart with almost no army at home
  (13,893); tier 2 and 3 carried out on negative values (~5,050); army units sent singly as scouts (~3,427, 18 of 30
  died); metal banked 1,000-2,181 from 7:00 to 12:30 under "energy short" with both stores full; Blitzes 2,310 lost
  for 530 on losing forecasts; the lab-first opening.
- **Correction.** The opening change of 1448605 looked right in memory and did not act in the game: the plant was
  still first. The in-memory world disagreed with the engine at frame 1. In memory the 8:00 metal income read 38; the
  game had 22.7.
- **The `twin` gate** (`tools/decision_gate.py`): a real game's tape is played in memory by the same code and the
  first builder's decisions of the first three minutes are set against the game's, thing and place, then the order
  of kinds. A difference is the world model's, and is fixed there before any decision is tuned in memory.
- **Three disagreements fixed in `play.rs`**: the map's blocked defs read from the tape; positions answered as the
  unit's mid position with the start on whole elmos; the energy stall's cycle played whenever the store cannot pay
  one frame's shortfall. The f=1 plan search is now the same to the digit in both, and the first six decisions
  agree (`armvp, armmex, armsolar, armsolar, armsolar, armmex`); stall flows 2.6 / 30 in memory, 2.5-2.7 / 28.7-31.1
  in the game. Open: the first lab lands 30 frames early in memory, which moves the seventh decision.

## 2026-12-09: v1a37 lost 30:08; a kind's record is its own exchange; a carried-out decision is not outbid; the install gate

v1a37 (c4cdd02), Armada against BARb's Cortex on Comet Catcher Remake 1.8: LOSS at 30:08. Under the 3 same-map 1v1
winners two minutes running from: energy income 1:00, army 2:00, metal income and extractors 3:00 (they won on tier 1
by 10:06-18:00; our army at 6-10 min 1,450 against their 4,718). Metal lost 57,220, killed 10,272; 9,779 thrown away.
Spectator: `docs/spectator/v1a37.md`.

**Corrections to what I reported after v1a36** (the capture contradicts them):
- "A decision made is carried out": in the log only. Of 281 `carried out`, 87 were followed by `[ANV-ASSIST] ... over
  the lead v=0` and 85 by `[ANV-RECLAIM] ... over <kind> rate=0.0`: the carried-out job was given the least value
  there is, and every wreck and every lab to help outbid it. The second lab was carried out 11 times at 25:11-26:02
  and never begun. The gate counted 0 because it only knew the first door (`no job for it`).
- "Tier 2 is answered": the Advanced Vehicle Plant stood at 17:27 (decided 9:50) and the labs went on making Januses,
  51 of them, 50 dead (13 to Tzars, 9 to Banishers, 7 to Tigers, 7 to Karganeths), against Tzars and Shivas.

**Faults by metal, largest first** (sizes overlap):
1. The army never attacked and died piecemeal at home: 28,357 of fighters for 10,272 killed (`defend` 1,171 looks,
   attack 0; every `[ANV-ATT]` target valued negative, 74 lines). Open.
2. Tier 2 late and the wrong kinds: 20,490 of Januses and Turtles lost for 3,155 killed. Changed here (below).
3. The economy at half the winners' from 3:00 (lab first at 0:22 with no extractor; 5 extractors 4:00-7:00 against
   9-11). Open.
4. 9,779 metal thrown away on one tier-1 lab all game. Changed here (the carried-out lab is now begun).
5. Fighters sent singly as scouts: 45 dead, 7,909 metal, 16 sends to (7206,1232). Changed in part (a scout of the same
   kind is not sent again where the last went with nothing more seen); open.
6. Riders carried out as the decision: 106 radar and tower sites begun, 6,532 metal, all dead. Changed here.
7. Builders: 25 lost. Open.

**Changes:**
- **A kind's record is its own exchange** (`did_rel`, army.rs). It was the kind's exchange over our whole army's, so
  the Janus read `did=1.19` (the spectator: up to 2.06) while 50 of 51 died: the rest of the army lost worse. Now
  `(destroyed + c) / (lost + c)` per pairing, weighed by what they field. Wiki *labs* updated.
- **A decision carried out is not weighed again by its value**: neither a wreck nor a lab to help outbids it
  (`carried_now`, econ.rs; the plan's wreck check too).
- **A decision is carried out as what answers it**: the towers and radars that ride along in every decision
  (`with_threat`) are built on their own value or not at all. v1a37 carried out Radar Tower 100, Sentry 51, Advanced
  Radar Tower 28 against the lab 11.
- **Every job given leaves a line** (`[ANV-GO]`), and **once a minute `[ANV-COVER]`**: the metal of our buildings inside
  a radar of ours, the buildings outside every radar, the age of our last look at a building of theirs.
- **The decision gate** (README *Tools*) now has, beside the v1a36 gates: `decide` by its second door (carried out, then
  sent elsewhere: v1a37 reads 14 kinds, 235 times), and the gates that name no kind: `loop`, `reverse`, `site` (any
  kind), `unbuilt`, `ledger`, `forecast`, `attrition` (v1a37: Janus made 51, died 50), `waste`, `tier`, `knowing`,
  `winners`, `blind`, and the two essentials `scouting` and `radar` (v1a37: 103 of 306 losses to a killer neither in
  sight nor on radar).
- **The install gate** (`tools/gate.py`): build, 30 minutes in memory, the ratchet (`tools/gate_baseline.json`),
  `perf_check`; `tools/install.ps1` refuses without its stamp newer than the code.

- **No job where a frame of ours was just killed, while its killer lives and was not seen outside its reach of the
  site** (`frame_killed`, mod.rs and `jobs_of`): the in-memory gate game ordered an Extractor at (1888,1760) five times
  in seven seconds, each frame killed within a second by the same unit. `re-order` 4 -> 1 in memory.

**The install gate refuses this code** (`python -I tools/gate.py`, 2026-12-09): `decide` 0 and `conflict` 0, but above
the bar: `scouting` 1 and `radar` 1 (new gates, the bar had none), `flip` 1 (0), `re-order` 1 (0), `waste` 1 (0),
`reverse` 6 (3), `scout` 6 (4), `site` 17 (14). Two in-memory games of this code, apart by the one site filter above,
read `site` 14 and 17, `reverse` 3 and 6, `re-order` 4 and 1: one game moves these counts by itself. Not installed.

In memory (`runs/sim/did3`, the v1a35 tape, both teams, 30 min): `decide` 0 (every carried-out decision followed by its
`[ANV-GO]`); Advanced Bot Lab at 10:51, Gantry at 20:55; 3 Januses made. Still failing there: `scouting` (no building
of theirs seen before 8:00), `radar` (up to 6 buildings outside every radar), `winners` from 3:00-4:00, `ledger`,
`forecast`, `site`, `scout`.

## 2026-12-09: v1a36 lost 31:39; a decision made is carried out; the decision gate

v1a36 (921561e), Armada against BARb's Cortex on Comet Catcher Remake 1.8: LOSS at 31:39, below the 3 same-map 1v1
winners on both from 4:00 (they won on tier 1 by 10:06-18:00). Metal lost 72,353, killed 11,238; 12,020 thrown away.
The radar change acted (first radar ordered 2:25; v1a35: 9:06). Spectator note: docs/spectator/v1a36.md, written to
the new brief (docs/spectator/BRIEF.md: faults ranked by metal, each with its decision line and code place).

Faults by metal, largest first:

1. **No answer to their tier 2 (56,059 lost to their tier-2 and tier-3 kinds; 5 Tigers took 27,265).** The Advanced
   Vehicle Plant was decided at 7:46 and dropped 270 times (`below nothing: armavp v=-5460 made=7098 kept=7058`: the
   lab job weighed the decision a second time against what the tier-1 labs would make of the metal), stood at 23:27,
   made 2 Mausers, read idle because a fighter's cost was taken at the metal price 6.03 against its force in plain
   metal (`armbull=-0.293 c=1241 cost=6268 fight=3430`), and was reclaimed by us at 24:55 while a site for the next was
   searched 16 frames later. **Fixed:** a fighter's cost is at face (`lab_picks`); the only lab of its kind is never
   reclaimed; a decision made is carried out (below).
2. **Attacks on a forecast of losing: 19 attacks lost 20,901 and killed 4,860**, most at a commander not in sight
   (`taken` counts all they own once `razed` reads 1). Open; the gate names it.
3. **12,020 metal thrown away with one lab** (labs dropped as in 1). Covered by the fix; to be confirmed in v1a37.
4. **Scouts fed down one road: 62 sent, 53 dead, 7,473 metal.** Open; the gate names it.
5. Opener (lab at 0:22 with no extractor weighed), extractors lost to Incisors (4,902). Open.

**A decision made is carried out** (owner: "how do you make a decision and then drop it"). The decision says whether;
the job's value says where: when no job of a decision pays by its own count, its best site is the job
(`[ANV-DECIDE] carried out:`). v1a36 dropped 23 kinds (radar 326 times, extractor 214, Sentry 207, a Solar at home at
`v=-2127` once every site read lost) and every decision of a pick 260 times; in memory (runs/sim/gate) 0.

**The decision gate** (`tools/decision_gate.py`, README *Tools*; flags on the live page, a step of `overview.py`):
FAILs on decisions dropped, orders given again and again, lab sites dropped, a building reclaimed while ordered,
scouts sent again for nothing, attacks begun to lose, the stance reversing. v1a36: 50 faults. In memory after the
change: 14, none of them a dropped decision or a conflict (scouts 7, re-orders 5, attacks 1, stance 1).

Leanness: the front choice sorted each building to its nearest front once (it ran fronts x buildings x fronts,
`army.mode=35/3` at 34:00 of the gate tape); `perf_check runs/v1a04/g00:0 --to 41:00` PASS, slowest frame 31 ms.

## 2026-12-09: v1a35 lost 23:11; a building's death costs what it cost us, a builder only the risk a job adds; radar weighed in every decision

Owner, 2026-12-09: "you dont scout, you dont know, you are just a stupid reactive loser. that is your number one
problem" / "and you dont build radars either" / "we only care about it not being WASTED".

v1a35 (8c71b52), faults by metal: 20,834 metal thrown away, the store full every minute from 13:00, no lab standing
from 13:15 to the end; 14,753 lost against 3,566 killed; 0 radars and 0 scouts at 5:00 (same-map winners 2-3 and 2-8),
first radar 9:06; energy store 0 from 0:30 to 5:00.

- **No lab with the store full.** Replayed (`decide`, f=23701): every lab was offered and read below nothing
  (`armvp v=-672 made=409 [up_risk=495 up=0.20][b_risk=168]`, thrown away 2,611). `up_risk` charged the lab's face
  value on its death though `Eco::cost` already prices thrown-away metal at nothing; `b_risk` charged the builder's
  whole risk for a job beside it at home. Now the death costs `eco.cost`, and a job bears only the risk over the
  builder's own place. In memory (`runs/sim/op3`, 25 min): 2 Bot Labs, a Vehicle Plant and an Advanced Bot Lab stand,
  metal waste check ok.
- **Radar.** It was weighed only in the "spending" decision (first at 5:06) and in plain metal against costs at
  `p_m`. Now a radar is among the options of every decision and its value is at `p_m`. In memory first radar 4:37,
  8 by 25:00 (winners 2:45-3:34: still late).
- `[ANV-DECIDE] ... below nothing: <kind>@x,z v= face= <note>` names what a decision dropped and why.
- Open, by size: scouting is one Pawn at a time on guessed spots (in memory first sight of their base 5:07); no wall
  is ever built; the opener takes 5 Solars and 2 extractors before the lab (winners 2 and 3).

## 2026-12-09: v1a34 lost 36:50; each kind weighed by what it did against what they field; posts sized by what got away

Owner, 2026-12-09: "you got fiended" / "address it with top priority and generalize the logic around it to the build...
how did you have blitz vs t2" / "so you are going to allow yourself be infinitely bullied by a better micromanaged unit
because you will consider it valuable and be even more passive?".

**v1a34** (368ee2c, Armada against BARb's Cortex, Comet Catcher Remake 1.8): lost at 36:50. Note:
`docs/spectator/v1a34.md`. Against the 1v1 winners on the map: extractors 10-12 from 9:00 to 19:00 (theirs 22-25),
metal store full at 8:00-9:00, 23:00-26:00, 34:00-36:00. Stances: defend 1439, intercept 203, retreat 74, raid 58,
attack 53 (none marched, the longest 13 s). Lost 52,844 metal, killed 11,548.

From the deep capture (`ours-v1a34`):
- Metal in against metal killed, by kind: Pawn 97 made, 86 lost, 5238 -> 1648; Blitz 65/56, 7150 -> 3632; Luger 19/12,
  4940 -> 1475; Turtle 11/10, 8250 -> 693; Bulldog 6/3, 6000 -> 279; Beamer 6/5, 1140 -> 1026.
- Fiends killed 60 of ours from 15:16: 19 extractors, 15 constructors, 8 energy buildings, 4 Pawns, 1 Blitz. Damage on
  Fiends: Lugers 16,233, Sentries 5,291, Bulldogs 2,580, Beamers 2,114, Pawns 718, Blitz 487: the Pawns and Blitz almost
  never shot one. (My first line, "a Fiend burns Pawns before they shoot", was wrong: they barely met.)
- Pawns were killed by Sumos 28, Arbiters 21, Sheldons 8; none of those three kinds died to a Pawn. The tier 1 Bot Lab
  still made 39 Pawns at 25:00-30:00 (`armpw=3.967` first of its options with Sumo 39% of their mix).
- Posts: 4,001 sent against 148 raiders, each forecast a win; killed 49 of 55 Grunts, 4 of 31 Fiends, 0 of 6 Sumos, 0 of
  3 Arbiters. From 10:00 half the army or more stood at posts; 28:00-30:00: 15-17 posts of 46-52 units, 7-9 in the body.
- Leanness breach: `att.path`/`att.eval`/`att.guard`/`att.cover`/`army.route` 19,410 calls at 34:00, 16,305 at 35:00,
  14,192 at 20:00: the attack weighed again after every post a look took.

**Changes** (checked by `decide` on the v1a34 tape, 10:00-36:00):
- `Brain::did`, by (our kind, their kind): metal destroyed and metal lost, from the damage and death events. The lab's
  fighter return is weighed by `did_rel` over their mix now. Replayed: the Pawn reads 0.60-0.77 from 23:00 and the Mace
  and Rocketeer pass it. A first version summed over all their kinds read the Pawn at 1.25 (its Grunt kills): wrong, by
  pairing only.
- `Brain::post_book` and `post_need`: a raider whose kind got away from the posts counts as more of itself, so the
  post is bigger, up to the whole body. A first version weighed the save down instead, which answers the better raider
  less: removed on the owner's remark. Replayed: mean post 5.1-8.9 at 20:00-35:00 (3.5-4.0 in the game).
- The attack is weighed once a look while posts are taken (`sub`). Replayed: the busiest part 9,533 calls a minute,
  `att.path` 6,607.
- The attack's guard counts their units from when they can see us on the walk (`seen=` in the attack's why), over the
  fight's length, not the arrival alone. No effect at 16:18 (their army stood in sight in front of ours).

Still open from this game: defend 1,392 of 1,776 looks replayed (ours 4,285 against their 8,338 at 20:41: the economy is
half the winners'), the full metal store, extractors stuck at 10-12, 23 of 37 scouts dead, `check_game`'s `enemy`/`ratio`
column, the spectator's three new flags.

## 2026-12-09: the army finds the hole; a fight at home no longer picks the target

Owner, 2026-12-09: "you build 60 blitz and never look for holes in the enemy defense but strike them head on like an
idiot" / "this has been requested 50 fucking times" / "in the last game there are 2 completely exposed builders you run
to towers and the base front instead". Also opened: issue #146, terrain as firing cover (hull-down), not started.

v1a33's log, 156 attacks: 38 at extractors, 36 at radars, 35 at their commander, 37 at Guards and Twin Guards, 8 at
Dragon's Maws and Teeth, 2 at a constructor; one hunt of a constructor. Their constructors were heard on radar at
(4852,2191), (4304,1763), (4235,2818), (4346,1892), f=20985-34275.

- **The cause, read from a new line** (`[ANV-ATT]`, the eight best targets weighed, written when the target changes):
  f=31657 `corllt#28296@(3744,800) v=80.0 t=28 taken=0 killed=32 loss=449 home_lost=3878 raiders=6803`. The attack was
  credited the whole fight at our base (their raiders killed by what stays home, less what they raze), a lump the same
  for every target, divided by the walk: the nearest target won, and the nearest is the tower line. Now both terms are
  set against the same raid with the body at home; the attack owns only the difference.
- **The walk round the towers** (`ground::Coarse::clear_field`, `start::clear_way`, army.rs): with towers on the
  shortest walk the target is weighed again by the walk of least tower fire, and the better is taken (`walk=round`); it
  is marched leg by leg (`via=`), since the engine walks a unit the shortest way to where it is sent. Fields are kept by
  target and the set of towers seen.
- **Constructors as prey**: the hunt took units of theirs on our half only and the raid party buildings only; a
  constructor past the middle was nobody's. The hunt now takes an unarmed constructor wherever it is heard, towers on
  the hunters' walk fought, its worth `kill_worth`. In the attack a unit of theirs runs from where it sees the body
  (its los), not from the moment we set out.
- v1a33's tape replayed (it follows the recorded game): attacks at towers and walls 45 -> 9; 10 round walks.
- In memory (v1a33's tape, both teams, 20 min; hole01 against came01): attack looks 107 -> 434, 111 by the round walk,
  107 marched by a leg, hunts 14 -> 79, kills by 20:00 159 -> 361. Both sides are the same Brain: this shows the
  mechanism acting, not a result. `army.clear` at most 3,037 calls a game minute on the v1a33 tape.
- The gate failed once on it (v1a04 replayed, 40:00: `att.eval` 16,966 a game minute): 5,441 round walks weighed for
  targets whose short walk was a lost fight. A round walk is now weighed only when the fight is won with no tower on
  the way, and only when the short walk's gains with nothing lost beat the best so far; one field a piece of ground
  the target stands on. Gate PASS, the most `att.eval` 11,371.
- Owner's T6 text, 2026-12-09 (effective shooters, hit an edge, oblique pass, never stop in range): read, not yet worked.
- Open: 421 of the 434 attacks in memory are at their commander; the same-map winners' targets are not yet set beside it.

## 2026-12-09: review after 16 real losses; the Brain's forecasts set against what happened

Owner: "can you review the code and the approach? ... always losing to statically programmed barbarian" / "i think the
memory game thinking projects into the real game, thats the real problem - ignoring reality" / "memory game shortcomings
can be used to fix problems in approach to the real game".

The review: every in-memory game against BARb is a win (bb28, bb30-33, m33a, m33b) and every real one a loss
(v1a17-v1a32). The memory world is the Brain's own model played out, so it confirms the Brain's beliefs; where the two
games differ is where a belief is wrong. v1a32 against m33b by 5:00: 411 metal lost against 31; by 9:00 2,438 lost for
238 killed, with income level until then. Against the three winners on Comet Catcher: Rovers by 3:00 1 against 10-11,
defences 0 against 170-1,700 a window, tier-1 army 6:00-10:00 1,893 against 4,718, builders at 9:00 4 against 10.

Three beliefs found wrong in v1a32 and changed (all replayed with `decide` on its tape; gate PASS, 25 ms):

- **A unit sent to a raider meets it.** Grunt #19409 (43 metal, speed 81) had a post on it from 6:31 to 8:49 and killed 4
  extractors, a Radar, a Solar, a Construction Turret, a Construction Vehicle and a Blitz. The post was one unit of
  speed 75 (54 before), sent back to the building it guarded whenever the Grunt was between two shots. Now a new post
  takes the members faster than the raider first, and a post all faster than a raider in sight goes at it (`on=chase`);
  the kept line logs `seen= pace=ours/theirs age=`.
- **A raid party does what it was weighed at.** 15 parties, 13 beaten where they stood; the whole army of 3, then of 4,
  sent at a Construction Turret by their start on `loss=122` and `loss=98`. Now each ended party goes into a book
  (`[ANV-RAIDB]`: worth forecast and taken, loss forecast and lost) and the next forecast is weighed by it.
- **A raiding unit costs nothing while away.** A party was sent on any `v > 0` (one unit for a worth of 16). Now it is
  charged its members' worth in the body over the trip, as a post is. v1a32 replayed: 2 parties in place of 15.

Still open from the review: the stance changing on a third of looks (decide on the estimate's measured error), the
Advanced Vehicle Plant at 7:11 on 27 metal a second with raiders in the base, no defences, one Rover.


## 2026-12-09: two more beliefs: nothing comes behind the front; an extractor's Sentry builds itself

Both read from v1a32 and the winners on the same map, changed, and replayed on its tape and in memory.

- **Behind the front no raid comes.** `raid_aimed` sends their whole army to the building where it has the most lead and
  gave every other site an empty raid, so a tower there read `bare=0 held=1.000`: 1,121 sites weighed, 2 above 0, while
  one Grunt killed 4 extractors, a Radar, a Solar and two constructors. Now a raider that hits a building or constructor
  of ours on our side is kept while it lives (`[ANV-HITB]`), and behind the front those are the raid. Our fighters count
  there at the share of such raiders we have killed (`q`), the towers in full. Replayed: 21 of 22 tower offers above 0.
- **An extractor valued with a Sentry has one.** `job_mex` priced the extractor as paired with a tower (`pair=armllt`,
  8, 11 and 2 times in v1a30-32) and no tower was ordered. The three Comet Catcher 1v1 winners (18a2046b, 57d1df6a,
  ea25036b) have a Sentry within about 300 of nearly every extractor 1,100-3,400 from their start: 25, 13 and 10 by
  10:00. Now the tower is the builder's next job (`[ANV-PAIR]`), toward their start from the spot. v1a32 replayed to
  12:00: 7 pair jobs, none without a site. In memory (pair01, 15 minutes): 10 Sentries and a Beamer, 8 pair jobs.

The gate on v1a04 after it, four findings, each fixed (PASS: slowest frame 26 ms at 4:00, most-called part 12,802):

- Slowest frame 33-34 ms at 12:00 (PASS twice, FAIL twice): one Energy Converter search, 5,183 squares refused. The tape
  had no answer for them (`Map_isPossibleToBuildAt` unanswered 5,904 to 12:30) and gave "no", so the search walked to
  the map's edge. A build test the recorded game never asked is now a yes in the replay, as an unrecorded site search
  is the place asked (`tape.rs`). The site search times its steps (`site.ground`, `site.first`, `site.sides`,
  `site.rings`).
- `held.def` 13,105 a minute at 32:00, 4,807 through the cache: a builder's own hold at a building's site was worked
  out per builder. It has no frame and no builder in it, so it is kept per kind and site (`spot_held_memo`).
- `lab.split` 13,866 at 32:00: the lab's fighter for a split was chosen again at every claim (907 times for 217
  picks). A claim changes no fighter's trade; it is kept until the spot news.
- `cv.spot` 14,206 at 39:00: 10 of a minute's 30 spot news were the metal store read short and ok in turn (m=0-20,
  income 144, demand 189-312). A spot's value reads the metal's price, so its news is whether metal binds over the jobs
  under way (`p_m > 1`), not the store this second.

The replay is no longer the recorded game (4,413 picks replayed against 1,755 recorded: the Sentries move what is built
after them); the next real game records the new gate tape. Seen on the way and open: 340 plans thrown away on
`economy (2, 0) ... where it foresaw (0, 0)`, the plan foreseeing 100-1,000 metal in a store that stood at 0 with
demand twice the income (v1a04 replayed 37:00).


## 2026-12-09: the map read for the lab: its reclaim weighed by each constructor's own facts

Owner: "flat map with a lot of metal spots = vehicles / varied terrain with a lot of reclaim = bots / you should
mathematically evaluate every map's properties, then compare it to the units in the lab" / "you need to read the map".
The labs already weighed the spots by each constructor's walk over the ground for its kind (`map_reach`) and its cost;
the map's rocks and trees were weighed only for wreck workers. Now every constructor that can reclaim gets them as jobs
(`reclaim_fills`): the map's features read once from the first reclaim look that covers it (`[ANV-MAPFEATS]`), grouped
into cells reclaimed from one stand, each cell walked once over the ground for its kind, worked at the constructor's
reclaim speed, filled into its horizon best value a second first. Nothing is a table: the Construction Vehicle's speed
(54) against the Construction Bot's (36), their reclaim speeds (90, 80), their costs (135, 110) and the map's measured
features decide it.

- Canis River (v1a29 replayed with `decide`, 1,764 trees, 114,200 energy, 0 metal): `[ANV-MAPFEATS] features=1764`;
  `armch reclaim=1969/47` (one walk per tree first gave 189 fills, each tree a walk read); Bot Lab v=6680 against
  Vehicle Plant v=1121-1166 (the shipyard still first, a water start).
- Comet Catcher Remake 1.8: no features, so nothing changes there.
- Perf gate PASS, slowest frame 25 ms (v1a04).
- Found and fixed, older than this change: the commander's reclaim pick on Canis River took 200-445 ms frames in the
  real v1a29 (224 ms replayed, f=8762). Three per-tree costs: a walk field rooted at every tree (1,682; now one field at
  the builder, read for each tree: `travel_secs_out`), a course from every tree's field (1,732; now read back from the
  builder's: `walk_way_back`), and the commander's risk priced per tree (1,687 calls, 79 ms; now once per stand, the
  cell it reclaims from one place). v1a29 replayed: the worst reclaim frame 224 -> 28 ms. Gate PASS, 29 ms (db0402e).
- Still open on Canis River (not on Comet Catcher): the building-site search, 50-66 ms frames (`site` under `options`,
  v1a29 replayed 9:00-34:00).
- The memory world has no rocks or trees (README, *play*), so a feature map's reclaim is judged on tapes only.

## 2026-12-09: v1a32 lost 25:43; the commander meets a raider at our buildings; lab and building sites kept by what changed

**v1a32 (real, Armada vs BARb Cortex, Comet Catcher Remake 1.8): lost at 25:43** (`docs/spectator/v1a32.md`). Below
the 3 same-map winners on both economy and army from 6:00. Same-map winners, metal income / extractors / army metal:
4:00 13.5/6/440 against 15.8/7/547; 8:00 27.2/11/1250 against 41.0/17/2843; 12:00 45.6/19/3236 against 54.8/25/3881;
16:00 60.3/18/6331 against 54.8/25/4480. Our army led 16:00-19:00 and held at home: their army was read larger than it
was (unseen income counted as army while they built defences and an Advanced Bot Lab). The second lab came at 19:18
with the metal store full; the lab built Blitzes, not the split's fighter; raid parties of 1-5 went into defences (13
of 15 beaten). Worst real frames 43 and 47 ms in builder picks (`options`/`after`/`lab.cv`).

Changes:
- **The commander walks to a raider at our buildings** (`at_ours`): while the lives of our buildings in its reach under
  its fire outlast the commander's walk, not only when it fires on one now. In the v1a32 replay the Grunt chasing a
  Construction Vehicle out of reach read `on_ours=0` (f=13680-14760).
- **Lab sites searched again only for what changed** (`lab_site`): the radius is the lab kind's (`lab_reach`), not the
  asking builder's, so every builder's ask hits the same kept answer; a building of ours destroyed near home no longer
  drops every kind's none but is searched about alone (`[ANV-LABSITE] opened`, 8 sites found that way on v1a04); the
  disk nearer than every facing's spot is kept as a none. v1a04 replayed to 41:00: 128 lab searches to 34; the 40:00
  frame (`lab.site=14/5`, 34-35 ms) and the 34:00 one (`lab.site=18/4`) are gone.
- **A found building site kept while it still fits** (`site`, `site_fits` over `site_ground`, the same tests the search
  applies): searched afresh at each new wreck on the map, one Energy Converter pick walked the base's rings for 21 ms
  (f=49531, `conv.site=21/1`). perf_check: PASS twice, slowest frame 30 ms at 29:00 (from 33-36 ms, FAIL in 3 of 4).
- In memory (m33a, tape_0): won at 25:17.

## 2026-12-09: v1a31 lost 19:14; the lab's fighter chosen by the split's own measure

**v1a31 (real, Armada vs BARb Cortex, Comet Catcher Remake 1.8): lost at 19:14**, the commander killed by Thugs at home;
17.8k metal lost, 2.3k killed. Below the 3 same-map winners on both economy and army from 3:00
(`docs/spectator/v1a31.md`).
- The first lab was a Hovercraft Platform at 0:36, before any extractor or energy (income 2.0 / 30 at 1:00; winners 8.9 / 70,
  their Vehicle Plant at 70-82 s after 3 extractors and 2 energy). At f=1 the Hovercraft Platform scored v=6844, the Vehicle
  Plant 4370: `split=armvp 3xarmbeaver +armpincer`, `split=armhp 3xarmch +armsh`. The split was weighed only for the fighter
  `fight_of` ranks first by its whole-game force, which for the Vehicle Plant was the amphibious Pincer, not what the split
  against their reply would field (the winners: 10-11 Rovers by 3:00).
- One Grunt from 3:03 took the extractors while the commander held 760 away (`[ANV-SAFE] hold t_kill=1.3 reach=false`):
  0 extractors at 4:00 and 6:00 (winners 7 and 15). Metal store full 13:00-15:00 with one lab.
- Same-map winners, metal income / extractors / army metal: 4:00 4.3/0/270 against 15.8/7/547; 8:00 11.5/4/0 against
  41.0/17/2843; 12:00 43.0/17/1250 against 54.8/25/3881. Worst frame 31 ms, no part near 13,000 calls.

Changes:
- **The lab's fighter is chosen by the split's own measure** (`lab_output_value`): every fighter of the lab weighed by
  `split_value` against their best reply once until the news (`split_fighter`, `Forget::News`), the best kept for the
  other metal levels. In memory (bb31, tape_0): the Vehicle Plant first at 101 s after 2 extractors and 5 energy, weighed
  `4xarmcv +armsam`; metal income 13.5 at 3:00 and 22.7 at 5:00 (winners 13.5 and 22.7), army 1251 at 5:00 (winners
  772); won at 15:32.
- **A found site is kept on unchanged ground** (`Brain::site`, `site_ok`): the same def from the same place with nothing
  begun, no wreck come and the lab sites unchanged is that site again at any radius that reaches it. Worked out afresh,
  two Energy Converter picks from home took 28 ms of a 37 ms frame (v1a04 replayed, 12:00).
- `perf_check` prints the worst frame's 20 heaviest parts, not 10.
- Gate: `perf_check runs/v1a04/g00:0 --to 41:00` PASS at 31 and 32 ms, FAIL once at 38 ms, every time on the same frame
  (37:00, one builder's pick: `lab` 15 ms, `after` 12 ms). The base commit read 33 and 30. Still open there: each lab's
  constructor streams are worked out at two prices on each piece of news (`lab.cv` 32 calls, 10 ms).

## 2026-12-09: the perf gate passes again before v1a31

`perf_check runs/v1a04/g00:0 --to 41:00` failed after 092a323. The installed code a5df419 also failed (35 ms at 33:00).
The fixes, each named by the gate:

- **`lab.split` ran 35,826 times a game minute** (41:00): the split was weighed for every fighter of a lab at every metal
  level a pick asked. It is now weighed only for the fighter that metal makes best (`fight_of` returns that kind). The
  most-called part now runs 12,679 times a minute.
- **Queue reads in a pick (`Unit_getCurrentCommands@pick`): 1,382 of 1,407 got the same answer again at 30:00.** The
  economy model read each builder's queue while our order was still on its way. It now takes the job we sent
  (`Game::order_on_way`).
- **`Unit_getHealth@w.refresh`: 2,685 of 3,171 the same answer at 35:00.** A builder guarding a lab was counted as
  mending every hurt unit within its walk. A guard now mends only its target, and an area repair whatever it covers.
- **The turret option searched a site at every lab** (`nano=10/1` at 40:00). Each lab is now valued from where it stands,
  and a site is searched at the best lab first, then the next.
- **The army's front weighing (`army.mode=23/3` at 34:00, 322 units of ours)** searched our buildings for each enemy at
  each front. Each enemy's front is now found once per weighing.

The gate now passes on two runs: slowest frames 33 ms and 30 ms, every question count within its limit, and no part at
13,000 calls. In memory, bb30 is a win at 20:30. The hosted BARb DLL faults while being shut down after the game ends
(`FAULT ... hosted AI +0xfa2c0`); this happens only in the memory host, after the result.

## 2026-12-09: v1a25-v1a30 lost; the lab read from the map, and repair modelled in memory

Six real games (Armada against BARb hard Cortex), all lost. The commander was killed in each:

| Game | Map | Lost at | Killed by |
|---|---|---|---|
| v1a25 | Comet Catcher | 15:49 | Thugs and raised Armada units |
| v1a26 | Comet Catcher | 44:40 | a Behemoth |
| v1a27 | Comet Catcher | 25:31 | Goliaths |
| v1a28 | Comet Catcher | 28:27 | Goliaths and a Karganeth |
| v1a29 | Canis River | 22:39 | Tzars |
| v1a30 | Comet Catcher | 32:21 | Tzars |

In v1a28-v1a30 we were below the same-map winners on both the economy and the army from 3:00-5:00. Spectator notes:
`docs/spectator/v1a25.md` to `v1a30.md`.

Owner, 2026-12-09: "flat map with a lot of metal spots = vehicles / varied terrain with a lot of reclaim = bots / you
should mathematically evaluate every map's properties, then compare it to the units in the lab".

- **The map read once (`map_reach`, start.rs, `[ANV-MAPREACH]`).** For each mobile kind: the mean walk from our start to
  the map's spots over its slopes and ground (seconds), and the share of spots it can reach.
- **The lab's split played as a game (`split_value`, army.rs).** We put `s` constructors first, then fighter `d`. They
  put `t` constructors first, then the fighter that best answers `d`, paid from their own income
  (`min(their_m_inc, its lab draw) x span`).
  - Each side's fighters count by `sqrt(dps x hp)`, weighted by the share of their life they spend fighting:
    `reach x lasts / (lasts + secs)`.
  - We take the `s` whose worst `t` leaves us the most. The lab line logs it as `split=`.
  - Wiki: [docs/wiki/labs.md](docs/wiki/labs.md).
- **Fixed along the way:**
  - Their reply never built a constructor (bb18).
  - Scored on our lead alone, our `s` fell to 0 and the opening went to the lab first (bb20).
  - Their fighters were paid from our lab's metal, so the lab's worth was flat in what it made and the lab came before
    any extractor (bb24, bb25). Paid from their own budget since bb26.
- **Memory games** (vs the BARb tape, 60 min):

  | Run | Result |
  |---|---|
  | bb18 | lost 29:05 |
  | bb19 | won 21:43 |
  | bb20 | lost 46:44 |
  | bb21 | won 20:33 |
  | bb22 | won 21:58 |
  | bb23 | won 42:59 |
  | bb24 | won 24:56 |
  | bb25 | lost 34:44 |
  | bb26 | won 32:45 |
  | bb27 | no result at 60:00 |
  | bb28 | won 14:21 |

  - bb28 against the 3 same-map winners: the Vehicle Plant at 101 s (theirs 77 s). Before it 2 extractors and 5 energy
    (theirs 3 and 2). Army 1,001 at 5:00 (theirs 772).
- **Leanness.**
  - Scout road checks were 23,839-34,141 a minute (bb18, bb21). Now a death point off the straight line is ruled out,
    and members standing together share one verdict (`scout_shared`).
  - bb27 ran in 795 s with `lab.out` at 13,067 and `mex.walk` at 16,350 a minute. The memory world dropped a repair
    order on a finished unit at once (play.rs), so the repairing builder went idle and was weighed in full every slow
    update: a Construction Vehicle picked 47 times in 33 s, and bb27 logged 2,075 repairs.
  - Repair is now modelled by the engine's rule: `build_speed / buildTime` of the unit's health a second, free, the
    order done when whole. bb28 ran in 41 s, every part under 5,000 a minute.
  - SCRIPT_SIGHT.md lists repair as modelled.
- **Open.** The opening's extra Solars: the first search puts energy over the lab, with every candidate throwing away
  about 52,900 over its horizon (`spill=`).

## 2026-12-09: v1a24 lost 21:35; a 25 s start search and a commander route over the whole map

v1a24 (Armada against BARb hard Cortex, Comet Catcher Remake 1.8): lost at 21:35, the commander killed at home by a
Fiend and a raised Blitz. Below the same-map 1v1 winners on both from 5:00; the army under every winner from 1:00. Trade
0.16 (4,450 metal killed against 28,367 lost). Spectator: [docs/spectator/v1a24.md](docs/spectator/v1a24.md).

- **Start.** The search ran 25.3 s before frame 0 (`[ANV-START] ms start_route=25343`; v1a23 0.9 s), and the place it
  chose had no extractor in the commander's reach: Solar 0:12, Hovercraft Platform 0:43, first extractor 1:17 (winners
  3 extractors at 1:00). Cause: both model commanders toured the map for 30 minutes, since our constructor fleet model
  left far places open to the horizon and nothing stopped a commander standing where their army would be. The winners'
  commanders stay within 268-300 of home in the first minute and 406-1,066 all game (replays.db comm `from_start`:
  57d1df6a, 18a2046b, ea25036b). Now a commander place counts only before their first fighter could stand there (their
  lab up, its fastest fighter built, a straight walk), and their commander holds only what it builds before its lab
  (30cee78). In memory (v1a23 tape): `start_route` 187 ms, extractor 0:15, extractor 1:07, Bot Lab 1:20.
- **Lab kind.** At 0:12 the plan swapped the Bot Lab for the Hovercraft Platform on a dry map (`[ANV-PLAN] f=376 ...
  other job armhp`): the lab's reckoned output `made=15189` against 13,658 for the Vehicle Plant and 8,949 for the Bot Lab.
  Open.
- **Army.** The mix acted (9 fighter kinds, none massed) but only 87 factory orders, a peak of 3,480 metal, a third of it
  tier 2 (Advanced Vehicle Plant 9:34). The body was 1-5 units, the rest at posts; 11 of 13 raids were beaten at towers;
  extractors 15 -> 7 and both labs lost at 16:00. BARb's Graverobber raised 29 of our wrecks (4,138 metal).
- **Sight.** Their army read at 0.6-0.76x the truth and their income at 52-57 against 106-135; map coverage 9.1%.
- The enemy budget we have not seen may now hold an advanced lab's fighters once they could have built one (30cee78).

## 2026-12-09: v1a23 lost 29:30; one massed answer to what was glimpsed, and a start valued as a race of two constructors

v1a23 (Armada against BARb hard Cortex, Comet Catcher Remake 1.8): lost at 29:30. Below the same-map 1v1 winners on
both from 3:00 (metal income 10.0 against 13.5, army 255 against 341). Spectator:
[docs/spectator/v1a23.md](docs/spectator/v1a23.md). New tool: `tools/composition.py` (metal by kind and window against the
same-map winners; overview step, `/api/text/composition`).

- **Composition.** The winners mass one raider from one Vehicle Plant and scout with it (18a2046b, ea25036b: Rovers x10-11
  to 3:00, Flash x35 by 10:00; 57d1df6a, Cortex: its raider x50), defences 170 metal by 3:00. Ours: below them in every
  kind to 14:00, no defence before 6:00, constructors half theirs. Then one massed answer at a time to what we had seen:
  Skaters x3-7 to 6:00, Hammers x46-68 from 14:00 to 30:00, all tier 1, while BARb went to tier 2/3. Cause: `enemy_ctx`
  spread the enemy budget we had not seen over the mix seen, so two Grunts in sight stood for the whole army. Now the
  unseen budget is spread over every fighter their labs can make (owner: "build a balanced mix because you wont be able
  to react fast enough if your scouting skill is trash"). In memory (v1a23 tape, 20 min) 14-18:00: Centurion 19, Hammer 11,
  Rocketeer 10, Ambusher 7, Zeus 3.
- **Start.** We started at (1378,4132), in the middle, no extractor in the commander's reach; the winners start at
  (936,2562). The start search timed one constructor of each side walking to every place at once, so 15 middle places
  reached 1-47 s apart decided the start (cand (942,2538) -7,621 against (1378,4132) 3,830). Now `fleet_times`: the lab
  turns constructors out one after another, each takes the nearest place, then the next; their commander claims only what
  it builds before its lab. In memory the best start is (1232,2538).
- perf_check v1a04: every count passes; the slowest frame 36 ms with BAR open (the committed code 37 ms on the same run).

## 2026-12-09: v1a22 lost 34:04; nothing repaired, and the start valued a commander who never builds at home

v1a22 (Armada against BARb hard Cortex, Comet Catcher Remake 1.8): the commander died at 34:04, 3,400 south of home, to a
Triton and a Blitz that BARb's Graverobbers had raised from our wrecks. Below the same-map 1v1 winners on both from 4:00
(metal income 13.5 against 15.8, army 216 against 547). Trade 0.23 (killed 13,722, lost 58,599). Spectator:
[docs/spectator/v1a22.md](docs/spectator/v1a22.md). The stuck re-read acted: the first far extractor was built at 1:24.
`fire_at` acted too: 110 leaves in the first 14 minutes, against 542 in v1a21.

- **We repaired nothing** (owner: "you repair 0 unlike barb"). `/api/view/totals`: `rep_hp` 0 with 63% of our build power
  unused. The engine repairs only for a builder idle with the hurt unit in reach, and ours are never idle there. The
  Comet Catcher winners repair: ea25036b's commander its Solars at 2:00, an extractor at 4:00, towers and a Construction
  Turret at 14-15:00; 18a2046b's Construction Vehicles their Beamers in the fight at 11-12:00 (`d_cmd` REPAIR). Now, when a
  builder's search finds no job that pays and no lab to help, `repair_pick` sends it to the hurt unit of ours that gives back
  the most worth a second: value x missing health share, over the walk and the engine's repair time. Repair is free in BAR.
  Our units enter `hurt` when hit (`on_damaged`) and leave when whole or dead. A repairer waits as a helper does, and a job
  that pays takes it back. Logged as `[ANV-REPAIR]`. A live flag names a game that repaired nothing while build power stood unused.
  In memory (v1a22 tape, 12 min): the commander repaired a Construction Turret and an extractor.
- **The start valued every place as if the commander built nothing at home first.** The winners' commanders build the 2
  extractors in reach (0:03, 0:10) and the lab by 0:50-1:03 (57d1df6a, 18a2046b, ea25036b), and walk out only after ~2:06.
  `opening` now puts the places in build reach and the lab first, and our constructors and theirs stand only after it. Both
  sides' later constructors reach a place by the first one's straight walk from the start, since the lab keeps making them.
  A single route per candidate left every place off it as never taken, and made the start search take ~1 s a candidate
  (279,713 walk calls). The start search is now 0.65 s, against 16 s in the real v1a22 game.
- **Gate:** every count passes. Frame time 42 ms at most, on 2 frames (FAIL), while the owner's BAR ran.

## 2026-12-09: v1a21 lost 16:28; the stuck re-read never fired, and builders reckoned raiders as firing before they arrived

v1a21 (Armada against BARb hard Cortex, Comet Catcher Remake 1.8): the commander died at home to a Thud at 16:28. Below
the same-map 1v1 winners on both economy and army from 3:00 (metal income 6.6 against their 13.5; army 240 against 341).
Bot Lab at 1:45 (the winners: 70-82 s), still after five Solars. Spectator: [docs/spectator/v1a21.md](docs/spectator/v1a21.md).

- **The stuck re-read never fired.** Its test, "not read since its best", came out false: the best was set at f=1950 and
  the world's read was at f=1965 (1347,2613), 15 frames later. The commander was 153 off the site at f=2311, and the
  extractor at (1024,2416) was never built. The test is now whether the walker could have walked into its reach since the
  read, at its speed (`near - speed * dt <= reach`), and the re-read stamps the read even when the place comes back
  unchanged. In memory (v1a21 tape, 6 min): 0 stuck calls.
- **Raiders read by heading were counted as firing now.** `t_die = hp / dps_in` left out the raider's walk: three Grunts
  900-980 off read `t_die=4.1` against ~14 s, and Construction Bot #21254 stayed and left by turns as one Grunt came in and
  out of the count, 103 leaves before it died. The game had 731 leaves (82 a minute against 28 in v1a20), and 13 of the 16
  builders lost died within 1 s of a leave. `threat` now returns when the first fire lands (`fire_at`), and
  `t_die = fire_at + hp / dps_in`. `fire_at=` is on the hold, stay and leave lines.
- **Acted as meant:** builders kept at work and lost within 1 s fell from 25 to 3.
- **Gate:** every count passes; frame time 35-40 ms (FAIL) while the owner's BAR ran, as before this change.

## 2026-12-08: v1a20 lost 30:49; the commander's first extractor stopped from a stale place, idle builders kept to die

- v1a20 (Comet Catcher, Armada vs BARb hard Cortex, 5c0993b): LOSS at 30:49, so the streak is still 0. Below the
  same-map 1v1 winners on both from 3:00: metal income 8.9 against 13.5, army 54 against 341
  (`runs/v1a20.swing.txt`). Our army passed the winners' median at 12:00 and stayed above it to 24:00, but income
  stayed below theirs and the army never traded. Killed 5,147 metal, lost 45,003. Spectator: `docs/spectator/v1a20.md`.
- **The decayed-frame fix acted**: no stale replan, and the Bot Lab came at 2:01. Builder leave orders halved
  (589 against 1,114 in v1a19), with 1,010 kept at work.
- **The commander's first extractor, stopped from a stale place.** `[ANV-STUCK] f=2340 #15582 site (1024,2416)
  best=417 for 12 s: out of reach`, now logged with its inputs: `at (1340,2612) near=372 reach=177 frame=false`. The tape
  has the commander at (1147,2525) at f=2341, 164 off and inside its reach. The world reads a builder's place only
  when something is near it (world.rs `refresh`), so nothing asked between f=1995 and f=2340. The same stop hit v1a19
  and v1a09-v1a11. Fix (econ.rs walkers): a walker past its time that the world hasn't read since its best was set is
  read where it is before being called stuck. The gate tape at 22:00 asks it 3 times a minute; without the
  `read <= from` test it was 44, 32 of them the answer the world had. The replay can't show the fix, since a question
  the tape never asked gets its last answer; the in-memory game logs no stuck call in 5 minutes.
- **Builders kept at work with no work.** Replayed to 20:00 (`decide --grep ANV-SAFE`, with `job=` now logged on
  each stay): 711 stays, 399 with no job, 37 reclaiming, 275 building. 25 builders were lost within a second of a stay
  (the new live flag below), among them `armck #5675`, which stood idle 11.4 s from cover at f=5355. A builder with
  nothing to do builds nothing standing either, so the owner's "a walking builder is a dead investment" does not hold
  for it. Walking, the raider chases it off our buildings and help may still come. Fix (econ.rs `safety`): only a
  builder with work where it stands (build, assist, reclaim) is kept; one with none leaves. Replayed: stays 711 -> 320
  to 8:07, where the replay leaves the tape.
- The army already counts builders among the places its intercept saves (rs123). At 13:24 it had 1,898 against their
  8,097, with 31 units on a hunt across the map, so there was no help to send.
- Live page: the tape view gains `died` ([t, unit], the engine's destroyed events); `stay` rows gain the unit id; a
  builders flag counts builders lost within a second of being kept at work (v1a20: 25).
- The overview steps the spectator saw fail were its own calls with `runs/v1a20`; swing.py's run had every step
  at rc=0.
- `perf_check` on v1a04 to 41:00: every question count passes (questions per unit at most 77.7 at 22:00, against 80.4).
  Frame times are over at 33:00-36:00 (38 ms), timed while the owner's BAR game was running (`spring` busy). Judged
  by counts, as with BAR open; to re-run before the install.

## 2026-12-08: v1a19 lost 18:36; builders kept at work, a decayed frame read as a loss, raiders each claiming the base

- v1a19 (Comet Catcher, Armada vs BARb hard Cortex, 747f4ff): LOSS at 18:36, so the streak is still 0. Below the
  same-map 1v1 winners on both from 3:00, the earliest swing yet: metal income 6.9 against 13.5, army 85 against 341
  (`runs/v1a19.swing.txt`). Killed 2,330 metal, lost 21,157. Spectator: `docs/spectator/v1a19.md`.
- **The opening's lab.** The commander began an extractor frame at (1024,2416) at f=2341 while `out of reach` of it,
  went on to (800,2448) and left the frame. BAR decayed it at f=2662 with no attacker, and `on_destroyed` read it as
  a building lost: `stale: a building lost on its ground` at f=2746 threw the plan away and the replan put a
  Hovercraft Platform where the Bot Lab was planned (`made=11932` against the Bot Lab's 9912). Fix: a frame of ours
  never finished and destroyed with no attacker is no loss (`left_frame`, mod.rs, beside the eaten turret and the
  replaced extractor). Replayed (`decide ../runs/v1a19/g00 --to 3:30`): no stale replan, `next as planned:
  lab:armlab@1392,2720`. Still open: the lab value rates hovercraft above bots on a land map (force by the square
  law alone; slopes a hovercraft can't climb are not in it).
- **Builders retreating to their deaths** (owner, 2026-12-08: "why dont you defend builders instead of retreating
  them? they will just die running from a raid" / "a walking builder is a dead investment" / "it doesnt produce
  anything while moving"). From the tape: 5 of 7 builders lost died within a second of a leave order, each sent off
  16-132 times (armck #5107 54 leaves, dead 12:54; armch #16746 132, dead 15:03). Fix (econ.rs `safety`): a builder
  leaves only when its walk to the best cover is shorter than its time to die (`t_go < t_die`) and the work it gives
  up there and back is worth less than the builder; else it stays at its job (`[ANV-SAFE] stay`), and a walk out it was
  on is stopped. First written with the cover's whole price (`fire >= hp`): that counts the chase past a cover with no
  fighter, read every walk as death, and in memory 13 Construction Bots stood till dead where 1 had been lost
  (v1a19 tape, `fire=1520 hp=760 t_go=2.2`); judged on the walk alone, the stays come only at `t_die` 0.0-1.8 s.
- **Posts that stripped the body, again** (73 looks with more posted than in the body, 28 to 1 at 17:55; seven posts
  at (2400,2864), f=23077, `save=16528-17454` each). Each raider at the base was counted as killing all of the base
  over the horizon, true of each alone; together they kill it once. Fix (army.rs, intercept): a raider's save is its
  rate over the time all the raiders in reach take to kill what is there (`rate_i x min(h, around / sum rate)`), so
  the posts' saves add up to the base once; the commander's save is the game only when meeting this raider turns the
  fight (they beat the commander with it and not without), else its share of their strength squared.
- The live page: `stances.stay` [t, def] beside `flee`; the builders' flag counts retreat orders against stays.
- Gate: `perf_check runs/v1a04/g00:0 --to 41:00` PASS (slowest frame 28 ms; no part at 13,000 calls a minute).


## 2026-12-08: v1a18 lost 26:19; a tier-2 lab begun from overflow, posts that stripped the defending body

- v1a18 (Comet Catcher, Armada vs BARb hard Cortex, d80292d): LOSS at 26:19, so the streak is still 0. Below the
  same-map 1v1 winners on both from 4:00 (metal income 11.2 against their 15.8, `runs/v1a18.swing.txt`). Spectator:
  `docs/spectator/v1a18.md`. Two causes, both fixed:
  - **The tier-2 lab was begun from overflow.** At 5:44 (f=10321) the "nothing short" branch listed the Advanced Bot
    Lab among what to spend thrown-away energy on, with 13.5 metal a second; the metal store sat empty from 5:00 to
    10:00 while it stood. The 41 1v1 winners in `runs/replays.db` paid their first tier-2 lab with
    income in 43 s at the median (10th-90th percentile 23-64 s). Now every branch holds the next tier's labs while
    our income would pay one slower than one builder stands it (`econ.rs decided`, `labs held:` in the log). v1a17's
    rule, paid in no slower than the whole team stands it (18-23 s), held tier 2 almost all game and is gone.
  - **Guard posts stripped the defending body.** A member was weighed at a post against its worth in the body, and at
    home that worth was 0 (`body_rate` counted only attack and raid), so posts held 13-39 units against a body of 4-15
    from 14:00; at 24:30 (f=37327) five posts held 39 of 49 units and the tier-2 push took the base (58,500 metal lost
    to 6,944 killed). Now at home (defend, intercept) the body's rate is what their army would raze of our base over
    the horizon, a second (`army.rs`, `base_loss(h)/h`).
  - In memory (v1a18's tape, 30 minutes, `runs/sim/v1a19a`): the tier-2 lab began at 7:13, paid in 50 s against one
    builder's 83 s; posts held 2-6 of 14-29 units.
  - The live page flags it (`/api/flags`, `stances.post_hold`): guard posts holding more units than the body on a
    look. v1a18: 140 looks, the worst 41 against 1 at 18:35; the in-memory game: 7, the worst 4 against 1 at 8:31.
  - Leanness, checked: no `[ANV-TIME] jobs` part of v1a18 reached 13,000 (`walk_s` 9,725 at 1:00; `walk_len@walk_s`
    counts the questions inside those same calls and is not added to them). Gate: perf_check on v1a04 PASS (slowest
    frame 33 ms, the most calls `q:Unit_getPos@w.refresh` 12,816).

## 2026-12-08: v1a17 lost 31:26; three fixes (the opening's stale replan, a tier-2 lab nobody could pay, posts that emptied the attack)

- v1a17 (Comet Catcher, Armada vs BARb hard Cortex, 0c434fc): LOSS at 31:26, so the streak restarts. It opened with a
  Hovercraft Platform at 1:03 and had 2.5 extractors at 5:00 (v1a16: 8.8; the same-map winners: 10). Spectator note:
  `docs/spectator/v1a17.md`.
- 1. The opening: at f=1006 the plan read stale on half a second of energy. Ours was 1048 of 1100, rising about 47 a
  second, and the forecast had the store full. The replan picked the Hovercraft Platform (8660 against the Bot Lab's
  6162). Fix (`econ.rs`, the stale check): a store is no longer stale when one step on or back at its own flow puts it
  in the class the forecast had.
- 2. Tier 2 at 4:14 on 9.9 metal a second (`armavp`; the frame was lost unfinished at 5:55). Fix (`decided()`): the
  next-tier branch is taken only when our income and store pay the lab within its `stands` time. On the v1a16 replay,
  f=7516 and f=8056 now read energy and metal short and go for solars and extractors.
- 3. At 12-13 min our army was 1.4-2.2x theirs. Raider posts took 17 of the 22 attacking members (`f=21757 attack kept
  n=22` -> `f=21787 defend n=5`), and what was left made five 1-30 s attacks at exchange 0.19, two of them at `keep` 0.03
  and 0.14. Fix (`Brain::in_body`, `Army::body_rate`): while the body attacks or raids, a member is worth its metal's
  share of that decision's value a second, not its idle fighter value. A post now takes it only when it saves more than
  that.

## 2026-12-08: v1a16 WON 23:51; the tower sites keep their raids when a fighter dies

- v1a16 (Comet Catcher, Armada vs BARb hard Cortex, 8ceb731): **WIN at 23:51**, their commander walked into our army at
  (4923,1652). Win 1 of the 3 in a row asked. The commander's extractor hold acted: home extractor first, no Hovercraft
  Platform, the commander at home. Still: the Bot Lab at 1:58 (the same-map winners 1:10-1:22), metal lost 35,843 for
  15,372 killed (towers 161 of 401 losses), both stores full 11:00-24:00 (8,375 metal thrown away), the T2 lab at 21:28.
  Spectator note: `docs/spectator/v1a16.md`.
- Leanness breach found in the game's `[ANV-TIME] jobs` lines: `tower.raid` and `tower.behind` 19,729 a minute at 21:00,
  over 13,000 at 15:00, 20:00 and 24:00. Replayed on its tape (`decide`, same counts): the sites were weighed again on
  54 changes a minute, 36 of them a fighter of ours lost, and every weighing forecast every tower kind's ~112 raids again.
- Fix: a fighter or the commander lost bumps `tower_fgen`, not `tower_gen`, and the sites' raid and what stands behind
  them are kept per (kind, site) in `tower_site` while our buildings and their fighters seen hold. A fighter lost now
  re-adds only who reaches each site in time. v1a16 replayed: 11,973 at 21:00 (from 19,729). The gate tape v1a04: the
  same tower calls every minute (same decisions), raid forecasts 20-65% fewer, AI total 35.9 s either way. perf_check
  v1a04: PASS (32 ms; the run before it 37 ms twice on frames in the lab, as noise; 8ceb731 on the same machine 32 ms).

## 2026-12-08: v1a15 lost 29:09; the commander's whole-raid hold at extractors comes back

- v1a15 (Comet Catcher, Armada vs BARb hard Cortex): LOSS 29:09 (v1a14: 18:10). Below the same-map winners on economy
  and army from 3:00. First lab a Hovercraft Platform at 0:43 before any extractor; 2-4 extractors at 4:00-5:00 against
  the winners' 7-10.
- Cause, found by replaying the v1a14 tape with c855fba and with the commit before it: c855fba dropped the commander's
  hold against their whole raid at an extractor (`spot_held_memo`), leaving `com_risk_rel`, which reads the raid as one
  the commander wins alone before anything of theirs is seen. At f=376 every spot on the map read safe (the one at
  (5088,432) by their base too), the order search took 81 jobs (v1a14: 34) and its extractor-first plans walked across
  the map, so lab-first won (`got=188401` against `105580`).
- Fix: the hold is back for the commander's extractors, beside `com_risk_rel` for the walk. Replayed on v1a14 the opening
  is the old one again (extractor, 4 Solars, extractor by 1:05). The 4:44 home Solar can't be judged on the tape once the
  opening differs; the next game judges it. perf_check v1a04: PASS (31 ms, most calls 12,856).
- Still open from v1a15: the commander idle through an energy stall 15:00-18:00 with every home job priced at the raid's
  risk; the army flipping attack/retreat every 2-30 s at 22:25 while 2x theirs; no flags yet for either.

## 2026-12-08: the commander's extractors carry its whole risk (v1a15)

v1a14 against the 3 same-map winners: energy income 151/171/251 at 5/6/7:00 against their 220/290/350, and metal full
while energy was empty (6:00: `m=1611/1650 e=15/1600`). The commander (u=14737) built 14 extractors outward from 1:18
to 9:05. At 3:14-4:44 it was given `energy short ... armsolar` and refused the home Solar, which read
`v=-2277/-4469` on `com_risk=2231-6649 way=0.06-0.08` (f=7021, 7876). The winners' commander builds Solars at home
from 3:40 while constructors take the far spots (57d1df6a, Hellontoast: 5 Solars 3:41-6:05).

The cause was two models of one risk. Every job but an extractor was charged `com_risk_rel`: the walk there and the
site, set against where it stands. An extractor was charged its site alone, with no walk and no relative term. So the
far extractor read safer than the Solar at home. Now one model: `econ.rs` charges `com_risk_rel` to every commander
job. For the commander, `jobs/mex.rs` keeps only the spot's record (`met`), which no model of the way holds.

Replayed on the v1a14 tape (`decide --to 4:50`): the far extractors now read `com_risk=0 stay=528-2122`. The commander
takes the home Solar at f=7876 (`v=2415`) and f=8521 (`v=6447`). perf_check on the v1a04 gate: PASS (slowest frame
32 ms; the most calls a minute 12,778). The same install carries two changes still unverified in a game:

- `army.rs`: the defence front is valued `worth*gain - cost`, `cost = army_m*(1-keep.sqrt())`.
- `radar.rs`: `unseen_m = (bound_m - now_m).max(unknown_m)`.

Real game: v1a15.

## 2026-12-08: stances, the decision tree and an API on the live page; what v1a14 shows

The live page draws what each part was set to do (*Stances*: army metal ours, theirs and theirs as we thought, over the
army's stance, with lanes for raid parties, hunts, the commander, builder retreats, guard posts, the lab and what the
economy was short of) and *The decision tree as taken* (part > branch > outcome, links as wide as the times taken). The
issue topics also show the same-map winners' average. Everything is under `/api` (`/api/flags` names what is wrong),
and `tools/stances.py` prints it in `overview.py`. Unit names are the game's.

What v1a14 (LOSS 18:10, Comet Catcher, against the 3 same-map 1v1 winners) shows, by `/api/flags`:
- The army defended 73% of the game. Measured in metal (the harness), it was the smaller army from 4:00 on (10:00: 2,716
  against 3,460), and its reckoning of theirs (`budget=`) stayed below the truth (10:00: 2,489; 1.5x or more under on 148
  of 718 looks). A first reading said the opposite, from the log's `ours=`/`enemy=`: those are strength (sqrt(dps x hp)),
  not metal. The flags now use metal only.
- The worst minute was 14:10-15:10: 5,571 metal of units and buildings lost (25 of them), twice the army's metal, while
  the army was on defend at home (1392,2720). At 11:00-12:00 the army lost 34 units (2,697 metal) fighting Thuds at
  (4272,1904); the lab replaced most of it, so the army's net metal fell only 720.
- The raid planner chose "no party" 238 times. 11 of its 12 parties were beaten where they stood, each about 24% of
  the army.
- Builders got 1,631 retreat orders (108 a minute). The economy was short of something 78% of the game.
- Against the winners: no scouts or radar by 5:00 (they had 2-8 and 2-3), no defences (2-6), and fewer metal spots
  held at 15:00.
Next: why the army loses its fights at equal-or-lower metal (11:00 against Thuds), and the base lost at 14:10.

The decision tape on the live page (owner: "ALSO VISUALISE THE DECISION TAPE ON THE WEB INTERFACE"): engine calls by
callback group, the engine's time answering them and the events by kind, per 10 s, with the costliest callbacks
(`/api/view/tape`). v1a14: 470-850 orders a game minute from 11:00 to 17:00 (the army's guard posts and ticks first,
named by `decide`), well under `CALLS_MAX`; `Map_findClosestBuildSite` cost 101 ms over 531 calls, the most of any
callback, and the engine-ms spike at 2:40 is one of them. A first count read a command's topic number as its calls
(14,012 "orders" at 14:00): a command's `T` line has a two-word name (`T cmd <topic> <calls> <ns>`).

## 2026-12-08: v1a14 lost at 18:10; shot energy paid in memory; the live page's rates, energy, wind and sims

**v1a14** (real 1v1, Comet Catcher Remake 1.8, Armada against BARb hard Cortex, commit cdb31fe): lost at 18:10.
Spectator: [docs/spectator/v1a14.md](docs/spectator/v1a14.md). v1a13 before it was killed while still loading
normally (its infolog was being written; the memory note now says to compare its mtime with the clock first).
- `Plan::m_binds` never fired: pM stayed 1.00 all game. The mirror case is what happened: metal stood full (1,424-1,622
  of 1,650 at 5-7 min) while energy stalled. Against the same-map winners: banked metal at 5:00 1,424 against 217; our
  lab at 129 s against their 77 s. An Advanced Solar was picked in the stall (t=169).
- The army held the middle against a larger army and was lost; 11 of 12 raid parties "beaten where it stands". Their
  base was never scouted, the ninth game running.
- Leanness held: the most calls of any part `held.def` 10,457 a minute; worst frame 32 ms.
- Radar (the page's new *Covered: radars*): ours stayed at the commander's own 3.1% of the map to ~12:00 (24.9% at
  12:10, back to 3.1% at 18:10). The three 1v1 winners on Comet Catcher built their first radar at 2:45 (57d1df6a), 2:55
  (18a2046b) and 3:34 (ea25036b), 3-5 radars each.
- Next: energy binding with metal full prices metal down and makes the plan stale (the mirror of `m_binds`), judged in
  memory first; then why no radar is built before 12:00 when the winners have one by 3:34.

**Shot energy** (owner: "some armada units draw energy firing"): the world model now pays a shot's energy before it
fires, as Recoil's `CWeapon::UpdateFire` does (`WeaponDef_getCost w 1`). Armada pays it on the Welder, Jaguar,
Platypus, Sentry, Overwatch, Beamer, Dragon's Claw, Razorback, Paladin, Manta, Sabre, Sharpshooter, Thor and the
commander's D-gun. v1a14's tape played 25 minutes in memory: shots took 4,154 energy for us, 9,985 for them.

**Logs and the live page** (owner: queries a minute "the most important chart", events a minute, energy draw by
origin, the wind, "make sure none of the charts are confusing", the simulations in a separate tab, real unit names):
`[ANV-RATE]` (queries and events a minute, by kind) and `[ANV-EUSE]` (energy in use by origin) are new; `[ANV-SIM]`
always carries the wind and whether turbines can be built (Comet Catcher blocks them: we never built one there). The
offline query count equals `[ANV-ASK] asked=` minute by minute. Charts: one legend only for two series or more,
labelled job kinds, ticks that don't repeat. Tabs *Real games* / *In memory*. Unit codes shown as in-game names.
perf_check v1a04 PASS (30 ms).

## 2026-12-08: a plan priced on energy is weighed again when metal binds instead

v1a12 (real 1v1 on Comet Catcher Remake 1.8, loss 18:15) had 2 extractors until 3:51. The three winners on that map
(57d1df6a, 18a2046b, ea25036b) have 3 by 0:52, then 2 Solars and a Vehicle Plant at 1:09-1:22. The commander's plan at
f=2536 (1:24) was priced while the energy store was empty (the converter built at 1:14 had drained it: `pM=1.00
pE=0.560`). Solars were worth 10,955 and an extractor 2,295, so the plan held three Solars before extractor 3. Energy
then filled (1,000-1,500) and metal sat at 0 from 1:50. Each Solar took ~40 s in that metal stall, yet the plan was kept
"as planned" to f=6946 (3:51). The plan was only weighed again when energy *began* to bind, never when the binding input
turned to metal. `Plan::m_binds` now records whether metal bound when the plan was priced. A plan priced on energy
alone is weighed again once energy is at its floor and metal binds (`stale: metal binds where energy did when it was
priced`). Replayed with `decide`, v1a12's plan is weighed again at f=3301 (1:50, `pM=24.42 pE=0.017`) and extractor 3
comes at 2:05 instead of 3:51. It is one named turn, not each stall's end (self103's 245 replans): it fires 4 times in
25 minutes in memory (mturn01), whose opening matches rez08's through minute 6.

Against the same-map winners in memory (mturn01), metal income runs at or above theirs (4:00: 22.7 against 15.8).
The gap is the army: 108 at 5:00 against their 772, with 935 metal banked. Their one Vehicle Plant (build power 150; a
Rover takes 1,100 build time) makes a Rover every ~3.5 s, so something assists it. Our Bot Lab makes a Pawn every
12.5 s, and our builders assist it only from 4:25 (Construction Turrets). Open.

Tests 28 pass; perf_check v1a04 PASS (slowest frame 32 ms, the most calls `q:Unit_getPos@w.refresh` 12,826).

## 2026-12-08: we raise our dead; the raise's energy in the books

The owner: "you are not reviving anything"; then "yes lazarus are expensive" and "on energy". 79 of the 110 1v1 winners
in `runs/replays.db` make a resurrector; the Comet Catcher Remake 1.8 winner ea25036b makes three Lazarus from 11:00. Our
builders now weigh raising a wreck beside reclaiming it (`reclaim_best`): the unit raised is worth its cost, and the raise
costs its energy x `Mod_getResurrectEnergyCostFactor` at the energy price; the raise's draw enters the economy forecast
(`raise_draw`, `sim_state`).

- **The in-memory world models wrecks** (`play.rs`): a death leaves its def's wreck; it is reclaimed step by step into
  the store's room or raised. A raise paid its energy beside the books at first (rez06: the 30 s forecast at 6,488
  energy against 0 in the game, energy bias +891, 34,603 metal thrown away while energy stood at 0). It is now the
  builder's own step in the flows, as Recoil's `UseEnergy`: in use and pull, cut youngest first (rez07: bias +345; rez08:
  -110, metal |err| 264). A wreck kind the recorded game never asked about is answered from the dead unit's def (rez07:
  50 `FeatureDef_*` questions unanswered; rez08: none).
- **Perf**: the wrecks' site checks broke the gate (38 ms at 20:00 against 29 ms at HEAD). A failed site search is
  now kept until a building of ours is begun or gone, or a wreck near a builder is gone (`site_fail` keyed on
  `(base_gen, wrecks_gone)`). An energy site is searched only as far as one can still pay inside the horizon; before,
  the search asked the engine about 3,690 squares, 20.6 ms of a 37 ms frame (v1a04 replayed, f=34201). perf_check v1a04
  PASS, 25 ms. Tests 28 pass.
- **Still open**:
  - rez07's energy stalls weren't raises. In 92 of 256 states the energy stood under 2%, and none of them had a raise
    drawing. At 8:20 the advanced lab drew 300 energy a second against 379 made. That lab came at 6:32, against 9:06
    without wrecks (held4), because the wrecks' metal made it look affordable.
  - In rez08, both stores are full from 15:00: metal income 147-170 a second, 83,457 metal thrown away. The spending
    doesn't grow with the income.
  - The energy price still sits at the converter floor through the stalls. Raises and labs are priced as if energy
    were free.

## 2026-12-08: v1a12 lost at 18:15; leanness, range kept, circling, the party walks together

### v1a12

Real 1v1 on Comet Catcher Remake 1.8, Armada against BARb hard (Cortex): **loss at 18:15**, killed/lost 3,935/15,597
(0.25), below the same-map winners on both economy and army from 3:00 ([spectator](docs/spectator/v1a12.md)). The
v1a11 fixes acted: no false `[ANV-STUCK]` on the commander; 19 raid parties sent and 15 `beaten where it stands` (v1a11:
42/41). Still open, by the note: a Converter at 1:14 (`[ANV-PICK] f=2221 convert:armmakr`) with 2 extractors to 4:15
(winners 7 at 4:00); the army never attacked (`att=-` on all 748 lines), its `enemy=` ~1.5x the truth; energy wasted
while metal stalled; their base never found (eighth game).

### Leanness (owner: "are you still keeping leanness? no more 15k updates per frame?")

No. v1a12's `[ANV-TIME] jobs` at 17:00: `hunt.force` 14,239 calls a minute, over `CALLS_MAX` (13,000), while the v1a04
gate tape passed: it never met 38 members at home. The hunt weighed every prefix of its hunters; it now finds the
fewest that win by halving. Replayed on v1a12 to 18:10: 14,239 -> 1,316. CLAUDE.md has a new section, *Lean and
event-based: a basic requirement*: no part at `CALLS_MAX`, events over timers, halving over sweeps, and every real game's
jobs lines read.

### BARb's approach, read from its code

`docs/barb_approach.md` (a research pass over upstream CircuitAI f4a6ca3a): fixed staggered cadences, decisions held as
tasks and re-taken on events, a threat grid read in O(1), enemy groups by incremental k-means, squads sized by power
against the second-strongest group, hunts bound to their target. Adopt as structure (no numbers): first the threat grid
(our risk questions each walk the enemy list) and hunts held as tasks re-weighed on events.

### Range kept, circling, the party together

- Its own range kept (owner: "are you still handling attack range wisely?"): nothing stepped a unit back out of a shorter
  gun's reach. Now `[ANV-KITE]`. In memory on v1a12's tape, 25 min: 218 steps (Warriors off Halberds, Fatboys off Arrows,
  each 360-440 dps of their fire to none).
- Circling under dodgeable fire (owner's remark on boats and heavy vehicles): `[ANV-STRAFE]`, only for units whose guns
  all fire square to their motion (the mount's cone, newly read). 8 in memory; `play.rs` does not fly shells, so the
  dodge is judged in real games (SCRIPT_SIGHT.md).
- The raid party walks leg by leg, every member waiting at each leg for the rest (`[ANV-GATHER]`, on idle and death
  events): the owner's "P" mode. The engine's gather wait and ctrl-move both read the player's selection, which an AI
  lacks. 11 gathers in memory; the parties are mostly beaten on the way (500-3,000 from their spot), so the next fix is
  what the send weighs (the threat grid).

Tests 28 pass; perf_check v1a04 PASS (slowest frame 28 ms; the most `q:Unit_getPos@w.refresh` 12,795).

### Their income checked against the spots we saw; their economy before their towers

- Why v1a12's army never attacked, read on its tape (`decide`): every building target's guard was their whole army
  (~1,800 strength) and ~1,100 of towers against our pass group's 1,280-1,473, and their unseen commander carried
  17,963-18,091 strength of unseen towers at 9:29 against 1,190 metal of defence in truth (`defM`).
- Their income (`inc=`, now logged `inc=x(seen= com= floor=)`): the commander's chain counted every free spot within
  its walk, those our eyes had seen empty too: 43.3 at 8:00 against 22.7 true. A chain step finished before we looked and
  saw no extractor there no longer counts: 29.5 at 8:00, 45.6 at 12:00 (50.0 true), and what they earned by 9:00 reads
  8,978 against the truth's `m_prod` 8,873. `check_game` prints the estimate beside their true income.
- Their unseen buildings as towers: the unplaced metal is real (their static 5,508 at 8:00, ~700 seen), but it was spread
  at the armed share of what we saw, the towers at the front. The economy their income shows comes off first
  (`their_eco_unseen_m`: the extractors behind it with their upkeep energy, their lab, the energy their spending burns),
  shared with the tier-2 lab race in `econ.rs`.
- The army modes replayed on v1a12 are unchanged by either (543 defend, 64 raid, 59 intercept): the truth's armies stood
  level to 14:00 (3,749 against 3,995). The game was lost on the economy: 2 extractors until 3:51 (the same-map winners 7
  at 4:00, 3 before their lab), the commander on four Solars from 1:50 to 3:51 on an empty store, a Hovercraft Platform
  whose units drew 206 e/s on 90 (the winners: a Vehicle Plant and Rovers). In memory the same tape opens otherwise
  (a Vehicle Plant at f=1, 22.7 metal at 4:00, 108 army): the world model and the engine part at the first pick. Open.

### The army decides on events

- Why the army never held: an event gate existed (`army_dirty`), but any enemy moving in sight woke the army every tick
  (`next_wake`'s `watching`, and the slow pass set `army_dirty` from it), and our own shots and their hits
  (`WEAPON_FIRED`, `ENEMY_DAMAGED`) marked it dirty too. In a middle game it decided 60 times a minute.
- Now it decides again on an event: one of our fighters finished, idle or lost; any unit of ours hit or lost; an enemy
  seen, on radar, gone or killed. An enemy it knows wakes it by walking out of what was weighed: farther than its own
  reach, or one tick's walk if more (`army_moved`). A frame begun, a building or builder finished, our own fire and the
  clock no longer wake it. `[ANV-HOLD] f= held= since f= why=` names what woke it after a hold.
- Measured: v1a12's real tape (`decide`) holds 356 of about 1,080 ticks, what woke it most an enemy on radar (18), a
  fighter idle (16), an enemy off radar (8); `army.attack` 863 -> 798 calls in the 17th minute. In memory on the same
  tape 259 of about 1,465 held; the game went another way (25:00 army 19,209, attacking with 57) than the one before
  (6,549 defending), one game, not a judgement.
- The first attempt (a hash of every input, places included) held 5%: our members and theirs move most ticks. What
  moves a decision is a named change, not any change.
- Tests 28 pass; perf_check v1a04 PASS.

### Two of BARb's structures tried for leanness, measured, and dropped

- **A grid of their armed units by place** for `defenders` (what of theirs reaches a place): the in-memory game came out
  line for line the same, and slower (`held.def` 22 -> 32 ms, `rt.def` 23 -> 35 ms over 25 minutes on v1a12's tape). A
  call walks tens of enemies in ~0.3 us; the grid's lookup and sort cost more. BARb needs it for hundreds of units.
- **The army tick held while its inputs stand** (our members' places and hits, our buildings, every enemy in sight or on
  radar and its place, kills, losses, the army's own state): in self-play 76 of 1,414 ticks held (members' places changed
  on 93%, enemies' on 81%, hits on 52%, enemies seen or gone on 45%); on v1a12's real tape none (`army.attack` 863 calls
  either way). The army costs ~50 ms a game minute; the time is in the builders' search (`jobs` 371, `options` 330,
  `lab` 186 ms in v1a12's heaviest minute), already run on events.
- The lesson: a part's calls are not its cost. Measure its time before changing its structure.
- Found on the way: v1a12's tape fails perf_check's questions-a-unit check from minute 10 (82.4 a unit against 76.3), on
  the code before either change: open.

## 2026-12-08: v1a11 lost at 18:35; a builder at its frame is at work, a raid leaves no fight

### v1a11

Real 1v1 on Comet Catcher Remake 1.8, Armada against BARb hard (Cortex): **loss at 18:35**, killed/lost 0.20, below the
same-map 1v1 winners on both economy and army from 3:00 (docs/spectator/v1a11.md). The army never had the larger
force, so the `raiders` term of 962e630 had nothing to act on. What the spectator found, and what changed:

- **The commander dropped its own extractor frame.** `[ANV-STUCK] f=2310 site (1024,2416) best=417`: the path was
  measured to the frame's blocked centre and the commander, building from 161 off and shuffling, was called out of
  reach (the third game running at this site). The frame died at 1:31 and the commander walked 690 to the lab and back.
  A builder within its reach of an unfinished frame at its site is at work now, moving or not. Also the "frame at the
  site" test read `d2 <= 64 x 64` with `d2` the distance (game.rs), so any frame within 4,096 counted. Replayed
  (`decide --to 4:00`): no `[ANV-STUCK]` in the opening.
- **Raids sent from a fight at home.** 42 parties were sent and 41 ended `beaten where it stands`, 54 lines to the
  extractor at (5664,768), most 2-10 s out at (2400-2800,2400): the smallest party that won at its gather point was
  beaten a tick later by the next of their raiders in our base. A member with an enemy seen or on radar in reach is
  not free (counting unseen enemies' discs, none was free from 7:05 on: replayed and dropped), and the send now weighs
  what meets the party at each tick's place along the walk. Replayed to 18:30: 42 sent / 41 beaten -> 10 / 9, the rest
  beaten 20-80 s out after fighting, one extractor killed.
- **BARb resurrected 45 of our units** (4,586 metal), added to SCRIPT_SIGHT.md.

The live page has two new charts. **Repair**: health that builders gave back to finished units, and its worth in metal
(the harness's `rep_hp=`/`rep_m=`, games from this one on). **Area covered**: each side's share of the map within
weapon range of its armed units, of its towers and of either, overlapping ground counted once (from the unit history
and the weapon defs). In v1a11 at 15:00 we covered 8.5% with units and none with towers; BARb covered 34.8%.
Tests 28 pass; perf_check v1a04 PASS (28 ms).

## 2026-12-08: how the players move their armies; the raid at home is a fight both ways

- **Study** (owner: "study real player army movement"): new tool `tools/army_moves.py` over the deep capture (15 winners
  and 15 losers of the deep 1v1s, three Comet Catcher Remake 1.8 games captured for it with `replay_db.py deep --map`)
  and our seven real 1v1s (v1a04-v1a10). The winners' army centre stands at 0.4-0.5 of the way to the enemy start,
  the leading group at 0.6-0.8, their damage lands at 0.6-0.75, they keep 2-3 groups and pull back in 2 of 15 games
  (losers 10 of 15). Ours stands at 0.1-0.2, fights at 0.15-0.35, one body from 15:00; 87% of our damage hits their
  army (winners 56%, 19% their constructors). On Comet the place is not the rule: ea25036b's winner held its own
  half while the loser pushed and spent itself. Findings and reasons in REPLAYS.md; `overview.py` runs the tool on our
  games (`--ours ours-<run>:0`, needs the deep capture); `--log` reads an in-memory game's `[ANV-ARMY]` modes.
- **The raid at home is a fight both ways** (army.rs `eval`): the attack counted what the rest of their army takes from
  our base while it is away (`home_lost`) and not what those raiders lose to what stays: now `raiders`, all of them
  in `raid_t` when home is the stronger, else the square law's share. v1a10 f=40027 read `killed=2412 home_lost=4991
  home=7404/5091` and stood home with 24,579 against 6,917. Replayed on v1a10's tape (`decide --to 23:00`): attack
  67-98% of decisions at 17-22 minutes against the game's 2-10%. In memory, self-play, three distinct games from the
  v1a04-v1a10 tapes (rk / bba): it moves out at 12:00 against 15:00 and the games end 23:32 / 18:25, 28:27 / 20:40,
  22:46 / 26:19; its earlier attack traded 60 killed for 63 lost at the middle claims (12-17 minutes; standing there in
  `defend`, 74 for 38). Kept as the missing term it is; the open gap is whether the fight at the place pays.
  Tests 28 pass; perf_check v1a04 PASS (slowest frame 30 ms).

## 2026-12-08: v1a09 and v1a10 lost on the enemy-loss valuation; a lab's order on its way counts

- **v1a09** (real 1v1, de355b3): **loss at 25:45**, killed/lost 0.30, below the same-map winners on both from 3:00.
  Extractors 1 / 1 / 2 at 2:00 / 3:00 / 5:00 (winners 3 / 5 / 10). Their base was never found (`bases=0/1` to the end),
  so `kill_worth` never had a turret, converter or fusion to rank: 28 of 31 raid sends went to extractors, and the
  attack was never taken. Spectator note `docs/spectator/v1a09.md`.
- **v1a10** (real 1v1, de355b3, the owner's game for the valuation): **loss at 35:46**, killed/lost 0.09, below the
  winners on both from 3:00. Extractors 2 / 2 / 5; first lab a Hovercraft Platform at 134 s (winners 77). Their 20
  Construction Turrets, 7 converters, 5 Fusions and 19 Advanced Solars stood 360-1,020 from their start, which no unit
  of ours ever saw: 49 of 77 scout sends went to one corner 1,210 from it. The worth moves a target little above its cost
  (a Solar 151 against 150): their income buys a building back in seconds. Our army stood above every same-map
  winner's from 12:00 to 26:00 and still read `att<0` (f=43207: 28,930 against 7,672, the best target an LLT against
  `home_lost=27291`). Spectator note `docs/spectator/v1a10.md`.
- **A lab's order on its way counts as held** (`lab_queued`, econ.rs). The forecast counted a lab only while the engine
  showed its order, which comes up to 30 frames after it is sent. At f=3166 of v1a09, 16 frames after the first
  Rocketeer was ordered, nothing drew in the forecast (`flows=-`), the decision read `nothing short` with 70 metal in
  store against the lab's 9 m/s, and the commander dropped every extractor for a Hovercraft Platform it never finished.
  The decide line now logs the gaps it read. Replayed: `energy and metal short (gap 450 metal-eq and metal 381):
  armsolar,armmex`. In memory on v1a09's tape, 12 minutes, both teams our code, one change apart (lq00 / lq01): team 0's
  metal income 13.5 / 15.8 at 3:00, 19.1 / 27.2 at 5:00, 43.3 / 37.1 at 8:00, 68.6 / 68.6 at 12:00. Tests 28 pass;
  perf_check v1a04 PASS (slowest frame 30 ms).
- Next, from the two notes: find their base (the scout road returns to the same empty corner); check the attack's
  `home_lost` against what home actually loses; stop re-sending a raid party to what beat the last one (the same Solar
  15 times in 6 minutes).

## 2026-12-08: the real 1v1 v1a08 lost at 29:31; targets by what their death takes

- **v1a08** (real 1v1 against BARb hard, Comet Catcher Remake 1.8, 9cd0a55): **loss at 29:31**, killed/lost 0.17 (8,408
  against 50,507), the commander killed at its base by a Goliath unseen. Below the same-map winners on both from 5:00
  (v1a07: 3:00). Spectator note `docs/spectator/v1a08.md`.
  - The wall fix acted: no pocket at any minute (`walled.txt`). The commander began 9 extractors in 8 minutes (v1a07: 1).
  - The first-raider fix acted: the lab's first pick read `raid=4202` and the first armed unit came at 78 s (winners
    85-110). The first lab was a Hovercraft Platform, so the army was mostly Skimmers.
  - Extractors 2 / 5 / 6 at 2:00 / 3:00 / 5:00 (winners 3 / 5 / 10). Eight were lost at 5:12-13:07 to single Incisors in
    sight; that loss is the 5:00 swing.
  - The metal store was full at 12-20 min (`banked=2497/2500`) while the labs made Skimmers and Fleas; we had fewer
    constructors than the winners every minute.
  - The only real attack (f=26497, `ours=7891 enemy=8059 unseen=687`) met 9,218 and lost half the army in 6 s.
  - Their base was found at 12:12.
- **Targets by what their death takes from them** (owner, 2026-12-08: "the high value targets are enemy construction
  turrets, converters, advanced fusions, fusions, constructors").
  - Before, the attack weighed a target and the buildings under its tower at cost alone, and raid parties went only for
    extractors.
  - `kill_worth` (army.rs) is a unit's cost plus what it makes until their income buys it back (its cost over their
    income, at most the horizon). What it makes: its metal and energy, a converter's metal, an extractor's at its spot,
    and a builder's share of their income (its build power over their known build power).
  - The attack ranks its candidates and counts `taken` by it. Raid parties now also weigh every unarmed building of
    theirs except labs (`[ANV-RAIDP] end ... the target is gone`).
- **In memory on v1a08's tape**, 30 minutes, both teams our code, one change apart (kw00 / kw01):
  - the Armada side at 25:00: killed/lost 39,485 / 60,551 against 79,082 / 59,767; metal income 59.5 against 230.4;
  - Cortex at the end: 31 Advanced Solars, a Fusion and 28 Mohos standing, against its commander and 14 extractors;
  - raid targets in kw01: 26 extractors, 17 Exploiters, 15 Advanced Solars, 5 Advanced Radar Towers.
  - Tests 28 pass; perf_check v1a04 PASS (slowest frame 31 ms).

## 2026-12-08: the real 1v1 v1a07 lost at 13:39; the commander walled itself in

- **v1a07** (real 1v1 against BARb hard, Comet Catcher Remake 1.8, e76f803): **loss at 13:39**, killed/lost 0.34 (2,201
  against 6,388), the commander killed at its start by a cormist. Below the same-map winners on both from 3:00. One
  extractor from 0:23 to 5:00 (winners 3 / 5 / 10 at 2:00 / 3:00 / 5:00). Spectator note `docs/spectator/v1a07.md`.
  - The extractor-radius fix acted: energy was never at 0 in 1:15-2:00 and the 2:00 bank was 120 (winners 190). It
    overshot: 5 Solars before the lab (winners 2), energy wasted 107/s at 1:00.
  - **The commander walled itself in** with its own Solars from 0:56 to 7:26: the plan's extractor at (1392,2720) and
    Solars at (1352,2552), (1416,2616), (1272,2568), (1304,2728) about it at (1349,2619). Six `[ANV-STUCK] out of reach`
    walks from f=2340 to f=6510; `[ANV-RESCUE] rate=0.0` while the Bot Lab was raided 200 away. It got out when the lab's
    death blast took the extractor. `walled.py` showed the pocket at 1:00 (7 squares at (1356,2644)).
  - Cause: every site is tested (`walls_any`), but the test dropped any block overlapping the new body as "a plan for
    the same ground" (self136). Our bodies are the def's footprint, and the engine set the Solars 64 apart with 80-elmo
    bodies, so the second Solar's corner met the first's, the first left the test, and the ring read open. Replayed with
    `decide` and set in a unit test, both the search and its reference flood said "no wall"; an independent flood shut
    7 corners at the second Solar.
  - Fix: only a block whose centre lies on the new body is that ground's plan (`Rect2::holds_centre`), in the test, its
    reference and the kept answers' reach. Test `v1a07_corner_neighbour_walls`.
  - The in-memory world has no pathing, so a walled builder still walks there (listed unmodelled).
  - Not yet worked: their base never found (19 scouts, 11 dead); the first Construction Bot began a Vehicle Plant and
    an Advanced Bot Lab at 4.3 metal/s (`kept=287598`), finishing neither.
- **The lab's first fighter.** In memory on v1a06's tape the lab read `raid=0` at f=2610-3750 and made two Construction
  Bots before its first Pawn (145 s). `raid_first` sets the arrival to the first raider's walk after `first`, so in
  `raid_by` `left` is 0 except for rounding, and its sign decided whether any raid was forecast. Within one engine
  frame now counts the first. In memory on v1a07's tape with both fixes: first armed unit 87 s (winners 85-110), metal
  income 13.5 / 14.4 / 20.4 at 3 / 4 / 5:00 (winners' median 13.5 / 15.8 / 22.7), army 183 / 345 / 615 (341 / 547 /
  772). Tests 28 pass; perf_check v1a04 PASS (slowest 31 ms).

## 2026-12-08: the real 1v1 v1a06 lost at 24:46; the plans' extractors made no metal

- **v1a06** (real 1v1 against BARb hard, Comet Catcher Remake 1.8, 83ebaf4): **loss at 24:46**, killed/lost 0.25 (8,546
  against 34,635 metal), the commander killed at its start by a Reaper in sight. Below the same-map winners on both from
  6:00 (v1a01-v1a05: 4:00). Extractors peaked at 28 at 14:00, above the winners' 25 for the first time in the series, then
  fell to 15: 47 lost, 37 of them to single Incisors in sight. Spectator note `docs/spectator/v1a06.md`.
  - Scouts taking an open road did not act: their base was found at 3:26 by the hunt over the likeliest starts, and the
    rule runs only while no lab of theirs is seen. After that, 20 single scouts went to their base one by one and all
    died on the road past two LLTs we had logged at 8:01 (open: weigh known towers on a send's road).
  - A claimed spot as a front's worth acted: the army held (2608,2176) at 8:00-8:50 and (2400,2832) at 10:00-14:51.
- **The opening's bank (vs_winners' top gap five games running: 2:00 bank 823 against 190):**
  - Cause: in the plan search's forecast every planned extractor made no metal. `job_flow` took the spots under the
    extractor's footprint (64), and on this map a spot's centre lies 80-93 off where the extractor is placed.
  - Effect: the plan's metal ran dry, its lab stood waiting on metal with energy full, and no plan could show the energy
    it lacked. The game had the opposite: energy 0 at 1:15-2:00 with 600-860 metal banked. Replayed at v1a06 f=376, all
    34 extractor flows read `gm=0.00`.
  - Fix: an extractor's metal is the spots within the engine's extraction radius, as the extractor's own site check
    already reads it (`foot.max(g.extractor_radius())`).
- **In memory, same tape, one change apart** (unfixed / fixed / same-map winners' median):
  - 2:00 energy income 77 / 117 / 120;
  - 2:00 bank 462 / 200 / 190;
  - 5:00 metal income 18.8 / 21.4 / 22.7;
  - 5:00 army 378 / 449 / 772.
  - The first armed unit now comes later (77 s / 133 s / 96 s): next to look at.
- Tests 27 pass. perf_check v1a04 to 41:00 PASS (slowest frame 27 ms; the most calls a minute Unit_getPos 12,771).

## 2026-12-08: the real 1v1 v1a05 lost at 23:57; scouts take an open road; a claimed spot is a front's worth

- **v1a05** (real 1v1 against BARb hard, Comet Catcher Remake 1.8, 0bd50db): **loss at 23:57**, killed/lost 0.25. Our
  commander was killed by a Cortex rocket bot (corhrk) that showed in radar and was never in sight. The spectator's gaps
  (`docs/spectator/v1a05.md`):
  - We guessed their start at (6626,3118) and never corrected it. BARb stood at (6899,684), and all 8 scouts died on
    the way.
  - With nothing seen, their army read 10-15 (`budget`) against a true 344-2,038.
  - 66 extractors were lost at 11:00-20:00 to Grunts and Maces while our army stood at home. Against the same-map 1v1
    winners: a bank of 829 at 2:00 against their 190, and only 4 extractors from 2:00 to 5:00.
- **A held road holds one start, not every start** (`scout`, army.rs `scout_alts`): when the likeliest start's road
  runs past a death point, the scout looks at the best start left whose road is open. On v1a05's tape the next scout
  goes up the north road to (6626,72) at 2:41. Before, one Tick dead at (3975,3136) kept every scout home until 10:17.
- **A spot being claimed is worth the extractor going up there** (defend fronts, army.rs): on v1a05's tape at
  f=19837 the army holds (3456,3648), where their Maces walked; before, it read `w=0/g=0.98` there and stood at our
  start.
- Checks: tests pass; `perf_check` v1a04 to 41:00 PASS (slowest frame 32 ms; the most calls in a minute:
  Unit_getPos 12,764).
- Open: the army estimate with nothing seen; the opening bank; the answer to their tier 2.

## 2026-12-08: the real 1v1 v1a04 lost at 41:10; nothing at 13,000 a minute on its tape; v1a04 the new gate tape

- **v1a04** (real 1v1 against BARb hard, Comet Catcher Remake 1.8, 402a8db): **loss at 41:10**, killed/lost 0.10. Our
  commander was killed by a Goliath we never saw. The spectator's gaps (`docs/spectator/v1a04.md`): no answer to their
  tier 2/3 (no fusion, no range to match it); the attack weighed targets without their defences; no scout from 8:52 to
  25:59.
  (v1a03 hung in loading before frame 0 and left no game.)
- **Nothing runs 13,000 times a game minute on v1a04's tape** (owner's rule; replayed, `perf_check`). Before → after:
  - `walk_len@reclaim.weigh` 33,176 → gone: a wreck whose straight line already outlasts the enemy's reach is not walked.
  - `tower.raid`/`tower.behind` 24,841 → gone: the tower sites read `Brain::tower_gen`, bumped by a building done or
    lost, an armed one begun, or a fighter or the commander lost, not every unit begun (150 weighings in 4 minutes).
  - `att.*`/`army.route` 24,840 → 11,514: attack targets in reach of a better one of the same class (building, mobile)
    are one target (86 of 112 targets at 41:00 were constructors side by side).
  - `Unit_getPos@w.refresh` 19,290 → 12,764: a finished mobile unit not hit and with no armed enemy near is read every
    other pass (119 of 126 moved at each read).
  - `lab.cvall` 13,272 lookups → gone: a lab's constructor streams kept per news (`cvs_cache`).
  - v1a02's `held.def` 13,386 → 11,108: the commander's spot hold through the memo, and a mobile enemy first seen or
    killed is no longer spot news (75 a minute; it is read where it stands at the next news, as its moves are).
- `perf_check` v1a04 to 41:00: PASS, slowest frame 31 ms. v1a01/v1a02 still fail the growth rule by 3-30% in a few
  minutes past their first half, as before these changes. In memory 60 minutes run in 13.1 s (team 0 at 49 extractors,
  team 1 at 9). Tests 27/27.
- **Scouts again after a death on the road.** One Tick dead at (5215,1529) at 8:52 held every road to their starts closed
  until 25:59: a death point was let go only when one of ours saw it (82 members weighed, none sent). A first death is
  now let go once we know more of their buildings than at the death; a second within a sight of one before still holds
  until seen (gate06's ten dead in turn). Replayed v1a04 to 30:00: 63 sends (the tape had 12; replayed orders don't move).
- **v1a04 is the new gate tape** (`perf_check runs/v1a04/g00:0 --to 41:00`): v2a03 leaves its tape at 6:00.

## 2026-12-08: v1a02 lost at 22:40; nothing runs 13,000 times a minute; their commander hunted; spots counted once

- **v1a02** (real 1v1 against BARb hard, Comet Catcher Remake 1.8, 36596c3): **loss** at 22:40. The commander died at
  home to a Banisher in BARb's tier-2 push. Killed/lost 4,957/23,117 metal (0.21). No defensive building all game. Under
  the same-map winners on both from 4:00. Spectator: [docs/spectator/v1a02.md](docs/spectator/v1a02.md).
- **Nothing 13,000 times a game minute** (owner: "nothing is allowed to run 13k a minute"). `perf_check` fails any
  `[ANV-TIME] jobs` part at `CALLS_MAX` (13,000) or more. What ran that often was the same work again for news that
  changed nothing:
  - Spot holds, extractor facts and a constructor's spot values are forgotten at a spot news but not at a claim
    (`Forget::SpotNews`). 81 of 85 news were claims (v1a02 replayed, 19:00), and each one wiped every spot's value
    (`cv.hold` 38,778 calls a minute).
  - The hold memo is not keyed by the whole-army share (`whole`), which is the answer only where nothing of theirs
    comes. `held.def` was 14,427 a minute.
  - Each spot is one job of the kind worth most there. Each spot was valued at both prices in one walk.
  - Walks from labs and sites to spots are kept (`ground_walks`).
  - Raider saves are searched best first.
  - The busiest parts afterwards: v1a01 `rd.guard` 12,663; v1a02 `att.path` 11,160. Slowest frames 32 ms (v1a01) and
    28 ms (v1a02).
  - The questions-per-unit growth rule still reads over from minute 12 on v1a02, as it did before. Its base is minutes
    9-11, before any fight, and the over-minutes are the fighting minutes (intercepts).
- **Spots counted once.** A constructor's spot was one job per extractor kind it builds (a Metal Extractor and again an
  Exploiter or Twilight), so its schedule took the same spot twice and every lab's constructor value was about doubled.
  - In memory on v1a01: team 0 (Armada) has 20.4 metal/s at 5:00 (HEAD 13.5).
  - Team 1 (Cortex) now opens with a Hovercraft Platform (`corhp v=15595`, Bot Lab 9,847, HEAD's Bot Lab 37,227). Its
    fast Construction Hovercraft reaches spots first.
  - Then it fed 31 of 32 Halberds and 26 of 30 Construction Hovercraft one at a time to team 0's army at its own base by
    10:00. Open: an army that can't win at home trickling into the fight.
- **Their commander hunted.** With every building of theirs dead, the army stood at their start box while the commander
  walked away. The in-memory 1v1 on v1a02 ran to 40:00 unfinished (m1v1n).
  - Each look is now kept with its frame. A look rules a building out for good, and the commander out of a disk that
    shrinks with its speed since the look.
  - The army and the scout go to the nearest point no aged look covers (wiki *army*, *scouting*).
  - In memory: v1a02 won at 17:33 (m1v1o), v1a01 at 13:09 (m1v1p, was 30:42).

## 2026-12-08: the real 1v1 v1a01 lost; raiders in sight went unanswered; the save counts their reaction time

- **v1a01** (real 1v1 against BARb hard, Comet Catcher Remake 1.8, 9ddd012): **loss** at 38:17. Killed/lost 14,361/56,730
  metal (0.25), 113/414 units. First lab at 82 s, inside the same-map winners' 70-82 s (v2a03-05: 139-154 s). Under the
  winners on both from 4:00 (11.2 metal/s against 15.8, army 259 against 547). The army passed the winners at 13:00 and
  stayed above them to 27:00, but extractors fell from 23 at 12:00 to 7 at 19:00 (68 built in the game). Spectator:
  [docs/spectator/v1a01.md](docs/spectator/v1a01.md).
- **Why the extractors went:** `game_view.py blind v1a01`: from 12:00 to 19:00, 16 extractors were killed by single
  Grunts and Blitzes (some of them ours, revived by BARb: `rev=77 rev_m=8726` by 23:00). The killers were 67-100% in
  our sight and none was targeted. The army sat on `defend` for 248 ticks, with no intercept. The save's guard counted
  their whole army as walking to the extractor from our first step (`react` 0). Our estimate of it was 7,110 in strength
  against ours 4,539 (harness f=27000: their army 4,675 metal, ours 4,608), so every save read `keep<=0`. The intercept
  now counts the guard from when the raider sees ours coming, as the posts already did (wiki *army*). Replayed on
  v1a01: intercepts in minutes 12-18 (43 ticks; a Grunt at a Moho `keep=0.73`), until the replay leaves the game.
- **The army never attacked** (`att=-` on all 35 targets: the least guarded target's guard `gs_min` 8.5k against a body of
  1.8-4.5k). The same overestimate holds it; open.
- **Speed:** the lab valuation valued its fighters at every metal level of the constructor stream, 19 valuations taking 25
  of a 45 ms frame (v1a01 replayed 25:00). A lab makes whole units: the force of each whole count is kept for the frame
  and the part unit read between two counts. The guard of the save is worked out only for a pair that can still pass
  the raider's runner-up. perf_check on v1a01: slowest frame 31 ms (was 45). The questions-per-unit check reads over
  (asked again 24-26 against 23.9 in minutes 19-23) only past where the replay leaves the game (units sent to intercepts
  stay put in the recorded answers). The replay parts at f=1 by rounding (`v=77714` against `77713`), so v1a02 records
  the new gate tape.
- **Raid paths:** 35 `blocked` steps of 298 `[ANV-RPATH]` lines in v1a01; the spectator found steps marked for a path to
  themselves (7) and the set never reset by target; open.

## 2026-12-08: the real 2v1 v2a05 won; raid walks from a blocked trunk step; units killed by count; on to 1v1

- **v2a05** (real 2v1, Comet Catcher Remake 1.8, e549cc2): **win** at 23:42, BARb's commander killed in its base by a
  Mauser shell with 62 of team 0's units there; both commanders lived. Killed/lost 20,021/35,763 (0.56; v2a04 0.31).
  Against the 3 same-map winners: under them on both from 4:00 (team 0: 11.2 metal/s against 15.8, army 220 against 547);
  team 0's army above theirs from 13:00, its metal from 17:00 (102 metal/s, 47 extractors at 22:00); team 1's army from
  14:00, its metal never (30-39 metal/s 10-22:00 with 5 -> 28 builders). The face filter acted (`no job for it: the next`
  184 and 494 times; the commander passed `armmex@7456,784 v=-1131180`, 5,530 out, and lived), the turret fix acted
  (first turrets 4:39 and 4:55; winners 6.2). Still: first labs at 139 s and 154 s (winners 70-82 s), tier 2 at 5
  extractors on both teams (winners keep one lab to ~10), the refused commander weighed again 112 times with nothing to
  do. Spectator: `docs/spectator/v2a05.md`.
- **Raid walks from a blocked step.** perf_check on v2a05: the slowest frame 49 ms at 22:39, `raid_paths.miss` 115 walks:
  team 0 walked the same 15 empty raid paths again at nearly every building lost (`walks new=15 gone=1`). The engine
  answers no path only when its search never leaves the start's node and that node is all impassable (Recoil
  `QTPFS::PathSearch`, `havePartPath`; a goal it can't reach still gets a partial path, `badGoal`): the trunk steps the
  tails leave from were blocked (the raid's way in is where the fights left their wrecks), which our own footprints don't
  show. A step whose walk returns none is now marked, and the walk leaves from the next open one; the marks are bounded by
  the trunk's steps and let go with it. The tape can't test a new walk (`decide` answers a question the game never asked
  with no path: both a goal-radius try and this one read as every path empty), so the engine's rule is the evidence and
  v1a01 its check (`[ANV-RPATH] step N ... blocked`). perf_check on v2a05 now: slowest frame 34 ms, the replay off the tape
  (1,473 picks against 397 live): v1a01 records the next gate tape.
- **Units killed and lost by count** on the live page and in the harness line (`killed_n= lost_n=`), beside the metal.
- **Next: 1v1 against BARb hard** (owner, 2026-12-08: "play 1v1 vs barb hard"), v1a01 on Comet Catcher Remake 1.8.

## 2026-12-08: v2a04 lost; no decided job below zero at face; the commander's warp-in in the world model; live page stats

- **v2a04** (real 2v1, Comet Catcher Remake 1.8, 32f7521): **loss**. Team 0's commander was killed at 23:27 at
  (4745,1842), 2,800 elmos east of its start, by a Goliath chasing it since 19:32; team 1's at home at 51:18. Killed/lost
  8,854/28,534. Against the 3 same-map winners: under them on both metal and army from 4:00 (team 0: 6.6 metal/s against
  15.8, army 216 against 547). The turret fix acted (`alt=398/1177 tur=1.43`; first turrets 7:26 and 10:45, against
  20.7-22.0 min in v2a03; winners 6.2), but team 0 still put up a Vehicle Plant on 8.9 metal/s before it. Spectator:
  `docs/spectator/v2a04.md`. Tool fault noted there: in a 2v1 the harness froze killed/lost at the first commander's death.
- **No decided job below zero at face.** With no site paying, a decided kind went to its nearest site whatever its value;
  the nearest extractor left was in BARb's half (`armmex@7456,800 v=-55112 kept=63 risk=55251`, 573 such picks). Now a
  site under zero at face (the builder's risk counted) is no job of the decision, which passes to the next. In memory:
  1v1 on vs115's tape won 28:59 (m1v1l; m1v1j 29:49), picks 776 (443; 1705 when first dropped at the pick, which left
  builders idle and weighed again at every building).
- **The commander's warp-in** (world model): BAR's spawn gadget holds the commander stunned 3 s (`Game.spawnWarpInFrame`
  = 90). Memory's first build began at f=32, the engine's at f=106-120; now at f=90 (m2v1k). See the wiki (*offline*).
- **perf_check** on v2a03 leaves the tape at 6:00 (f=10801, the new decision picks elsewhere) and its late frames are judged
  on unanswered questions (FAIL, 61 ms at 28:00); v2a05 records the new gate tape. Long games' slow frames are the army's
  (`worst_parts=0/0/0/0/442` at 37:00 in m2v1n, 600 units; v2a04 on the old code: 2,528 frames over 33 ms): next.
- **Live page** (`tools/live.py`): build power standing and in use, energy:metal, converted energy and its metal,
  reclaimed metal and energy, revived, walked, produced and wasted, per team and totals, and a dark/light toggle. The new
  figures come from the harness (`zz_ai_test_harness.lua`) from v2a06 on.

## 2026-12-08: the real 2v1 v2a03 lost; the turret against a second lab; v2a03 the new gate tape

- **v2a03** (real, 2 Anarvā Armada against BARb hard Cortex, Comet Catcher Remake 1.8): **loss**, team 1's commander
  killed at home by a Karganeth at 29:09, team 0's at ~35:22; killed/lost 16,246/55,084. Against the 3 same-map winners:
  under them on both metal and army from 4:00 (team 0: 4.3 metal/s against 15.8, army 322 against 547); labs at 139 s and
  156 s against their 70-82 s; both metal stores full at 2:00. Spectator: `docs/spectator/v2a03.md`.
- **Construction turrets** against the winners: their first at a median 6.2 min on Comet Catcher (3 of 3), 4.7 min on all
  maps (106 of 110), 2 standing by 8:00, 3 by 12:00; ours at 22.0 (team 0) and 20.7 (team 1), none before 20:00. Two
  second labs took the metal instead (team 1 Bot Lab at 3:10, team 0 Hovercraft Platform at 4:41).
- **Cause:** the lab's turret alternative (`alt`) was priced only from finished builders: the commander has no turret
  among its options, and team 0's Construction Vehicle was still in the lab, so `alt=inf tur=inf` and the second lab won.
  Now priced from every builder of ours, done or under way, and what our finished labs make. Replayed (`decide`): team 1's
  second Bot Lab at f=5086 `v=8357` -> `v=-374`, a Solar taken; team 0's platform at f=6181 still wins (`alt=25805`: its
  units valued twice the Vehicle Plant's against what was seen, a different output, not a twin).
- **`nosite=armnanotc`** was logged whenever any one lab had no turret site, beside the turret taken at another (team 1,
  20-30 min, 79 picks); now only when no lab has one.
- **In memory** the fix changes nothing: the 1v1 mirror (m1v1j) is m1v1i (won 29:49, turrets at 3.7-3.9 min), the 2v1 on
  v2a02's tape (m2v1j) is m2v1h (won 23:25). The 2v1 on v2a03's tape is lost at 37:03 with and without it (m2v1i, m2v1base).
  The world model never reaches the real game's state: its first labs stand at 1.5-2.2 min, a constructor is out before the
  second lab is weighed; the real labs stood at 2.3-2.6 min with the commander the only builder at 3:10. That opening gap
  is the model's next fix.
- **Gate tape:** v2a03 (recorded by 0851f39, the first three-team gate tape); vs109's replay leaves the game at f=1 since
  the first-second change. `perf_check runs/v2a03/g00:0 --to 35:00` PASS, slowest frame 22 ms at 30:00, 35 minutes
  replayed in 10 s.

## 2026-12-08: the first second as the engine has it; the memory wins re-earned

- The short real check game chk208 (2v1, Comet Catcher) opened with the Vehicle Plant at f=1, where memory opened with a
  Solar. The world model published frame 0 as the first second's income (1.0 energy, then 30 with the scale fixed), while
  the engine reports 0 until its first team update (`eFree=0.6` at f=1). play.rs now publishes nothing before the first
  whole second. Memory then reproduced the engine (lab first) and lost the 2v1 (sim m2v1g, 20:21, team 0 at 2.0 metal/s
  to 3:00): the earlier memory wins rested on the model's frame 0.
- The decision now reads the facts before the engine's first measure, as the forecast's start already did (`e_inc`,
  econ.rs): the Solar first again, for the engine's reason. In memory: the 2v1 won (m2v1h, 23:25), the 1v1 mirror won by
  team 0 (m1v1i, 29:49; lab 71 s, 3 extractors before it, same-map winners 70-82 s and 3).
- perf_check vs109 FROZE (no pick at minutes 2 and 37): its replay leaves the recorded game at f=1, so the gate tape is
  re-recorded by the next real game (v2a03).

## 2026-12-08: the opening's order from the decision: what pays the spend, and the first lab

- `decided` (econ.rs): "nothing short" now offers energy with the spending (no extractors, no converters), and with no
  lab of ours the labs join every short decision. In memory on vs115's tape, team 0 (sim m1v1h) against the same-map
  1v1 winners (`vs_winners`): extractors before the lab 0 -> 3 (winners 2/3/3), energy 0 -> 2 (2/3/4), lab 19 -> 81 s
  (56/63/71), first armed unit 226 -> 82 s (77/96/120). Still behind: energy at 2:00 77 (129/164/195), army at 3:00 129
  (234/361/430), metal at 5:00 14.5 (19.7/24.5/28.6). The mirror is lost at 21:15 (team 1, same code).
- The 2v1 in memory still won (sim m2v1e, v2a02's tape, 27:29). Tests 27 pass; perf_check vs109 PASS (slowest 23 ms).

## 2026-12-08: no static openings; the enemy's tier; the engine's energy cycle; the first 2v1 won in memory

- Static openings removed (owner: "remove static openings"): `brain/opening_gen.rs`, `tools/gen_opening.py`, the
  copied start, the queue-ahead (`[ANV-QUEUE]`) and the player's lab queue are gone. Every building is the live decision.
- The enemy's tier drives ours (owner: "enemy going t2 and t3 are your greatest worries"): up a tier when theirs is
  above, or when their unseen buildings plus their income over our next lab's build time reach their next-tier lab's
  cost. With energy and metal both short the options are both.
- The world pays at an empty energy store as the engine's slow-update cycle does (`cycle_paid`). Read as the oldest
  first, the lab took all and seven extractors made nothing for four minutes (sim t2g: 2.0 metal/s 2:00-4:00); with the
  cycle (vs115 tape, 1v1, sim t2h) 4.8 / 8.9 / 15.8 metal/s at 2:00 / 3:00 / 4:00, 68.6 at 15:00.
- The world plays alliances from the tape's setup (`--teams 3` on the v2a02 tape: two of ours against one).
  - sim m2v1a: LOST at 19:05. Team 1 stood idle all game: it was never told its ally's start (`Anv_allyStarts` answered
    empty), chose the same (1958,1378), and its plant order there was refused for 8.6 minutes.
  - sim m2v1b (allies' starts answered from the world): **WON at 24:23** (winners 0,1). Team 1 started at (1378,1378).
    Metal income, teams 0 / 1 / enemy: 11.2 / 7.1 / 7.7 at 3:00; 36.4 / 29.5 / 50.9 at 8:00; 61.7 / 37.9 / 59.4 at
    15:00. The 72,000 frames took 29.9 s.
- The tier rule went up far too soon. In a 1v1 in memory (vs115 tape, sim m1v1a) the first constructor went to a tier-2
  lab at 1:16, where the 1v1 winners' first came at 7.2 min at the earliest tenth (12.7 median; 41 of 110 built one).
  Three fixes:
  - our lab's time at every builder's power;
  - their income only over the time ours takes beyond theirs;
  - their unseen metal less what their income shows they own.
  The enemy's commander chain now puts up their lab and the energy for each extractor's upkeep: their income read 22.7
  at 3:18 against 12.4 true. Now the rule fires at 4:42 (sim m1v1e).
  - Our side of the mirror at 8:00: 43.3 metal/s, against 27.2 before (m1v1b). It still lost the mirror at 23:44: team 0
    is behind from 3:00 (7.9 against 12.4 metal/s; the winners' median is 12.6).
  - The 2v1 still won (m2v1d, 25:29). Team 0 made 95.3 metal/s at 15:00, against 61.7 in m2v1b.
- perf_check vs109: PASS (slowest frame 22 ms).

## 2026-12-07: v2a02; the commander builds what the player's commander built; allies split the spots

- v2a02 (real, the same 2v1): LOSS at 37:10, below the same-map winners on both from 3:00. Spectator:
  [docs/spectator/v2a02.md](docs/spectator/v2a02.md).
  - No empty picks: the refused-site fix acted. Team 1's opening Solar was refused again (f=1142) and the next step was
    taken in the same frame.
  - The team tag did not ship (the edit to `Game::log` was not applied), so the log is mixed. The spectator split it by
    unit ids.
  - Both of ours queued their second extractor on one patch at f=1. The labs came at 215 s and 161 s, and the first
    constructors at 260 s and 206 s (winners 77.5 s and 106 s).
  - Team 1 reached the winners' level by 18:00 (metal 64.6, an army of 5-8k) and never attacked: `attack=0` all game.
  - The enemy estimate read about 2x high until 24:00 (income 61.7 against 27.2 true at 10:00), then low once their
    tier 2 went unscouted. Both are next.
- Fixes:
  - `Game::log` appends ` @t<team>`.
  - `World::ally_home`, and `spot_open_in` leaves an ally's side to it.
  - The opening marks who built each building (`tools/gen_opening.py`, from `cbuild`), and the commander takes only
    its commander's. Before, any builder took the next building: in memory our commander stood 52 s on an extractor
    1,160 out and 35 s on a Solar it never reached, while the player's commander built 16 of their first 24 buildings
    within 1,180 of the start.
- In memory (vs115 tape, 8 min, `runs/sim/stall4` against `stall3`):

  | | stall3 (before) | stall4 (now) | winner 18a2046b |
  |---|---|---|---|
  | metal spent 2:00-5:00, by minute | 420 / 555 / 536 | 730 / 1,110 / 1,050 | 752 / 923 / 1,083 |
  | store at 5:00 | 1,450 (full) | 588 | |
  | metal income at 5:00 | 18.1 | 22.7 | 22.7 (winners' median) |
  | metal income at 8:00 | 27.2 | 34.7 | |
  | units at 8:00 | 38 | 52 | |
  | metal thrown away by 8:00 | 995 | 3 | |

## 2026-12-07: the 2v1 lane; a refused opening site no longer freezes the builder; allies seen

- Goal (owner, 2026-12-07): "0.78 s per minute is ok now improve the offline simulator and reach 10 wins in a row
  against barb in real games. start with easier 2v1 and move to 1v1".
- v2a01 (real, 2v1 on Comet Catcher Remake 1.8: two Anarvā Armada against BARb hard Cortex): LOSS. Team 0's commander
  died at 16:00 and team 1 was dead at 21:35; kills 936 metal against 5,940 lost. Spectator note:
  [docs/spectator/v2a01.md](docs/spectator/v2a01.md). Both of ours froze:
  - team 1's opening Solar at (1368,1256) was "never held" (f=1156, `can_build=true`). The pick dropped the refused
    site after `jobs`, and `jobs` never passed on to the next decision, so every pick was empty. Its commander stood
    idle 0:38-3:04, its lab came at 323 s (the same map's winners 70-82 s) and its first constructor at 368 s (106 s);
  - team 0 ordered an extractor at (1952,1760) beside its ally's at (1872,1776), and BAR's `cmd_mex_denier` refused it.
    51 of its 56 picks were empty, and it had 1 extractor and 4.3 metal a second all game.
- Fixes:
  - `jobs` drops a refused site inside the decision, so the next site or decision is taken;
  - allies' units are read (`getFriendlyUnits`, `World::ally_bld`/`ally_mob`), and an ally's extractor counts as taken;
  - each AI line ends ` @t<team>` in a game with allies. swing.py splits the log after the game (`split_log`). The
    tools had read different teams from one log: swing.py team 0, check_game team 1, vs_winners both.
- In memory (1v1 on vs115's tape, 8 min, `runs/sim/stall3`): unchanged from before the fixes, metal 18.1/s at 5:00 with
  the store full (1,450): the 2:00-6:00 stall stands and is the next work.
- perf_check vs109 to 39:00: PASS (slowest frame 10 ms). v2a02 (the same 2v1) follows.

## 2026-12-07: the opening queued ahead, the order's way in memory

- The commander's opening is shift-queued one building ahead, as players do (66 of 80 commanders held 2+ orders in
  their first 90 s, `d_queue`): when a pick issues an opening building, the next is searched and sent behind it
  (`queue_ahead`); the next pick takes it as its job with no order sent while the engine holds it (`adopt_queued`).
  `[ANV-QUEUE]` logs each.
- `play.rs` gives every order the net's way (`Play::order_delay`, `--order-delay`; by default the slowest order the
  brain measured in the tape's game, vs115: 28 frames). In memory on vs115's tape with it: Light Laser 33 -> 30 s, lab
  78 -> 72 s (winner 34.5 / 77.5; real vs115 39 / 86). Memory still runs ~8 s ahead of the real lab without the queue:
  what remains of that gap is unmodelled and listed for the next real game to show.
- The 28 frames are the harness's: the headless game runs at ~60x, and a 1x game's net is a frame or two. A conditions
  gap against players, not ours to close in the AI; the queue makes the opening not wait on it either way.
- perf_check vs109 to 39:00: PASS (slowest frame 19 ms).

## 2026-12-07: extractors where the players put them (the map's metal read)

- vs115 (real, the first tape with the engine's metal layer, Comet Catcher Remake 1.8, Armada against BARb's Cortex):
  LOSS at 27:36, below the same-map winners on both from 6:00 (vs114: 4:00); spectator:
  [docs/spectator/vs115.md](docs/spectator/vs115.md). Layer read (`layer 512x384 read`); extractors 9/17/55 s (winner
  9.5/16/48.5, the first two on their squares), lab 86 s (winner 77.5, vs114 155). From 2:00 growth stalls (6-7
  extractors while the winners go 5 -> 16, metal store full at 6:00, 7 Rovers before the second constructor), no attack
  mode all game, no tier 2; outranged by their tier 2 from ~16:00.
- Memory against the engine on vs115's tape: build times agree to the frame (an extractor 180 frames in both); the
  difference is between buildings. Each order lands 28-30 frames after it is sent (`[ANV-DELAY]`, 15 of 16 at 30; the
  headless game runs at ~60x, 2,566 frames in 1.4 s), on top of the builder's late idle (up to 15 frames); the world
  applies an order the next frame. Players never wait: of 80 commanders in the deep replays, 66 had 2 or more orders
  queued in their first 90 s (`d_queue`, runs/replays_deep.db). Next: keep the opening's next building queued behind the
  current one, and the order delay into `play.rs`.
- Cause of the slow first extractors: the engine's spot list (`Map_getResourceMapSpotsPositions`) puts every Comet
  Catcher Remake 1.8 spot at (-40,-72) off its patch, and we built on it. Players stand an extractor anywhere it still
  takes the whole patch, at the edge toward their base: of the same-map players' 173 places, 31 on the patch's middle,
  the rest ~86-93 out (`tools/map_metal.py`, new). Winner 18a2046b's first two extractors were 114 and 170 from their
  start; the engine's spots were 266 and 290.
- Now: the map's metal layer is read once (`Map_getResourceMapRaw`, `Game::metal_layer`, `core-rs/src/metal.rs`), each
  spot moves to its patch's middle, and an open spot's extractor goes to the patch edge nearest the builder (or the
  player's place) that still takes every square by the engine's range test (`Brain::mex_place`). `play.rs` credits an
  extractor with the squares it actually takes. Tapes before today lack the layer; the in-memory game ran on a vs113 copy
  with the archive's layer added (`map_metal.py --tape-out`); the next real game records the engine's own answer.
- In memory (lab7 -> lab8, vs113 tape, against the same-map winners 70/77/82 s lab): extractors 10/16/52 s -> 6/12/44 s
  (winner 9/16/48), lab done 81 -> 72 s, first armed 81.5 -> 73 s (winners 85/96/110). Builds through 3:20 are otherwise
  the same order. Still off: metal banked at 3:00 605 (winners 109/120/262) and at 5:00 683 (129/217/251), and army
  at 3:00 155, 5:00 471 (winners' median 341, 772), lost in the first fights, not unbuilt. The in-memory game ended
  22:41, team 0 won. perf_check vs109 PASS (slowest frame 19 ms); the old tapes have no layer and replay unchanged.

## 2026-12-07: the player's opening copied 1:1, start and places included

- vs114 (real, Comet Catcher Remake 1.8, Armada against BARb's Cortex): LOSS at 31:10, below the same-map winners on
  both from 4:00 (spectator: [docs/spectator/vs114.md](docs/spectator/vs114.md)). It followed winner 18a2046b's
  buildings kind by kind, but the lab was done at 2:35 against their 1:17. Owner: "your lab was late... because you
  followed a winer who built it at correct time? make it make sense!" / "yeah because you have 0 space planning".
- Why, measured in memory on the vs113 tape, finish times against the player's:
  - the decision named the kind, not the place: the third extractor went across the base (1992,3288) and the
    commander walked there and back (lab 99 s);
  - our start was our own search's (1378,3698), 1200 from the player's (936,2562): their places fit their start's spots;
  - the Solars' and the lab's sites were searched about the commander, 272-357 from the player's;
  - the lab made five Constructor Vehicles before a fighter (210 s); the player made two Rovers first.
- Now (owner: "copy it 1:1 statically and then just abstract it into weights"): the player's start (`STARTS`, its image
  in our box), each building at the player's place (forward toward the enemy start and aside, the map's turn read from
  where their extractors fall on our spots; sites searched about that place, `Brain::place_goal`), the lab's queue
  unit by unit (`LAB_OPENINGS`), and our lab clock from the player's when our plan holds no lab.
- Sim lab7 (vs113 tape): extractor 10/10, extractor 16/16, Solar 25/25, Light Laser 34/35, extractor 52/48, Solar
  61/57, lab 81/77 s (was 99); first fighter ordered at 82 s; 2:00 bank 200 (winners 190), 3:00 army 310 (341), 5:00
  army 798 (772). From 3:00 metal banks up (5:00: 956 against 217).
- Open: the engine's spot list misses most extractor places (SCRIPT_SIGHT, *Extractor places*): the player's first two
  extractors have no spot of ours within 150. Next: read the metal map. perf_check vs109: PASS (slowest frame 19 ms).

## 2026-12-07: one ground per move data

- 25 move types in the two trees, 15 distinct move data: each had its own pieces and fields. Now kept once under the
  first twin (`Ground::canon`): pieces 897 -> 498 ms, fields 456 -> 359 ms per team before frame 0 (vs113 tape, 60
  in-memory minutes 22.1 -> 20.9 s); every start candidate and `[ANV-SIM]` line identical.
- Tried and dropped: the start route's climb seeded from the neighbour candidates' routes instead of every first place
  (`start_route` 1742 -> 234 ms) found the same start but scored 579 of 817 candidates lower, up to 3,652: a weaker
  search, not a faster one.

## 2026-12-07: the world on events: no frame stepped that nothing happens in

- **The order** (owner, 2026-12-07): "rewrite the world model on events" / "nothing will be per-frame". The world model
  (`core-rs/src/play.rs`) stepped every frame: each unit's walk, each builder's step, each weapon, each store.
- **Now:** `Play::advance_to` jumps from event to event. The flows of a span are constant (`flow`: income, use and pull
  per team, the shortage paid oldest first, energy first; the converters at their level) and integrated at once
  (`integrate`); the next event is computed (`due_with`). A walk is planned whole at its order (`Trip`, cut at each ground
  square). Combat looks only at units an enemy can reach (`calm`: the gap over the closing speed) or that reload. The
  driver (`examples/play.rs`) calls each brain only at `Brain::due` and the world only at its own events.
- **Checked against the per-frame world** (vs113 tape, both teams, 10 min): two off-by-ones found and fixed. The driver
  gave the update of frame f after stepping to f (every order a frame late), and a builder's first step on its start
  frame was missing (every build a frame long). One frame compounded: an LLT done at 2025 not 2024 missed the slow pass,
  the commander went to another spot, 55 s of drift. Now every birth and finish is the same to the frame until the
  first fight (4:50); at 10:00 metal 36.4/32.6 against 34.1/33.0, units 48/47 against 52/47.
- **Measured** (60 in-memory minutes, game over at 28:28): 22.1 s, 0.78 s a game minute (before: 1.12). The world takes
  2.5 s, the brains 11.4 s, the start ~8 s. Still ~78x the owner's 0.6 s for 60 minutes: the brains are next (a pick
  only for the decision an event asks, the start's search).

## 2026-12-07: the loop on events: a pass only when something happened, each part only on its own events

- **The order** (owner, 2026-12-07): "The whole loop becomes event-driven. Nothing runs per frame." The brain re-read the
  whole world and re-decided every builder, lab and the army at every slow update (4 a second) whatever happened.
- **Now:** every engine event marks what it can change (`Brain::econ_dirty`: a unit begun, finished or lost, a builder
  or lab done or idle; `combat_dirty`: damage, an enemy seen or lost, a fighter done or idle). The pass runs only when an
  event came or a part's own forecast falls due (`Brain::wake`, `next_wake`: a store reaching full or empty at the
  flows now, an order's wait running out, the log's cadence, a mobile enemy in sight). Builders and labs decide only on
  the economy's events, safety and the D-gun only on the fight's. The order watch runs at its due frame, not every frame.
  The world model now sends the sight events the engine sends (13-16, `Play::sight_events`); it sent none, so only a
  poll could see an enemy come.
- **Where a tower pays is the base's decision**, kept until our base (`base_gen`) or their fighters seen (`enemy_mix`)
  change (`tower_inputs`), no longer weighed again at each builder's pick: 12,792 weighings and 345,141 raid forecasts in
  one 33-minute game before.
- **Start searches kept by their inputs** for the process (`START_SEEN`): the second team's start search reuses the
  first's (1,613 -> 1,203 evaluations); the four searches of one team have different inputs, so the start still costs
  6.4 s of a game. Its bound prunes 62 of 476 candidates: next.
- **Measured** (vs113 tape, `--teams 2`, each run a different game as the decisions moved): events only, 25:48, brain
  updates 13.4 s; split by part, 33:29, 16.0 s; the tower kept, 26:47, 8.6 s (builders 5.9 s -> 1.9 s for team 0). Passes:
  5,486 of 6,192 slow updates still ran (events 4,334: 31k events in 26 minutes, damage 12k, sight 6.5k, idle 5.2k, order
  done 4.7k). Per game minute the brains take ~0.32 s, the world ~0.16 s, the start 6.4 s once: ~50x the 0.6 s rule.
- **Next:** a pass still decides a whole part on any of its events; an event must reach only what it concerns (one
  builder's pick, the army near the fight); the start's bound; the world model on events (movement and economy in closed
  form between them, no per-unit step). Play against the same-map winners not checked yet (`tools/ledger.py`).

## 2026-12-07: decision first, then one narrow search; a 60-minute game in memory 267.6 s -> 32.8 s; next: everything on events

- **The rule** (owner, 2026-12-07): no real game until a 60-minute game in memory (`examples/play.rs`, both teams) runs
  in 0.6 s (CLAUDE.md). Measured on the vs113 tape: 267.6 s (brain updates 214.9 s, `jobs()` 132.8 s over 7,660 picks,
  the world's steps 43.2 s). The searches inside every pick: 1.98M tower raid reads, 46k wall checks (40.7 s), 38k tower
  searches (34.3 s). Engine questions were 1.43M (about 400 a second): the waste was our own asking, not the engine's.
- **Decision first** (owner: "you ISSUE A DECISION AND ONLY THEN YOU CALL A FUCKING PICK OR A JOB"): `Brain::decided`
  names what is built next before any site is searched: the same-map winner's next building in their order
  (`opening_gen.rs`), else the input that binds (energy or metal short over the forecast, `gap_e`/`gap_m`), else what
  spends what is thrown away; armed buildings only while an armed enemy is in sight or radar now. `jobs()` searches
  that kind alone (`jobs_of`); a decided job takes its best site, or its nearest when none pays alone (an extractor
  before its energy priced -23 and the best "site" was one 148 s away at their base that kept nothing). A named
  building with no job is not named again till the enemies known or our units change (`Brain::no_job`: towers asked
  1,936 times, none found 1,980 times, sim dec60). Logged as `[ANV-DECIDE]`.
- **Result** (sim dec60b, vs113 tape, 60 minutes): 32.8 s; brain updates 19.3 s, `jobs()` 3.4 s, world steps 5.9 s,
  start ~7 s. Still 55x the gate. Per team: builders 4.6 s, army 2.5 s, own 2.4 s, world view 1.7 s: every part still
  runs on a clock (a slow frame every 15 frames re-reads every unit; the army re-decided every 30 frames; the world
  model steps every unit every frame). The budget is 2.8 us per team per frame, so nothing may run per frame: the
  brain wakes on events and on the moments it foresaw, and the world jumps from event to event. That is the next step.
- Not yet checked: play quality of the decided games against the same-map winners (`tools/ledger.py`).

## 2026-12-07: vs113 lost at 23:22; the ledger shows the opening regressed from 51903ca on, bisected in memory

- **Result**: LOSS at 23:22 (Comet Catcher Remake 1.8, Armada against Cortex). Killed 4,600, lost 29,706. Below the
  same-map winners on both from 3:00. Spectator: docs/spectator/vs113.md. The income read (82106ab) acted: `mInc` equals
  the truth at 13 of 17 minutes (vs112: 2.0 all game).
- **The ledger** (`tools/ledger.py`, new; owner: "you keep going forward and regressing"): vs95-vs108 held the opening
  near the winners' (lab at 56-58 s, first constructor at 80-82 s, 3 extractors at 2:00); from vs109 (51903ca) it fell
  and every later game is worse (vs112, vs113: 1 extractor until 4:00, 2 cells at the winners' median against vs105's 12).
- **Bisected in memory** (vs113 tape, both teams ours, 5 min; each commit built in a worktree outside `runs/`):
  32d71f6 lab 50 s, constructor 73 s, 5 extractors at 2:00 (9 cells); 51903ca lab 152 s (5); 9c5cef9 (4); 676b789 (5);
  ef65842 and 82106ab lab 92 s, constructor 157 s, 2 extractors at 2:00 (2), as vs113 played. The world reproduces
  the real games' regression, so it is the gate for the opening (PROCESS.md §5b, the ratchet).
- **The mechanism, the same in all four**: the f=1 plan is the winners' pattern (an extractor, Solars, the lab, then
  extractors; `army_from=inf`, horizon 1641 s), and an early replan throws it away on a trigger that should not change
  it: at f=1006 (0:33) "stale: economy" for m=615 e=1128 against a forecast of m=622 e=1100 (51903ca, 9c5cef9); at f=196
  (0:06) "their clock set by its own lab" (676b789 on). The new search, with their raid at 91 s, puts six Solars and the
  lab 8th (`f=196 mex@1176,3336:got=525648[e+6 armlab lab7 made=4838 x=34993 spill=78930]` against the lab first
  `452800[e+6 lab0 made=4343 x=17413 spill=54017]`): once a raid is foreseen the valuation turns away from the lab, where
  a player builds it *because* the raid comes (the winners' plants at 1:09-1:21, Rovers right after).
- **Reverting was not the fix** (owner: "you are reverting instead of learning?"): the four commits' aims (the lab kind,
  the raid clock) stay; the work is the replan trigger and the lab's worth under a foreseen raid, checked in memory
  against 32d71f6's ledger before any real game.
- **perf_check on vs113: FAIL** (questions a unit in use above the first half's busiest at 14-18 min, 151.9 against
  106.3; slowest frame 31 ms). The growth is `waypoint@raid_paths.tail` (4.2 to 18.0 a unit) and `raid_paths.miss`
  (1.2 to 7.7): raid paths searched again as the army grows. vs109 stays the gate tape until it passes.

## 2026-12-07: vs112 lost at 40:25; our metal income was read as the commander's alone all game

- **Result**: LOSS at 40:25 (Comet Catcher Remake 1.8, Armada against Cortex), decided by 16:00 (2 units, no buildings).
  Killed 6,087, lost 8,668. Below the same-map winners on both from 3:00. Worst frame 29 ms. Spectator:
  docs/spectator/vs112.md.
- **Opening**: extractor 0:09, Solars x5 to 0:59, Bot Lab 1:22, Vehicle Plant 1:23-4:17 on 4.3 metal/s, the 2nd
  extractor at 8:23. Energy wasted 107-146/s at 1-7 min, metal stalled 2-8 min. The winners: 3 extractors and 2 energy,
  the plant at 70-82 s, 17 extractors at 8:00.
- **Cause found**: `metal_flow` kept each maker's first `Unit_getResourceMake` as a fixed fact. The engine answers the last
  two slow updates' make (`CUnit::UpdateResources`), so a new extractor answers 0, then half: the tape shows the opening
  extractor asked once, at f=300, answer 0, never again. `mInc=2.0` (the commander's make) from 0:09 to 33:00 against the
  harness's 4.3: every plan saw extractors make nothing. Fixed: a make is kept once two reads a slow update apart agree (an
  extractor's 0 only while unpaid), and till then a paid extractor counts its spot's yield, as a player reads the income
  step up. The world (`play.rs`) now answers the engine's two-update make: sim op119 on vs112's tape reproduced the real
  opening (one extractor, five Solars, the lab); with the fix, sim op120: extractors 0:06 and 0:18, `mInc` 6.6 at 1:00.
- **Gate**: the vs109 tape can't judge this code: the replay leaves the recorded game at 15:00 (the recorded pick priced
  metal at `pM=51534`, the replay at 14.97), and its new site questions have no answer on the tape (`nosite=armsolar,...`,
  one 57 ms frame). Recording a new gate tape with the next game (CLAUDE.md §3).
- **Next** (spectator): the lab made no constructor for 5.5 min (the commander alone built); labs over income (the Vehicle
  Plant on 4.3 metal/s, Bot Labs rebuilt at 10:41 and 13:16); their base never found; a Grunt lived 5 min in our base.

## 2026-12-07: vs111 lost at 15:51; their lab's pace is our last plan's, and extractors come before the lab

- **Result**: LOSS at 15:51 (Comet Catcher Remake 1.8, Armada against Cortex). Killed 3,252, lost 15,891 (0.20); even to
  8:00 (442/374), then 8:00-9:00 and 12:00-13:00 lost. Below the same-map winners on both from 3:00 (metal 11.2 against
  13.5, army 195 against 341). Worst frame 29 ms. Spectator: docs/spectator/vs111.md.
- **Opening as vs110**: extractor 0:09, Solars x3, Bot Lab 0:58, 2nd extractor 1:36; the blind replan fired (f=301) and
  kept the same job. Energy wasted 67-76/s at 1-2 min, metal stalled 2-6 min. The winners: 3 extractors and 2 energy,
  the Vehicle Plant at 70-82 s, 642-844 metal banked at 1:00 (ours 204).
- **Cause found**: their army after their first fighter grew at each plan's own lab pace, so a plan with more extractors
  grew theirs with ours: the economy cancelled out of the square-law share and only the head start counted, rewarding
  the earliest lab. Their pace is now our last plan's (`plan_pace`, as `raid_at` is fixed for every plan weighed), while
  no armed unit of theirs is seen. In memory from vs110's tape (sim op117): extractors 0:06 and 0:18, Solars to 1:12,
  the lab 1:32. A first try held the pace all game: the vs109 gate rose to 1.7 s a minute and a 36 ms frame (FAIL);
  bounded to the clock phase, PASS (slowest 31 ms).
- **Intercepts (vs111)**: the first Grunt posted at f=5707 and killed at 3:17, the second at 3:48. After 9:00 the skips
  rose again (691 at 11:00). No `attack` look all game; their base at (6899,684) was never found (`bases=0/1`).
- **Next** (spectator): three labs on 13 metal/s by 4:49; the army never attacks (no base found); raid-target churn every
  ~4 s 6:00-8:10 with nothing new seen (querytardation); Graverobber-raised units killed 35 of ours.

## 2026-12-07: vs110 cut short by my mistake; their first raid on their own clock; an extractor's save at its yield

- **vs110 has no result**: I killed its healthy spring-headless at 2:49, reading swing.log's last line ("Loading Skirmish
  AIs") as a hang without checking the infolog's frame against the clock. Its demo is 0 bytes; the infolog and the
  spectator note (docs/spectator/vs110.md) stand. Before any kill now: the infolog's modification time and last frame
  against `date`.
- **Opening (owner: "plant before metal extractors")**: vs110 f=1 put the Bot Lab 5th after one extractor. Three
  causes, each fixed in the model:
  - the site's other lab kinds were played only at the kept lab's step: each kind now climbs its own step (`labsteps`);
  - the first plan is made before their clock exists, so their raid sat at the physical floor (62 s, BARb's lab 0 at
    1:00 in vs105-vs110): it is weighed once more when its own lab has set the clock (`Plan::blind`,
    `[ANV-PLAN] stale: their clock set by its own lab`);
  - their first raid walked at their fastest fighter's pace (a hovercraft's): it now walks at the pace of the fighter
    their clock times (`their_first_speed`).
  In memory from vs110's tape (sim op114): extractor 0:06, Solar 0:15/0:24, the lab 0:41, extractor 1:02. Still the lab
  before the 2nd extractor, where the 3 same-map winners put 2-3 extractors and energy first (plants 1:09-1:21); the
  lab-step curve loses 1-8% of `got` per step through `made`. Open: what the winners weigh that our lab output doesn't.
- **Intercepts**: one Pawn skipped the Grunt on our extractor six times (vs110 f=4387-4567, `save=124 held=283`) and
  went raiding: the save counted the extractor's cost, the Pawn's hold was weighed over the horizon. Buildings in a save
  are now priced as the fronts price them (`building_worth`: an extractor's metal over H too). `decide` on vs110 posts
  it (`save=5811 loss=0 held=205`); on vs109 to 20:00, skips 1090 -> 836, intercept looks 78 -> 123, attack 48 -> 30.
- **Gate**: perf_check vs109 PASS (slowest frame 33 ms at 14:00); 25 tests pass.
- **Unmodelled, found**: the in-memory world built vs110's opening about a third sooner than the engine (README *play*,
  SCRIPT_SIGHT.md).

## 2026-12-07: vs109 lost at 39:14; the opening puts extractors and energy before the plant; their raid is the clock

- **Result**: LOSS at 39:14 (Comet Catcher Remake 1.8, Armada against Cortex). Killed 7,182, lost 30,568 (0.23); 71%
  of the losses by 20:00, the base gone at 20:00, the commander alone to 39:14 (an Intimidator never in sight). Below
  the same-map winners on all four measures 1:00-9:00 (army 0 against 547 at 4:00, metal income 6.6 against 15.8).
  Frames: none over 33 ms, the worst 23 ms. Spectator: [docs/spectator/vs109.md](docs/spectator/vs109.md).
- **The plant before any extractor** (owner, 2026-12-07: "plant before metal extractors.. you are a tru retard"): the
  Vehicle Plant at 0:22 on the starting store, energy 0-3 from 0:30 to 3:00, the first extractor at 1:15, the first
  constructor at 1:36, Rovers from 4:13. The 3 same-map winners: 2-3 extractors and energy first, the plant at 1:09-1:21,
  a Rover every 3-7 s. The new `labsteps` line (the plan's score with the lab at each step) showed why the plant first
  won at f=1 (`got=497780` against 463588 with it second):
  - the lab's constructors were counted one per build time from the moment it stood (`x=33014`), on an energy store the
    plan itself had emptied. Now one as fast as the plan pays (`made` over the time after the lab), never faster than
    its build power;
  - with that alone the lab went 25th (8:00): their first raid was read as one build after each plan's *own* lab, so a
    late lab put their raid off too, and an extractor counted as standing to the horizon whatever came. Now their raid
    (`raid_at`) is the same for every plan weighed (the forecast, else the clock's soonest: `their_first_physical`, now
    paying the first fighter's energy as well as the lab's, plus the walk), and after it a building is worth our square-law
    share of the fighters there (ours as the plan's lab makes them, theirs from their first fighter at the same pace).
  vs109 replayed at f=1: extractor, Solar x3, plant done at 55 s (`got=229970` against the plant first `217092`). In memory
  (`play`, sim op109, 5 min): extractor 0:06, Solars 0:15/0:24/0:33, extractor 0:46, lab 1:17; metal income 6.6/8.9/8.9/
  13.5/18.1 at 1-5 min. The lab it put up was the Hovercraft Platform, the Vehicle Plant only at 2:00 (0 of 3 same-map
  winners build one). The site's labs were settled by value alone before the plan saw them: the Platform `v=9460` over
  the Plant's 7401 on its constructor (first job 3448 against 2505: build power 110 against 90), its Skater 77 against
  the Rover's 297, the fighters' force saturated at ~4300 either way; the 58 s it held the commander against 25 s showed
  only in the plan. Now the plan plays its best order with each lab of the site and keeps the better. In memory (sim
  op111, 5 min, against the 3 same-map winners): extractor 0:06, Solar x3, extractor 0:45, **Vehicle Plant 1:07**
  (winners 1:09-1:21), Flea 1:14, Rovers from 1:55; army 110/220/330/471 at 2-5 min (winners' median 155/341/547/772),
  metal income 6.6/6.6/8.9/10/22.5 (8.9/8.9/13.5/15.8/22.7). Still short: 2 extractors before the lab against 3, and
  income at 3-4 min.
- **Gate**: `perf_check runs/vs109/g00:0 --to 39:00` PASS, slowest frame 32 ms at 14:00; vs109 (recorded by 51903ca, a
  39:14 game) is the gate tape.
- **Graverobbers priced** (vs108: raised Armada units killed 97 of ours; vs109: 30, 21 by Blitz): an enemy that can
  resurrect is worth to the targeting what it raises: the best wreck within its reach (build distance plus its walk
  between looks) at its resurrect speed (`UnitDef_getResurrectSpeed`, new in [SCRIPT_SIGHT.md](SCRIPT_SIGHT.md); the
  engine's default is its build speed) over that wreck's build time, at the wreck's value. The threat term is now value a
  second (dps x the target's value over its health).
- **Tape**: `UnitDef_getResurrectSpeed` is a new callback (`tools/gen_tape.py` re-run); older tapes answer it neutrally
  (0, read as the build speed).

## 2026-12-07: vs108 lost at 38:02; trades 0.29; the opening's lab site keeps the lab worth most; the gate's site model bounded

- **Result**: LOSS at 38:02 (Comet Catcher Remake 1.8, Armada against Cortex). The base was gone at 18:00 and the commander
  lived alone until a Karganeth killed it. Killed 7,912, lost 27,613 (0.29; vs107 0.16). Below the same-map winners on
  the army in every minute (75 against 547 at 4:00, 810 against 2,637 at 9:00) and on energy from 2:00.
- **The opening** (spectator Next 1): the Comet Catcher winners build a Vehicle Plant at 1:09-1:21 (ea25036b team 0
  armvp 1:09, 18a2046b team 1 armvp 1:17, 57d1df6a team 0 corvp 1:21, `built` in `runs/replays.db`), then Rovers every
  3-7 s. We built the Bot Lab at 0:56 and a Pawn every 20-50 s. The new `shadowed` field on the order line showed why:
  the Vehicle Plant was searched at the same site and was worth more (v=19069 against the Bot Lab's 18686), but the
  "one site holds one building" rule kept the first in value per second, the sooner-built Bot Lab. The rule now keeps
  the one worth most, as its comment said. vs108 replayed at f=1: the order begins `lab:armvp@1488,3664`.
- **Gate**: the site search model (`tape.rs` `site_fit`) carried its slope to map-wide searches it never measured and
  charged a 239 ms frame at 2:00 (15 searches that cost 14.5 ms live). It is now bounded to the largest area it measured,
  and past that the update's live time is charged. `perf_check runs/vs108/g00:0 --to 38:00` passed at 32 ms before the
  lab change. After the change it FAILS at 67 ms (20:00): from f=1 the replay leaves the game (20,441
  `Map_isPossibleToBuildAt` and 790 site searches have no tape answer), so vs109 re-records the gate tape.
- Also in: an attack target faster than the body's slowest member is not chased (`army.rs`, the attack candidates).

## 2026-12-07: the attack spreads over what stands about its target; raid paths keep a shut gap (before vs108)

- **Formation** (vs107 16:30-18:40 at (4643,1864): 96 of 102 members stood in rows beyond their reach of the target while
  the front fought; 2,105 killed in 2 min, 8 of our 97 dead there by corban/corgator/correap). Rows now hold what their
  half circle holds, and a body larger than the target's first ring spreads over the enemies within the depth its rows
  would take, each taking the members nearest it. vs107 replayed: members beyond reach 96 -> 0-48 (`behind=`).
- **Raid paths** (vs107 live: 18 looks of 46-108 walks in one frame, the 34:00 frame 75 ms in `raid_paths.miss`): an
  empty way round one of our buildings emptied every path through the gap, and the next building lost walked them all
  again whole and found them. An empty detour is now walked from the trunk once per gap; still empty, the path is shut
  with its course kept and only its gap walked again when a building gone opens the way. vs107 replayed to 29:00: no look
  over 30 new walks (16 before), new walks 2,826 -> 1,256.
- **Gate**: `perf_check runs/vs107/g00:0 --to 38:00` FAIL. The new walks are questions the tape has no answer for (23,636
  path walks, 1,911 build sites; engine time charged 1.6 -> 11.0 s), so the replay parts from the game. The 2:00 204 ms
  frame is charged time: live, 23 ms. vs108 re-records the gate tape.

## 2026-12-07: vs107 lost at 38:09; trades 0.16; the army moves as one; vs107 is the gate tape

- **Result**: LOSS at 38:09. A Karganeth (90% on radar) killed the commander west of our start after our army was gone.
  Below the same-map winners on both from 4:00 (metal 14.6 against 15.8, army 378 against 547); above them on both
  12:00-36:00 (metal 61-155 against 54.8, army 4.1-20.7k against 3.0-4.5k); extractors above them to 27:00 (up to 33),
  6 at 38:00. Killed 24,172, lost 152,720 (0.16; vs106 0.24).
- **Posts acted**: 2,276 kept lines (vs106 9,452), 1,301 members freed, 2 `not worth it`; the body 44-98 units at
  13-31 min (vs106 1-17); attacks in 24 of 38 minutes (vs106 14:16-14:37 only). They lose: 60 attacks forecast 255,786
  killed, 16,215 came, 45,482 lost in them and 34,523 on the way out.
- **Wrecks**: no Graverobber this game, so `t_rez` mostly reads inf; the callback answers live (f=40801 `deny=59 t_rez=37`).
- **Commander**: never stood under fire at home (118 leave, 3 hold; vs106 85 hold), lived 4:27 longer; at the end it fled a
  Karganeth in 30-90 elmo steps toward the map edge and died there.
- **Next (docs/spectator/vs107.md)**: the attack's value (forecast kills 16x the truth, the walk out unpriced, attacks at
  `keep=0.13`, three targets in 30 s); units against their T2/T3 (both advanced labs up, T1 built, no fusion, income 2x
  the winners from 20:00); frame time (53 frames over 33 ms, worst 85 ms, `tower.setup`/`raid_paths` with no tower built).
- **Gate tape**: vs107 (`perf_check runs/vs107/g00:0 --to 38:00`): FAIL, slowest 204 ms at 2:00; questions a unit over
  the first half in minutes 24, 26, 27 (asked again: 23, 24, 26, 27, 33).

## 2026-12-07: posts, wrecks and the commander before vs107 (owner: "do better?")

- **Posts held the army** (vs106: posts held 17-58 units at 11-21 min, the body 1-12). A kept post is now weighed as it
  was sent: dropped when its `save` no longer beats the square-law loss there plus the members' time (`not worth it`),
  and kept with only as many members as win, nearest first; the rest go back to the body (`freed=`). vs106 replayed:
  34-267 members freed a minute. Still open: the attack eval weighs the body left after the posts, not the whole army.
- **Our wrecks raised against us** (vs106: 26 Graverobbers raised 113 units, 107 of them our losses, every wreck read
  `deny=0`). A wreck their resurrector reaches within the horizon is worth at least what it would raise (`t_rez=`).
  `Feature_getResurrectDef` is not on the vs106 tape (565 neutral answers), so only a real game shows it acting.
- **The commander died standing at home** (vs106 f=59400-60660, `home:shot (1377,3694):18346` against `957666`).
  A slower foe's fire goes on past a walk whose end is no cover, and home holds at our share of the fight there while
  their armed units stand in its reach (`com_risk`). Replayed, home still ranks first: the replay sees 1 foe (70 dps) of
  the 716 dps it takes (the live game saw 4); the rest comes from Mortys and Arbiters on radar, and no shot heard is
  placed on replay.
- **Gate**: `decide --check` parts only on the new `freed=` field. `perf_check runs/vs106/g00:0 --to 33:00` FAIL: to
  26:00 the worst frame is 67 ms (live 53 ms; `tower.setup`/`raid_paths.miss`, `lab.out`, `att.eval` as before), and
  from 27:00 the replay leaves the tape (284 build-site questions unrecorded, charged 0.6-1.2 s). The gate tape is
  re-recorded by vs107.

## 2026-12-07: vs106 lost at 33:42; trades 0.24; vs106 is the gate tape

- **Result**: LOSS at 33:42, commander killed at home by a Morty on radar (every cover `home:shot` from 33:00, 3 D-guns
  all game). Below the same-map winners on both from 4:00; army above them 10:00-31:00 (3,132-10,682), extractors up to
  29 at 14:00, then 15 at 18:00, 8 at 23:00, 1 at 30:00. Killed 17,061 metal, lost 70,888 (0.24; vs105 0.10).
- **The changes**: `killed=` stays inside `mob=` and towers are out of it; no attack on their start (`base_t=0/0` on all
  28 lines: no tower of theirs seen to measure, so it never acted). The army attacked only 14:16-14:37 (forecast 48
  killed / 0 lost, truth 0 / 162 + 108 on the way out); `att=-` after. 0 FIGHT/PATROL/ATTACK orders (17,859 MOVE).
- **Frame time**: 18 frames over 33 ms (vs105: 52), worst 53 ms at 20:25; `lab.out` worst in 6 of 9 minutes from 21:49,
  `tower.setup`/`raid_paths.miss` 13-22 ms with no tower built, 2,016 `att.eval` in one frame at 19:27.
- **Next (docs/spectator/vs106.md)**: the army spread over guard posts (8,600 `[ANV-POST] on=guard`, groups of 1-15 while
  the army was 7-10.7k; BARb walked 37-55 through the middle from 13:30); our wrecks raised by 26 Graverobbers (113
  raised, 107 of our 503 losses); the commander staying under fire at home; raids 44 of 49 beaten where they stand.
- **Gate tape**: vs106 (`perf_check runs/vs106/g00:0 --to 33:00`), recorded by fd503ea.

## 2026-12-07: army trades and frame time before vs106 (owner: "fix the frame time and the army trades, then play vs106"; "you cant just spend pawns to twin guards and expect to win")

- **Towers were counted as their army killed** (`attack`, army.rs). `killed = their_army_m x g.hp / their army's hp`
  took the whole guard's hp, Twin Guards included: two Guards at an extractor read as thousands of their army killed
  (vs105: `killed=4000-8000` on 30 attacks at (4224,1952)-(4408,2680); all 64 attacks forecast 101,714 killed, 4,421
  came). Now only their army's part of the guard (`mob=`) is killed; towers stay in `taken`, by what the survivors raze.
- **Their unseen base guarded nothing.** At their unseen commander's start only the towers seen counted (vs105: 24
  attacks from 18:58, `corcom#-1 taken=44148-65204 guard=831/9144`, with 10-13% of their static metal seen against
  15,000-46,000 metal of towers there). The guard there now holds what they built that we have not seen, as towers:
  `unplaced` less their unseen army, in the armed share of the static seen, at the seen towers' force a metal
  (`base_t=`). vs105 replayed: no attack on their start; the extractor attacks' `killed` 2,354-7,723 now rests on their
  army there (`mob=`) - the estimate of it (0.6-0.8x the truth from 20:00, vs105 sight gaps) is next.
- **Frame time / querytardation**: the order watch reads a resent build at the resend's slowest arrival and where it is
  lost, not every update (vs105 18:00: one order 1,250 of 1,260 queue reads); own units at rest and parked enemies,
  radar blips of a known kind too, keep their place unread (1,535 of 1,745 enemy places asked again); a builder sent away
  keeps that order in flight. Raid detours end on steps no building of ours other than the target covers (vs105
  f=52066: one building on the trunk emptied 124 paths). A rule keeping empty paths "blocked in their gap" was dropped:
  a path with no way has no length to bound where freed ground opens it (vs105 replayed f=9376: the game found one so).
- **Gate**: `perf_check runs/vs105/g00:0 --to 7:10` PASS (22 ms worst). Past 7:11 the replay leaves vs105 (new raid
  detours the game never walked); to 30:00 it guessed 713 walks, 2,525 site searches and 5,652 build checks, and its
  FAIL sits in those parts. vs106 re-records the gate tape (CLAUDE.md: "record a new tape whenever necessary").

## 2026-12-07: the commander, raids and frame time fixed before vs105 (owner: "fix the commander, raids and frame time, then play vs105")

- **The commander** (`safety`, econ.rs): a remembered foe fires from when it has walked into reach, a tower from when our
  walk enters its reach (vs104 f=41460: `dps_in=1169 t_die=3.2` at full hp from foes 73-108 s away); the ways off fan out
  within a right angle of straight instead of one clamped walk into the map's corner. vs104 replayed: covers at
  (848,4081) and (2147,4189), no corner.
- **Raids** (`raid_party`, army.rs): only extractors of theirs we know, matched to their spot within the footprint
  (none of vs104's 7 known had been a target: BARb stands them ~82 off the centre); walked round their towers, the fire
  still taken priced; what meets the party where it gathers counted (41 of 75 in-memory parties ended beaten at the next
  tick); done when the extractor is gone, not when the spot is in sight; `[ANV-RAIDP] none` and `killed` logged.
- **Frame time** (gate vs104, `perf_check runs/vs104/g00:0 --to 30:00`): 34 frames over 33 ms -> 3.
  - the site search asks the engine's ground before the walls flood (115 floods in one 59 ms frame at 28:00);
  - raid tails start from a trunk step none of our buildings covers (f=27736: all 91 paths empty, every tail from
    inside our base); ground freed by a lost building re-walks one empty path;
  - the plan search grows the energy run that gained a copy at a time before trying every place again (666 economy
    runs in one search -> 166 at most; the same jobs in 1,268 of 1,269 `[ANV-PLAN]` lines).
- **Still FAIL, from the tape**: the 3 frames left (17:00-19:00, 38-41 ms) sit where the replay has left vs104: to
  18:00 it asked 6,516 `Map_isPossibleToBuildAt` and 469 site searches the tape had no answer for, each answered
  "can't build" (a Solar walked every ring of the map, 10.6 ms, for a site the live game never searched). The gate tape is
  re-recorded by vs105 (CLAUDE.md: "record a new tape whenever necessary").
- **Tools**: `swing.py` and `vs_winners.py` count both extractor tiers (`mex=T1/T2`); a Moho replacing an extractor
  had dropped the count (vs104 25:00: 7 + 9 read as 7).

## 2026-12-07: vs104 lost at 30:49; the Advanced Bot Lab at 12:19; raids killed nothing; vs104 is the gate tape

- **vs104: lost at 30:49**, the commander killed at home by a Goliath after ~50 s standing with every cover `home:shot`
  (spectator: [docs/spectator/vs104.md](docs/spectator/vs104.md)). Killed/lost 11,301/88,604. Below the same-map winners
  on both from 5:00; above them on the economy from 11:00 and on the army from 12:00.
- **T2 acted**: five turrets built the Advanced Bot Lab frame from 10:38, done 12:19 (winners with a T2 lab: median 12.7
  min; vs103 none). Follow-through slow: first T2 constructor 16:33, first Moho 20:49 (winners: 14.9).
- **Raids**: 48 parties 2:26-17:17, 0 extractors killed. `the spot is empty` ended parties with the extractor standing
  (4:12, 4:19, 8:04, 17:17); three sends at `v=0.0 present=0.00`; `present` is a probability (AUDIT).
- **Commander**: remembered foes summed as if in reach (23:02: `dps_in=1169 t_die=3.2` with one Gator 742 off); the map
  corner offered as a cover; no D-gun.
- **Gate tape vs104** (`perf_check runs/vs104/g00:0 --to 30:00`): every question answered from the tape; FAIL, slowest 58
  ms at 26:00, 25 frames over 33 ms (27:00: 11), `walls`, `tower.setup`, `raid_paths.miss`, the option search's site.
- **Next, ranked**: commander safety (arrival-timed remembered fire, no corner cover, D-gun / walk off when no cover);
  army trades 0.17 (30 of 34 attacks forecast `killed=0`); raids (`looked`, `present`); the frame-time FAIL; swing.py
  counts no Moho in its extractors (stale tool).

## 2026-12-07: the commander, the T2 lab and raids fixed before vs104 (owner: "fix the commander, t2 lab and raids, then play vs104")

- **The commander** (`safety`, econ.rs): a remembered mobile foe out of sight joins the fight read where it was last seen,
  and covers whose price is the whole stake are ranked by the fire taken. vs103 replayed: at f=38550 it now leaves, where it
  had walked out after a Mauser with a Goliath 400-600 away out of sight (3,737 hp to 449 in 7 s), then turned between four
  covers priced alike until dead.
- **The T2 lab**: spare build power is put on a lab frame (turrets in reach build it first, `[ANV-NANO] builds lab frame`;
  a builder with no paying job goes to it, `[ANV-ASSIST] lab frame`). `job_lab` already weighed the frame at that build
  power (vs103: `bp=990` weighed, one builder on it from 12:00, 81% at 21:00; the same-map winners' median first T2 lab
  12.3 min). A plan's job whose own frame stands at its site is no longer moved off it (sim self161: 268 frames begun at
  0-2%, now 10-15). In memory (vs100 tape, 30 min): the Advanced Lab at ~12 min (self161) against ~19; self163 team 0,
  56 extractors and 5 Moho.
- **Raids** (`raid_party`, army.rs): a party of the fewest fastest members that win goes after one of their extractor
  spots while the body holds; it is valued by what the spot makes until they rebuild it, less the square-law loss, over
  the trip. It is ordered with `move` and targets only, never an attack-move. self163: 105 parties sent by team 0
  (vs103: raids only at 2:33-9:23, each the whole army).
- **Failed site searches are remembered** (`site_fail`, site.rs): a search that found nothing on unchanged ground, asked
  again no farther, isn't walked again.
- **perf_check: the gate tapes can't judge this code.** Both vs102 and vs103 replays leave their tapes: 24,651 and 18,506
  `Map_isPossibleToBuildAt` the game never asked, each answered "no" and charged the engine's mean, so the energy site
  searches walk the whole map (vs103 replayed 15:00: 21-26 ms per search, radius 8,000-24,000). HEAD on vs103 had every
  question answered from the tape (slowest 31 ms, PASS). vs104 is played as the new gate tape (CLAUDE.md: record a new gate
  tape when the replay leaves the recorded game), and `perf_check` runs on it after the game.

## 2026-12-07: vs103 lost at 21:39; the commander died at home; frames held under 33 ms

- **vs103: lost at 21:39**, the commander killed at home by a Goliath (spectator: [docs/spectator/vs103.md](docs/spectator/vs103.md)).
  Below the same-map winners on both from 4:00, above them on the economy 13:00-17:00 (31 extractors against 25) and on
  the army from 15:00 (9,076 at 21:00). Killed/lost 5,963/28,296.
- **Frame time**: 0 frames over 33 ms in the game (vs102 to the same time: 15, worst 75 ms); a raid-path walk 0.2-0.3 ms
  (vs102 0.5-1.6). `perf_check runs/vs103/g00:0 --to 21:00` PASS, slowest 31 ms at 16:00. The worst look left: whole
  re-walks when the estimate of their base flips between (6916,942) and (6771,797).
- **Plans**: 34 returns to a frame; `stale: a building lost` 49 (vs102 to 21:47: 143); buildings left to decay 33 of 173
  (vs102: 58 of 243). No Moho (no T2: the Advanced Bot Lab, begun 11:59 by one builder at v=-4251..-34929, was 89% done).
- **Next, ranked**: the commander's safety check fought a Mauser with a Goliath in reach (3,737 -> 449 hp in 7 s); no T2
  lab in 21 min (players' median 12.3); raids only 2:33-9:23 and only with the whole army (the owner's remark).

## 2026-12-07: Moho hopping and raid-path walks fixed before vs103; the owner: "you seem to be focused on raiding his main base only"

- **A job is done when its building is** (`Plan::issued`, econ.rs `follow_plan`): a builder freed with its job's frame still
  standing goes back to it (`[ANV-PLAN] back to its frame`). The extractor an upgrade replaces is not a building lost
  (`on_destroyed`: no attacker, a stronger extractor of ours within 10), so a finished Moho no longer lets go its
  builders' plans. In memory (vs100 tape, 30 min): buildings begun and left unfinished 23% / 69% (self155) -> 15% / 52%
  (self160), 241 returns to a frame.
- **Raid paths from the trunk** (est/raid.rs `trunk_walk`): a new building's path is their raider's trunk to its nearest
  step plus a short walk, not a walk across the map from their base. vs102 replayed: up to 87 whole walks in one frame
  (38-56 ms frames at 15:00-17:00, 26:00-30:00, all `raid_paths.miss`). The vs102 tape can't answer the new walks (it holds
  the live game's questions only), so `perf_check` on it can't judge the change: vs103 is played to re-record the gate
  tape (CLAUDE.md: a gate tape that can't judge the code is re-recorded by a real game). The 24:00 frame (`other`/`site`,
  56 ms) and the walls test at 28:00 are not touched yet.
- **The owner's remark, measured on vs102**: of the army's goals, `attack (6626,1668)` (their labs' centroid) 231 lines and
  `(7083,2417)` 165, raids 48 lines of 2,154, each one with the whole army. The raid value of an unseen spot is one
  extractor's cost times `share` (army.rs, `raids`), not the income they lose until it is rebuilt, and no detachment
  raids while the main army holds. Next change after vs103.

## 2026-12-07: vs102 lost at 43:52; Mohos accepted but abandoned, attacks into an unseen tower belt; vs102 is the gate tape

- **vs102: lost at 43:52** (spectator: [docs/spectator/vs102.md](docs/spectator/vs102.md)). Below the 3 same-map winners on
  both from 6:00 (metal 20.4 against 34.1, army 615 against 942); above them on the economy 11:00-18:00 (income 55.8-107
  against 54.8, 29-31 extractors at 12-16 against 25), then 31 extractors fell to 15 by 20:00 to Gator and Raider raids
  (`sent=0` rescues). Killed/lost 16,713/109,877.
- **Moho orders now carried out**: 0 `[ANV-DROP] armmoho` (vs100: 58 of 58). But 16 begun, 5 done, the first at 24:29
  (players' median 14.8 min): 9 frames left to decay while their builders hopped jobs every 7-20 s
  (`replanned (a building lost on its ground ...)` from the replaced extractor; a job counted done once its frame stood).
- **The Advanced Bot Lab kept** (23:00-38:05, killed by a corvroc), 10 Advanced Constructors, no T2 army, no Fusion. It came
  ~11 min after the players' median while the metal store was full at 15-19 min (`armalab v=-424..-486` at pM 1.00).
- **Attacks did not trade**: 20-38 min in attack mode, exchange 0.11 (lost 47,958, killed 7,150, forecast 103,137 killed),
  into a 56-105k tower belt 86-88% unseen. No FIGHT/PATROL/ATTACK orders from our army (62,598 MOVE).
- **New gate tape: vs102** (CLAUDE.md's perf_check now points at it; its replay runs all 30 minutes). It FAILS: slowest
  frame 72 ms at 14:00 (builders' tower option, the wall test), as the game did (42 frames over 33 ms, worst 75 ms at
  13:33). It must pass before the next install.

## 2026-12-07: vs101 lost; every Moho order had been refused, the Advanced Lab was eaten at birth, posts stood on our sites

- **vs101: lost at 41:33** (Armada against Cortex, Comet Catcher Remake 1.8). Spectator: [docs/spectator/vs101.md](docs/spectator/vs101.md).
- **Every Moho order was refused by the game** (root cause, found bottom-up: does the engine carry out the order?). BAR's
  `cmd_mex_denier` refuses an extractor order with an allied extractor within the spot's radius unless the order stands
  exactly on it; we ordered the upgrade at the spot's centre. vs100: 58 of 58 Moho orders `[ANV-DROP]`; vs101: 6 Moho
  frames in 41 minutes. Players order it on the old extractor (distance 0 in 1,108 of 1,351, `built`, `runs/replays.db`).
  Fixed in jobs/mex.rs: the upgrade's site is the old extractor's position. Every other change before this one was
  judged on a game where T2 economy could not happen.
- **The in-memory world refused them too, so it could not show it**: play.rs now models the denier, the stacking of a
  stronger extractor on a weaker one and BAR's `unit_mex_upgrade_reclaimer` (old one destroyed, its metal refunded at
  finish). Sim self153: 9 Moho `[ANV-DROP]`, none built; self155: 0 dropped, Mohos done at 28:40 and 29:29, each old
  extractor refunded.
- **The Advanced Bot Lab was eaten at birth** (sim self152 f=37425 and f=45900, `[ANV-EAT] armalab`: no unit worth its cost
  *now*, `armack` at -0.266). A lab is now kept while its output fed from the free economy over the horizon is worth more
  than the lab, the test that planned it (econ.rs). self153-155: kept, three Advanced Constructors, a Fusion, two Mohos.
- **Posts no longer stand on what they guard** (army.rs): a post on a unit of ours stands out toward the raider, past the
  footprint, the builders' reach and the member's radius (vs100 f=31027-33315: 14 units on our lab site). Sim `[ANV-STUCK]`:
  self152 1 per side, self153-155 0.
- **Metal price from the builders the store stops** (econ.rs): `p_m` rises with the share of demand cut, youngest first, as
  the engine steps builders. `decide` on vs101 parts at f=3796 from this, so vs102 records the new gate tape.
- Checks: cargo test 25 passed; sims self152-155 (vs100's tape, 2 teams, 30 min).
- Still open: T2 comes late (Advanced Lab begun 15:23, done 25:43 in self155; players' first T2 lab median 12.3 min over
  72 1v1 player-games, the same-map winners built none in 10-18 min games); the horizon credits a long-lived Moho only
  within `h`; vs101's spectator list (raided extractors undefended, 152 of our wrecks raised by Necros, the commander
  frozen 28:00-41:33, 1 extractor at 1:00 against the winners' 3).

## 2026-12-07: vs100 lost; the army no longer holds in their towers' reach or for its last straggler, raid paths keep one kind

- **vs100: lost.** From 16:27 to 21:30, 58 of 60 held for a Hammer walking out from our lab (`waiting=58 slowest=104s`),
  standing at their LLT/HLLT belt at x 4000-5000: 59 dead, `killed=0`, the attack's `t` held at 218 s.
- **Holding steps out of reach** (`hold_at`, army.rs): a holder's spot is pushed out of every armed enemy building's ground
  range plus its own radius; `[ANV-FORM] out_of_reach=` counts those stepped (shown only when above 0, so the replay stays
  text-identical where no tower is near).
- **Holders count as coming**: they stand still by order, so "getting nearer its place" had dropped them from the wave
  (`wave=34/34` of 60 with 58 waiting).
- **Hold until the fight can start, not for the wave's last member**: the front waits only to the first arrival at which
  those come beat what meets them; later members join the running fight (`wave_t=` logs the wave's last arrival). vs100
  replayed: half or more waiting on a 60 s+ straggler in 79 of 403 attack lines against 256 in the game (median wait 28 s
  against 66). The replay parts at f=7897 (4:23), when the holder change first acts, so the later counts are read from
  positions that follow the tape.
- **Raid paths keep one raider kind** (est/raid.rs): picking the first raider in the list changed kind 21 times and walked
  10 new kinds (27:15-28:12: 47 and 37 walks in one frame, 80 ms); the kept kind changed once.
- Checks: cargo test 25 passed; sim self150 (20 min, both teams, vs100's tape) clean; perf on vs100 to 10:30 slowest frame
  24 ms. **gate23 parts at frame 1 against this code** and vs100 at 4:23, so no tape judges past it: vs101 records the new
  gate tape.
- Still open from vs100: `walls` in the lab site search at 22:00-24:00 (83 ms), question growth at minutes 18-19 and 24,
  labs eaten with no T1 lab from 23:27, energy at 0 at 9:00-12:00, 1 extractor at 1:00 (winners 3), 29 extractors never
  rebuilt, our D-gun killed our own Pawn (f=24405).

## 2026-12-07: vs99 lost at 22:51; their D-gun paid as we pay ours, the wall test searched from the taken corners and kept (sim self147-148)

- **vs99: lost at 22:51.** At 9:34 every attack of an army 1.8x theirs read `None` (`gs_min=6515`) while 3 Gators killed
  12 extractors and constructors (9:30-11:30). The logged parts (new: `gs_min=v@x,z(g= way= more= t_fight= t=)`) showed
  the guard at 5815, of which their army was 3342: the rest was their commander, read at 1237 dps.
- **Their D-gun's energy:** `e_inc` read their whole energy income (scaled by metal) as free for shots, 921 against 500 a
  shot, so it fired every reload all fight. Now it is our free energy (`e_ours`) scaled the same way: they spend as we
  do. Their store had read only the seen storages (100, under one shot); it now adds the store every team has by the
  setup (`e_sto_base`, ours less our units', read once). Their commander killed 0-3 of ours a game in vs95-vs99.
- **Walling, per lab:** a lab's site is tested at our walkers' widths plus the ground units that lab makes
  (`walker_widths_for`; vs99 f=21607: the Advanced Bot Lab at (1576,3960) tested at [3,4,5,6] and walled a 7-wide
  walker once it stood). Self147 and self148: 0 pockets to 15:00 in both teams, no `[ANV-WALL]`.
- **The wall test's cost (querytardation), vs99 replayed:**
  - The same Construction Turret site was flood-filled 15 times a search, in 20-odd searches with the base unchanged
    (15:00: 1,026 ms of site searches). Answers are now kept (`walls_kept`) per widths and footprint with the ground they
    read, and asked again only when a ground in that reach came or went.
  - Each width flooded the whole window from its edge (16:00: 106 x 126 squares x 5 widths, `walls=18/45` of a 35 ms
    frame). Now one grid and one summed table serve every width, and the ground beside the taken corners is searched
    best-first toward the nearest edge. It is tested equal to the old flood on 400 generated bases (`search_matches_flood`).
  - Frames over 33 ms at 16:00: 30, then 4, then none.
- **The gate can't judge this code:** gate23's replay leaves the recorded game at f=391 (FAIL at HEAD too), and vs99's at
  f=1. vs99's only failing frame is 18:00, 100 ms: an unrecorded `isPossibleToBuildAt` replays as false, so ring searches
  walk to their full radius (11,684 squares asked). The question growth at minutes 12 and 15 (`raid_paths.miss`,
  `getCurrentCommands@update`) fails at HEAD too. Per the rule, the next real game (vs100) records the new gate tape.

## 2026-12-07: no pockets in either base to 15:00; raid paths walked again only where a building changed them (vs97, vs98; sims self133-146)

- **vs97** was stopped by me at 2:00 by mistake (not a result). **vs98: lost at 39:32.** Owner: "yeah you keep blocking
  everything". `walled.py` on vs98 (at the widest walker born by each look) found pockets from 19:00 about the base.
- **Why the wall test let them through:**
  - Each site was tested against what stood, not against the sites other builders were walking to: two clear alone
    closed a ring between them (vs98 21:00). The claims are now bodies (`own_bodies`).
  - A held lab site or a stale plan on the same ground was read as "ground already shut", which excused the building
    that really shut it (self136: three lab sites at (1600,3664)). Blocks on the new body's ground are left out.
  - Held lab sites outlived the ground they were found on: dropped when a building makes them wall
    (`[ANV-LABSITE] ... dropped`). A plan whose next job is a walling lab site is dropped and planned again. The lab
    search counted walling as one blocked lane and took the least bad of four walling facings (self145: the Bot Lab
    built on a site dropped three times as walling). A walling facing is now no candidate.
  - The test ran at the widest walker's width alone: ground shut to a Fatboy (7 squares) can still hold a 6-wide
    builder, and a Construction Turret shut 48 squares a builder stood on (self143 f=19397). Now every width
    (`walker_widths`, `walls_any`).
  - New log `[ANV-WALL]`: a building of ours that went up walling ground in, with its builder, job and plan.
  - Self146: no pocket at any minute to 15:00 in either team (self142: 7 pockets at 12:00 in team 0; self144: 4 at 15:00).
- **Raid paths (querytardation, vs98 21:00: 517 walks, 258 ms on one frame from `tower.setup` -> `raid_paths.miss`):**
  - A building used to truncate every kept path within the reach, walked again from there. Now only the stretch it can
    change is walked again and spliced in: a building put up only lengthens walks (cut where its body plus the reach
    crosses a segment), one gone only shortens walks passing near its ground (ellipse bound, then the near test).
  - `Enemy.building` means a frame going up (`unit_being_built`), not a structure. Read as "a structure", every enemy
    unit killed as a frame was freed ground and every finished enemy building that died was missed (self141: 1,661
    Instigator and 461 Halberd cuts). Fixed in `on_enemy_destroyed`, the statics in `new_epoch`, and their unseen
    commander's search in army.rs (all now `!def.mobile`).
  - `raid_paths.miss` calls a minute: self137 380/546/1,465/2,522 at 10-13:00; self140 48/29/1,049/1,859; self142
    498/543/903 at 13:00/14:00/15:00, 0-1 ms a minute.
- **vs98's "Moho never held" was the walls too.** The engine drops a build order whose site can't be reached, and the
  builder reads it as "never held". The advanced constructors that got them stood in the pockets `walled.py` finds
  (u=28732 at (1726,3672) in the pocket at (1678,3662) from 23:00; no `[ANV-SAFE]` for it at f=49800-50300). The first
  Moho order was at 24:29, after the pockets formed at 19:00. Extractors were the first pick in 340 of 1,152 builder
  picks from 25:00 to 33:00: picked, but walled in or fleeing the Gators (`[ANV-SAFE] leave`, 10,648 lines).
- **vs99 (Armada vs Cortex, Comet Catcher): lost at 22:51.** Streak 0/10. Attack-move orders: 0. One `[ANV-WALL]`:
  an Advanced Bot Lab frame at (1576,3960) at f=21607 (builder 7714, plan=true), never finished; every other building
  stood clear. Against the same-map 1v1 winners (`check_game`): behind on extractors, constructors, labs, energy and army
  at nearly every minute; the lab made only constructors from 9:05 to 12:09 (34 by then, the winners 18); the army
  stood on defence while 1.6-2x the enemy's known army (9:30-11:30, every attack valued `None`: `gs_min=6583` against
  ours=5813); extractors 17 -> 0 and none rebuilt; metal stored full from 16:00 while builders stood idle. The
  spectator's notes: `docs/spectator/vs99.md`.
- **Still open from vs98:** Energy Converters picked over extractors with
  the store full, the army switching between attack and retreat into towers, the army defending while extractors fell,
  late tier 2, `jobs`/`options` at 10.8 s a minute at 27:00.
- **Perf:** gate23 replayed leaves the recorded game (above), so a new gate tape is recorded with one real game.

## 2026-12-07: our buildings no longer wall our units in (vs96; sims self122-132)

- **vs96 (lost at 22:34).** The commander stood at speed 0 from 11:08 to 15:12. It was walled in by our own Solars,
  Advanced Solars and Radars. `tools/walled.py` (new; reads an in-memory game's truth or a real game's deep capture)
  shows pockets about the base from 8:00, at (1217,3667) and (1327,3739). It was never called stuck: the stuck test
  only counted a walk whose path length did not shrink, and a builder that stands still never qualifies.
- **The fix, one pattern, not a gap rule** (`walls_in`, `wall_groups`, `may_wall` in site.rs; the wiki's *labs* page):
  - A site is refused when it would leave ground a walker as wide as our widest (the commander, 6 squares) can stand on
    but not leave.
  - Only a building touching two of one joined group can close a ring, and the flood covers only that chain.
  - The same test runs on plan re-sites (`walls_at`), on lab sites and on Construction Turrets (now through `site`).
  - Lab-site reservations count as ground.
  - A halo of free ground about each building, tried first, starved the opening of sites (self122: lab at 2:07, the
    third Solar without a site).
  - Counting the commander in `spacing` moved the start plan (self123), so `spacing` stays half the widest lab product.
  - Results: self131/132 had no pocket until 12:10-13:00 (the last commit: from 1:20 and 3:00), and
    economies as before (self132 team 0: 20.4 metal/s at 4:00, 38.7 at 8:00, 101.6 at 14:00).
- **Stuck test:** a builder standing still with way left is now stuck too, unless an unfinished frame of ours stands
  within 64 elmos of its site. Without that exception, self124 had 81 false stucks; self125 and self132 have 0.
  `no_reach` is cleared when a building of ours or theirs is destroyed (the ground opened).
- **Perf: the gate tape can't judge this change.** gate23 replayed leaves the recorded game at f=391 (the first Solar on
  a new square). After that, 7,295 `isPossibleToBuildAt` questions in 3 minutes have no answer and come back "refused".
  - One Solar search then walked the whole map: radius 78,481, ring 128, a 48 ms frame at 2:00. The last commit
    replays the same tape at 29 ms.
  - The ring walk itself was O(rings³): every square of each ring's block was listed and then filtered to the edge.
    It now lists the edge alone (8k squares).
  - The rest is the unanswered questions. Per the rule, the next real game records a new gate tape.

## 2026-12-07: no phantom free metal, no eating at pM 1, their unseen commander guards their base (sims self118-121)

- **What went wrong after 2d5ca50.** self117-119 did not end in 30 min (self116 won at 14:45). The chain, read in
  self119:
  1. At 1:53 a Construction Turret was priced on `free=27.1` metal/s against 11.2 income and 9.4 spent
     (f=3391).
  2. It went up at 2:34 and tripled the lab's draw.
  3. Both stores were empty at 4:10 (`m=0/1550 e=2/1600`). self116 at the same moment held 469 metal and
     1579 energy.
  4. Bot Lab #1070 was eaten at `pM=23.04` (f=7755).
  5. Over 30 min, 6 Bot Labs, 5 Vehicle Plants and 54 turrets were built and eaten.
- **Fixes.**
  - econ.rs `eco`: `Eco::spill_m_plan` counts the forecast's overflow only up to the first builder whose plan chain
    ends. Past it, the forecast holds that builder idle, and the overflow was that blind tail, not spare metal. It
    used to count up to the last chain's end: about 10,000 metal "thrown away" in 371 s.
  - econ.rs `factories`: a lab or turret is eaten only while metal binds (`pM > 1`). At pM 1 the metal back buys no
    more than it is. self120 ate Bot Labs at `pM=1.00` from 12:09, and each was rebuilt.
  - army.rs groups: their commander, when not remembered, guards their start, where the attack targets it. Before,
    the waves read it as absent (self118 f=9007 `corcom#-1 meet=47`, 5 Pawns dead beside it at 5:24-5:26).
  - Turrets: a guard order counts from when it is given (`job_frame`, against `order_delay`); a turret that eats goes
    back to its lab.
- **Result** (in memory, gate23 tape, both teams our Brain):

  | run | change | turrets built / eaten | labs eaten | end |
  |---|---|---|---|---|
  | self116 | before 2d5ca50 | 14 / 2 | 0 | won 14:45 |
  | self119 | 2d5ca50 + turret orders + commander | 86 / 54 | 11 | no end |
  | self120 | + spill to the first chain end | 80 / 54 | 6 | won 22:08 |
  | self121 | + eat only at pM > 1 | 11 / 0 | 1 | won 13:21 |

- **Against the 3 same-map winners at 5:00.** self121 had metal income 15.8 (winners 22.7), army 561 (772) and
  bank 561 (217). Income fell from 20.4 at 4:00: the next gap.
- **Checks.** Tests 23/23. perf_check gate23 FAIL: 35 ms on one frame at 6:00 (the `jobs/options` pick; it was 32 ms
  before). It must PASS before the next install.

## 2026-12-06: a builder back from a retreat is not stuck; the turret came 6 minutes sooner (sim self117)

- **Cause.** The stuck check (`[ANV-STUCK]`) times a walk from the builder's best distance to its site. A retreat
  (`[ANV-SAFE] leave`) clears the job but kept that clock, so a builder sent back to the same site was "late" at the
  first look. sim self116 f=5715: Construction Bot #1224 went back to its Construction Turret frame at (1576,3672) after
  36 s away from a Grunt, and `best=303 for 36 s` barred the site to every bot (`no_reach`). The frame stood 40% built
  till 9:53, and the metal banked meanwhile: 1079 at 5:00 (same-map winners: 217).
- **Fix** (econ.rs `builders`). A clock older than the builder's current job (`job_frame`) starts afresh.
- **Result**, sim self117 against the 3 same-map winners (Comet Catcher Remake 1.8):

  | at 5:00 | self116 | self117 | winners (median) |
  |---|---|---|---|
  | first turret done | 9:53 | 3:53 | — |
  | bank | 1079 | 2 | 217 |
  | metal income | 34.1 | 27.2 | 22.7 |
  | army | 1101 | 1101 | 772 |

  Three turrets were up by 7:00.
- **Not ended.** self117 did not end in 30 minutes (self116 won at 14:45). One game can't judge a result. check_game
  shows turrets idle 58-77% of the time from 6:00 on (the open idle-turret item).
- **Model gap seen.** Team 1's one stuck line (f=16635, `best=619 for 10 s`) comes from the world's straight walk
  against the Brain's ground path. Pathing is unmodelled (README), so the AI is not tuned to it.
- Tests 23/23; perf_check gate23 PASS (33 ms at 6:00).

## 2026-12-06: the kill that ends the game is the game; in-memory games end (sims self114-116)

- **The world model had no end.** Every real game is set up `deathmode=com` (`tools/run_match.py`), but a self-play
  game ran to its minute limit: self114's copy lost its commander at 25:23 and its builders stood idle to 30:00
  (`check_game`: FROZEN). The world now counts the teams with a commander alive once a second and, when one is out,
  writes the harness's `decided` / `final` / `RESULT winners=` lines and stops. Self-play games now have a result
  that `swing` and `batch` read. self115: team 0 wins at 25:24.
- **Our army sat on a 3:1 lead for twelve minutes.** self115 13:00-19:00: ours 10.5k-27.7k against their 3.8k-17.0k,
  yet `defend`. The commander attack read `com=1 case=out taken=15208 loss=345 home_lost=15315 keep=0.96`, `att` -4 to
  -81. The kill was priced as material: all of theirs, against their army's raid on our base meanwhile. That raid
  grows with our base, so the kill never paid. Under `deathmode=com` the kill ends the game, and nothing of ours can be
  lost after it. A kill the fight finishes (`razed >= 1`, one survivor) now keeps all we hold too
  (`standing_m + army_m`), less the raid and the fight's losses. self116: the attack goes in from 12:25 and their
  commander dies at **14:45** (was 25:24). The same-map 1v1 winners ended theirs at 10.1, 14.5 and 18.0 minutes
  (`runs/replays.db`, Comet Catcher Remake 1.8: Hellontoast twice, Artur91).
- vs the same-map winners at 5:00 (self116): metal income 34.1 (22.7), army 1101 (772), bank 1079 (217); the bank is
  the top gap.
- perf_check gate23 PASS. Tests 23/23.

## 2026-12-06: no idle lab - eaten when idle, rebuilt if needed; reclaim in the forecast (vs95, sims self104-114)

- **vs95 (real game, Comet Catcher, Armada vs Cortex): LOSS at 51:31**, below the same-map winners on both from 5:00;
  killed 9,814, lost 40,466 (docs/spectator/vs95.md). The streak toward 10 wins is 0. The losing copy's freeze was
  fixed earlier this session.
- **Idle labs are eaten** (owner: "there should never be an idle lab. i it is idle, it should be eaten and
  repurposed!"). `factories()` reclaims a lab none of whose units is worth its cost, and an idle construction turret,
  with the builders in reach (or the nearest walker): `[ANV-EAT]`. BAR returns the whole metal cost (`modrules.lua`).
  - Only into a store with room for it now. Eating into a full store raised the metal thrown away from 8.5k (self105)
    to 43.8k (self110); with the gate, 30.4k (self111).
  - Only what we can rebuild (owner: "if you want to eat labs you need to have enough build power to rebuild them when
    needed"): the mobile builders whose options hold it must rebuild it within the horizon (`build_secs`). The log
    gives `rebuilt in X s of h=Y`. Late game it never bound (1-2 s against 450-570 s, self113); it guards the early
    game and advanced labs with no advanced constructor.
  - A lab we eat is not a lost plan: `on_destroyed` skips `plan_lost` for eaten units (replans 286 -> 58, self108).
  - Labs idle after 12:00: 2-11% of lab-time (self111) against 15-87% before (self104). Construction turrets now
    sit idle 60-84%; 75 of 80 eats were turrets.
- **Why labs read idle while metal spills**: the forecast threw away half the world's metal (self111: 90k against
  177k). Measured part by part at 27:00 (self113, `ANV_DRAW`): job metal draw 268.5/s forecast against 249.6 in the
  world, energy 4,293 against 4,028, income at the start equal. The gap was the eaten units' metal coming back,
  unforeseen (2 Bot Labs and 2 turrets, ~1,400 metal in those 30 s). Now each eat under way is a flow handing back its
  metal at its end (`Flow::back_m`, a twelfth log field), its time left read from the unit's health. The world takes
  health as it reclaims, as the engine does (Recoil `CUnit::AddBuildPower`). self114: the forecast's spill 236k
  against the world's 340k (69%; was 51%), metal |err| 744 -> 557.
- **Still open**: self114's economy runs away, unspent (metal 600/s at 30:00, the store full at 29k, 13 Fusions
  overflowing energy, 83 turrets, 91 Construction Bots of the fast kind). Late-game spending capacity is next, then the
  0-10 min planned-job over-claim (1,803 metal per 30 s forecast against 830 used).
- Tools: `sim_check` prints the forecast's thrown-away metal against the world's (`wM_sim`/`wM_tru`) and takes
  `--now`; `play` writes `live_series.txt` with `wasted=` and takes `ANV_DRAW=<frame>` (`ANV_DRAW_M=1` for metal).
  A test that reverted: a lab's flow ending with its queue (self109, energy stalled early, waste 62k).
- perf_check gate23 PASS (32 ms at 6:00). Tests 23/23.

## 2026-12-06: perf gate passes; a frame rebuilt 2,272 times; the army that walked home (sims self92-94)

- **perf_check gate23 PASS, slowest frame 29 ms** (was 66 ms at 6:00). The changes:
  - lab sites searched about home only;
  - a per-frame memo of a lab's fight value (`fight_of`);
  - converters and towers bound by their value before any site search;
  - a square lab searched once for all four facings;
  - side searches only on clear ground;
  - a plan's later sites forecast beside the job before (`Eco::beside`, from the ground's depth) instead of searched:
    10 of a 45 ms frame's 16 searches.

  Tests pass 23/23.
- **A Sentry rebuilt 2,272 times** (self92, 12:20-30:00, (3776,2832)):
  - **Cause:** `foe_reach` counted only enemies in sight now, so the Exploiter our scout saw at 4:47 stopped counting.
  - **Fix:** an enemy building now stays in it where it was seen, and in the commander's cover test.
  - **Fix:** a frame the enemy kills now stops its builders, who pick again; the engine had kept the order forever.
  - **Result:** self93 had 1 Sentry at the end and 20 losses all game.
- **The army walked home under `attack kept`** (self92):
  - **What happened:** the army was in Cortex's base at 10:00-12:00 and at (851,5308) by 30:00.
  - **Cause:** `form_up` spaced members by the widest blast of every unit Cortex's labs could make (`enemy_mix`'s stand-in
    for an unseen army), so 106 members stood ~40 rows deep.
  - **Side effect:** every join reshuffled the rows, giving self93 222k orders that replaced a different order by 30:00.
  - **Fix:** `their_blast`, the widest blast of the enemies known, used by both `form_up` and `group_spacing`.
  - **Result:** self94 had 48k such orders.
- **Against the same-map winners (Comet Catcher, 3 games), at 5:00:**

  | measure | self94 | winners |
  |---------|--------|---------|
  | metal income | 24.9 | 22.7 |
  | army | 864 (self92) | 772 |
  | bank | 917 | 217 (still the top gap) |

  Self-play at 30:00 is not decided: income 275 against 52, both armies standing.

## 2026-12-06: every site priced against their whole army (hold_check, sims self72-76)

- **`hold_check` judged only the buildings a raid reached**, which hid the price's error. Now a building no raid came near
  within its horizon counts as kept (`(no raid came)` in `--list`), and the summary line counts them.
- **The price is pessimistic wherever no raid comes.** Buildings priced under 0.25 survived as follows:

  | game | survived |
  |------|----------|
  | self74 | 45 of 46 |
  | self75 | 61 of 62 (extractors: 40 of 41 kept at an average price of 0.09) |
  | self72 | 23 of 38 |
  | self73 | 26 of 37 |
  | self76 | 37 of 55 |

  In the lost games it also errs the other way: self72 kept 3 of 23 Advanced Bot Labs priced at 0.99, and self76 kept 1
  of 11 Advanced Vehicle Plants priced at 0.91. Brier 0.28-0.43, worse than one constant.
- **Cause:** each site is priced against the raid that *can* stand there (`raid_first` -> `raid_then`): every enemy that
  can reach it in time, seen or unseen. At self75 5:40 the corner extractor (600,872) read `raid=17.4 held=0.00`.
  Cortex had 15 units in all (11 Grunts, 3 Levelers, 1 Rover), every one 5,000+ from it. Every other site read the
  same army at the same moment. One army stands in one place. A player asks which of our sites it would reach first, and
  Vritrasura's point is the same: a site out past our front is the one the front can't back.

## 2026-12-06: the unspent metal at 5:00 (sims self75-76)

33 sims since gate23 (self44-76). The army issues no attack-move: `fight_to` and `patrol_to` (game.rs) have no caller.
- **The top gap against the same-map winners is metal left unspent at 5:00: ours 1116, winners 217** (self74). The 3
  Comet Catcher 1v1 winners (runs/replays.db) built by 5:00 one Vehicle Plant, 14-25 Rovers, 4-5 Construction Vehicles and
  2-6 Sentries, on 13.5-22.7 metal/s. We had one Bot Lab, 2 Construction Bots until 4:25 and 9 Pawns, on 22.7-27.8 metal/s.
  The lab never stood idle (Pawns 1:14-3:16, Construction Bots from 4:02), so it spends at most ~6 metal/s, and the
  builders walk to far extractors.
- **A builder walking to its site counted as spare** (econ.rs `free_by`: `spend <= 0` read as free). Now it is free only
  once its walk and its build end within the lab's build time. Right, but it changed nothing in the opening: self75's first
  5:00 is self74's (`spare=3` stands, all three builders do come free within 23 s).
- **Tried and reverted:** a spare builder counted at its plan's metal per second instead of its fastest. The lab made a
  5th Construction Bot by 5:00, but the bank still rose (4:00: 956 against self74's 163). The extra constructors went to far
  extractors too, and the Pawns they replaced were missing at the first raid (metal 13.5/s at 5:00, game lost: army 30:00
  956 against 28,019). The number of constructors is not what holds the spending; what spends metal near the base is.

## 2026-12-06: posts fight the raider where it hits; Geothermals only on vents in the world (sims self70-74)

31 sims since gate23 (self44-74). Owner: "He will win who knows how to handle BOTH superior and inferior forces";
Vritrasura: a Geothermal taken at any cost, ahead of a front that can't follow, costs the lab and then the front.
- **The in-memory world now writes its truth** (`g00/truth.txt`: born, done, dead with the killer's team, and each armed
  unit's place once a second), and `hold_check.py runs/sim/<name> [--team 1]` scores the hold price on it.
- **self72: the superior force stood idle.** 20 of 23 Advanced Bot Lab frames died at (1768,3672) at 20:35-23:30 to a
  Leveler and a Thug. Meanwhile 169 of our armed units stood 300-600 away, 102 of them "kept at (1480,4058)" by a post
  that held at the unit it guarded (`won=0.99` was right: 57,286 against 25,968). **Fix (army.rs):** a post whose raider is
  hitting ours goes to where it hits. `a <= gs` still drops a post that would lose there (`[ANV-POST] ... on=hit|guard|hunt`).
- **The hold price counts the warning** (raid.rs `warning`, hold.rs): the time from the raid entering our sight or radar to its
  first shot is added to the defence's time (docs/wiki/raid-model.md).
- **The world let Geothermals stand anywhere.** On this map the engine found no vent in the whole map (gate23 f=60433,
  radius 36,470: -1). The model let 92 Geothermals up (self73) and 72 for Cortex (self71). Every sim's energy since gate23
  is off by that. Now a vent-only kind stands only where the tape's engine gave it a site (play.rs `vents`).
- **self74** (the first sim with real vents): army 30:00 ours 36,178, Cortex 2,972; our units lost 1,170 against 1,868 of
  theirs. vs same-map winners: unspent metal 5:00 **1116** (winners 217, the top gap), army 4:00 399 (547),
  5:00 690 (772), metal income 5:00 27.8 (22.7). hold_check Cortex: Brier 0.460, Advanced Solars priced 0.99 with 4 of 22 kept.

## 2026-12-06: the economy forecast keeps the builders' planned jobs (sim self69)

26 sims since gate23 (self44-69).
- **The forecast that prices energy (`Eco::p_e`) and the 30 s `[ANV-SIM]` forecast now play each builder's planned
  next jobs (`Plan::jobs`)**, queued behind its current job (`sim_state_planned`, `State::after`, `:>j` in the flows).
  Until now every builder stopped after its current job, so the forecast saw energy recover that never did:
  - the energy forecast read 75-1278 above the store 30 s later at 3:00-8:00 (self68, `tools/sim_bias.py`, new);
  - a Solar read `short=0.0` with the store at 0 (f=7351);
  - `pE` flapped between 0.017 and 2.4 from one pick to the next.
  The order search's own base leaves the planned jobs out: it is choosing them.
- **The Halberd** (owner: "Halberd really that good?"): no. By unit facts (`corhal.lua`: 640 metal, **13000 energy**,
  12900 build time, 4350 hp, range 300, speed 45) its hp x dps per cost^2 is about 2.0: the Brute and Leveler's level,
  below the Thug's (2.6). It read strong only with energy priced as free (self68 2:43, `pE=0.017`, the store at 0).
  0 of the 18 Cortex 1v1 winners in `runs/replays.db` built a Hovercraft Platform or a Halberd.
- **self69 against the 3 same-map winners** (Comet Catcher, `vs_winners --map`), self68 in brackets:
  - energy income at 4:00: 184 (111), winners 150;
  - army at 4:00: 453 (378), winners 547; at 5:00: 648 (606), winners 772;
  - unspent metal at 5:00: 1190 (1849), winners 217. Still the top gap;
  - Cortex's first Halberd at 11:01, 13 made (self68: 58 ordered).

## 2026-12-06: idle labs priced out, the world model's held lab queue, constructors on the lab (sims self64-68)

In-memory self-play on gate23's tape (Comet Catcher, Armada vs Cortex, both our Brain). 25 sims since gate23
(self44-68), so the next real game comes after 25 more. Owner: "a lab where you produce nothing is completely worthless
unlike a build turret", "most openers are with 2-3 lab-boosting constructors", "nobody builds hover platforms",
"fallback? ... keep it simple".
- **Every unit a lab makes counts by force** (`lab_output_value`). Until now only the share made before the armies meet
  counted; the rest counted at metal x pM, so a unit of spilled metal was worth 0. Through that split a Hovercraft
  Platform read 2557 against the Bot Lab's 2245 (gate23 sim f=16200; 0 of 3 same-map winners built one, 2 of 110 1v1
  winners did, both on Supreme Isthmus).
- **What a draw pays for energy is capped at what making the energy costs** (`Eco::e_make`, `energy_make_price`): the
  cheapest energy producer our builders can build, cost_m / (energy over H - cost_e). At `p_e` a Rocketeer read 2554
  with the energy store full: 123 idle lab reads, 152 units in 30 min from 12 labs (self65). `p_e` stays the
  producers' price: with the cap there too, a Solar was worth nothing and team 0 stopped at 111 e/s (self66).
- **Constructors on the lab, valued** (`assist_lab`, `[ANV-ASSIST]`): every pick prices the builder's time at each
  producing lab over the lead job's seconds, from the metal nothing else spends. `help()` (the nearest unfinished
  building, then a lab, unvalued, and only when no job paid) is gone, with `[ANV-HELP]`.
- **A new lab is weighed against more turrets on a finished lab** (any lab, not just a twin): `alt` = what the lab
  makes over that lab's output, plus the turrets the same flow would need.
- **World model: a unit finished by an assisting builder left the lab's queue held for good** (`play.rs` lab step;
  Recoil `CFactory::FinishBuild` lets it out whoever gave the last step). In self67, Bot Lab #1070 was `making` a
  finished unit from 14:48 to 30:00: 34 lab decisions all game, both stores full, team 0 at 6.9 m/s at 30:00.
- **self68** (all of the above): team 0 makes 200 m/s and 301 units at 30:00 from 1 Bot Lab, 2 Vehicle Plants and 1
  Advanced Bot Lab, with 12 Construction Turrets, 100 lab assists and no Hovercraft Platform. Against the 3 same-map
  winners (`vs_winners --map`): lab at 50 s (winners 77), metal income above theirs from 3:00 (22.7 vs 15.8 at 4:00),
  army below theirs at 4:00-5:00 (378 vs 547, 606 vs 772). Top gap: the bank at 5:00, 1849 against 217. The metal is
  there and the lab doesn't spend it: that's next.
- Open: team 1 (Cortex) still put up one Hovercraft Platform at 2:43 (`lab:corhp v=862 made=7089 kept=5522`): the same
  metal makes 28% more force as Halberds than through the Bot Lab, energy at pE=0.017. Find what the force model misses
  about hovers on land. The `[ANV-FAC]` fighter line now ends with `cost=` (the unit at `Eco::cost`).

## 2026-12-06: sims self89-91: turrets on the metal no plan spends, and drawn in the forecast once up

| sim | change | 3:00 m_inc | 5:00 m_bank | 5:00 army | 5:00 e_inc | turrets 30 min |
|---|---|---|---|---|---|---|
| self88 | before | 18.1 | 1749 | 723 | 151 | 8 |
| self89 | lab and turret free >= `spill_m_plan` | 9.9 | 0 | 408 | 151 | - |
| self90 | turret only | 18.1 | 1820 | 432 | 198 | 274 |
| self91 | + a planned turret draws its lab in the forecast | 13.5 | 717 | 1027 | 204 | ~45 |
| winners | | 13.5 | 217 | 772 | 220 | median 7 by 20:00 |

- **`Eco::spill_m_plan`**: the metal the forecast throws away while the builders' planned jobs run (to the last
  `Out::done`), the turret's free-metal floor spread over its life. At f=7681 (self88) the turret read `free=0.0 v=-531`
  with 1153 banked and 13400 thrown away with 45 jobs planned. On the lab too it put up a Vehicle Plant and a second Bot
  Lab (`v=190058`, 2:31) and cost 5 extractors (self89), so the lab doesn't take it.
- **A planned turret draws in the forecast** (`job_flow`: `then_m/then_e` = the nearest lab's draw x turret bp / lab
  bp, the world model's `Order::Guard`). Without it every next turret saw the same free metal (self90: 274).
- Team 0 lost self91 (1574 to 548): Cortex runs the same code. Open: the turrets still outnumber the winners' (~28 by
  20:00); `pM` (worth/drawn) runs to 20-36 in self91's midgame and to 787242 in self90's (a turret `made=2894097` on
  2300 metal); perf_check gate23 FAIL, 66 ms at 6:00 (unchanged). Tests 23/23. Sims since gate23: 48.

## 2026-12-06: sims self78-88: a lab fed with the energy it buys; the converter read off the jobs under way

In-memory self-play on the gate23 tape (Comet Catcher, Armada vs Cortex, 30 min), team 0 against the same-map winners:

| sim | change | 3:00 m_inc | 5:00 m_bank | 5:00 army |
|---|---|---|---|---|
| self77 | before | 18.1 | 1800 | 777 |
| self79/88 | lab and turret priced fed (`fed_output`) | 18.1 | 1749 | 723 |
| self80-85 | + spare metal in the lab's `free` (`Eco::m_spare`) | 4.3-9.9 | 1-67 | 408-615 |
| winners | | 13.5 | 217 | 772 |

- **A lab and a turret are priced with the energy they buy** (`Brain::fed_output`, jobs/lab.rs): valued on free energy
  only, nothing spending read as no energy to spare and a second Bot Lab as unfed (self77 f=8100-8926 `free=32.0
  eFree=14.1 made=3461`, metal 1643/1750). Notes gain `eBought=`.
- **Tried and taken out: `Eco::m_spare`** (the forecast's unspent metal in the lab's `free`). The forecast holds no
  jobs past the builders' planned ones, so it read the whole income as spare: the lab at 0:16 (self83) and an Energy
  Converter at 1:14 that emptied the energy store (self80/81/84/85: the extractors lost upkeep, metal income 5.4 at
  3:00). The tail is not spare metal.
- **The converter's energy** is now the forecast's spill over the run of the jobs under way (`Eco::run_now`), not this
  moment's flows: `over=18.5` to the planned jobs' end at f=2221, `over=0.0` over the jobs under way (self88). The old
  room/asked/pulled/m_share formula is gone. A `lost` term (the converter's draw against the totals) read 0 (a shortage
  only delays jobs) and was taken out.
- **The aimed raid** (est/raid.rs `raid_aimed`, `front_lead`): posts and the hold judge raids where they land.
- Gap now: the bank. Income runs above the winners (5:00 31.8 vs 22.7) and the army at theirs (723 vs 772), but 1749
  metal sits unspent at 5:00: the turret is chosen at 4:30 (f=8086, `nano v=11082 t=140`), the twin Bot Lab rightly
  priced below it (`alt=43`, `v=-417`). Spending lags the income by a build.
- **perf_check gate23: FAIL** (committed 14fd826 too: 51 ms at 6:00; now 66 ms, `lab.out` 19 ms/38 calls from the fed
  price's second valuation, `site=35/71`). The open 6:00 frame noted with gate23. Tests 23/23. Sims since gate23: 45.

## 2026-12-06: gate23 LOSS at 21:45 (new gate tape); the opening's lab and extractors into an empty energy store

**gate23** (214adb4, Comet Catcher, Armada vs Cortex, spectator note `docs/spectator/gate23.md`): LOSS at 21:45, below
the same-map winners on both from 5:00 (metal income 3.1 vs 22.7, army 54 vs 772). Streak 0/10. Attack-move: none
(`Game::fight_to` has no caller). The opening put Solar x6 and 14 extractors before the lab (lab 241 s, winners 77 s;
first Pawn 4:13); every commander rescue read `worth=0` (209 lines, 3:17-5:00); 12 of its 20 extractor orders came
with the energy store under 5% (owner: "you just build metal extractors despite stalling"; gate17 22/80, gate18 16/44,
gate21 36/143, gate22 5/83). gate23 is the new gate tape: `perf_check runs/gate23/g00:0` FAILs on one frame, 43 ms at
6:00 (a new constructor's first site questions, `site=33/44`, `lab.site=18/10`; the live game had it too, 41 ms at 5:52);
no growth (asked-again a unit at most 74.5 against 136.0). Open: that frame.

Read from the code, not the log:
- **The spill floor spread over a lab's life.** `Eco::spill_e` was a rate forecast over the jobs' run and the lab and
  turret floored their free energy at it for their whole `left` (~1600 s). At f=1, with no job given, the forecast
  throws the commander's whole 30 e/s away: `eFree=30.0`, the lab's `made` 19831 -> 291701, every value x12, and the
  order search put the lab 20th. Now a total over the run, spread over `left`: gate23 f=1 replays extractor, Solar x3,
  lab (gate22's order).
- **The energy price set the run's mean gap against its mean spill.** A spill late in the run cancelled an empty store
  now, which no store can carry back: gate23 9:22, store 0/1800, `pE=0.017`, a Solar `v=-57` against extractors at +400.
  A new draw costs nothing in a second energy is thrown away and the full price in a second it binds, so the price is
  now the full one over the share of the run's seconds that bind, each against its own spill (the self46 case,
  `pE=0.99` with 1654 e/s spilled, stays cheap: its gaps were few seconds).
- **A lab draws only while its queue holds an order** in `eco_read` too (self51 f=50072: spend 226.6 against income
  197.9 with the metal store full, `free=0.6`).

In memory on gate23's tape (the world is deterministic; the seed changes nothing): self53 (all of it) and self54 (the
old price) are the same game to 5:00 and part at 6:00, both with the metal store full from 6:00 (`owed=4199` of
unfinished frames held against the store, the lab read `free=13.7`); at 28:00 93 vs 142 metal/s, one game each, the
split grown from 6:00. Extractors ordered into an empty store: 0 in both; picks with the store empty at the floor price
1/7 (new) against 4/21 (old). The sim rarely empties the store (7 such picks against gate23's 77): the world model's
energy is short of the engine's there. Open: the metal store full from 6:00 (`owed`), Light Laser spam (self54: 104),
the commander's rescue `worth=0`.

## 2026-12-06: gate22 LOSS at 44:13; the economy's waste counted from the game's rules (self44-51)

Streak 0/10. gate22 (fde9538, Armada against BARb's Cortex, Comet Catcher): **LOSS at 44:13**, below the same-map
winners on both from 5:00; army 0 from 30:00 (`docs/spectator/gate22.md`). No attack-move was given (`Game::fight_to`, the
engine's `CMD_FIGHT`, has no caller: every army order is a move or an attack on a named unit). Rules taken from the game's files, not from our logs (owner: "AGAIN GOING AFTER
THE LOG INSTEAD OF THE ACTUAL GAME FILES"):

- **Energy thrown away is free.** BAR's converter gadget converts every unit above `mmLevel` with no look at the metal
  store (`game_energy_conversion.lua`:295-317). The forecast now counts it (`sim::Out::e_spill`, `Eco::spill_e`). A lab
  and a turret read their free energy never below it, and energy is priced only while the forecast's gap exceeds it.
  self44 (Armada) read `eFree=0` with 27.8 e/s thrown away; self46 (Cortex) built 14 Bot Labs on `pE=0.99` with
  1654 e/s spilled; after: 4-8 labs.
- **A converter is worth the metal the store keeps** (`converter.rs`: the forecast's `spill_m` comes off its make).
  self47: 62 converters into a full metal store; self48: 31.
- **A lab draws only from its queue** (Recoil `CFactory`; `play.rs` pops a lab's order when the unit is done). The
  forecast counted an empty lab, and every builder guarding it, as drawing: self48 f=42000, 185 m/s forecast against
  37 spent; self49: 141 against 153.
- **A crawling bomb fires once a life.** armvader's two weapons are BAR stand-ins (`customParams.bogus`, armvader.lua;
  skipped by `game_zombies.lua`:423). Per reload, 13 Tumbleweeds read `dps=2173` each and Cortex's front 40,524
  against its own 6,697 (self49 f=45007): Cortex defended with a lead of 1.4-3.5 from 14:00 to 30:00. `defs.rs` reads
  `bogus`; a unit armed only with stand-ins is a kamikaze (one blast a life). self51: the inflation is gone.
- **The plan's staleness check** (`econ.rs` `reach`) allows the drift of one step plus the part step (gate22 f=886: the
  lab dropped out of the opening on `m=739 e=1050` against a forecast of `m=677 e=1100`).

| run | Armada adv. vehicle plant / adv. lab / moho | Cortex | note |
|---|---|---|---|
| self45 | no advanced lab | - | 6 Bot Labs, 17 turrets, 68 Light Lasers, 34 converters |
| self46 | 19:16 / 21:38 / 22:05 | 14 Bot Labs | 100 Light Lasers |
| self47 | 19:21 / 21:45 / - | adv. lab 14:13, moho 17:53 | 62 converters |
| self48 | 18:46 / 27:20 / - | - | 31 converters |
| self51 | 22:29 / 17:59 / 21:08 | adv. extractor 15:55 | 77 / 50 Light Lasers |

Same-map winners at 20:00 (3 Comet Catcher Armada games): 13-52 armed statics, 12-27 Light Lasers, 2-3 labs, 0-6
advanced extractors. Still open: Light Laser spam (50-100 against 12-27), metal full at 12:00 and 28:00 (self51), and
Cortex's army split over posts: 16 of 22 units on four posts against two Maces 22 s off (`kept ... gs=0`), its body of
1-7 never strong enough to attack (`att=-`, `gs_min=8347` against `ours=2279`).

perf_check on gate22: **FAIL**, and gate22's tape can no longer judge the code (its replay makes 1,091 picks against the
game's 299): a new gate tape is recorded next, with one real game (6 in-memory games since gate22).

## 2026-12-06: gate21 LOSS at 30:56; owner's games (#145): frozen commander, lab spam, no turrets, no T2

Streak 0/10. The owner played 4 games against Anarvā and won them all easily (#145).

**What the owner saw, and the cause found in the code:**
- **Commander frozen under fire.** Fire from an unseen shooter carries no attacker, and the safety rule (econ.rs) built
  its foes only from named attackers. Every cover priced at 0, and the tie-break picked the commander's own spot (owner
  games: armcom #22185, legcom #30774, corcom #26370, `foes=0 dps_in=300-573`).
  - Fix: the engine's hit direction (`attackeeDir`, EngineOutHandler.cpp:378-407) is now packed into the damage event
    (engine.rs). `on_damaged` places a heard shooter along it, within our sight and that weapon's range (`Own::heard`).
  - Safety's threat, `shot()`, off-reach and walk cost now count those shooters. It logs `heard=[(x,z):reach/dps]`.
  - The world model (play.rs) now sends attacker -1 when the shooter is not seen, with the direction.
  - self39: a Construction Bot (#4899) walked out of `heard=[(1948,3519):380/104]`.
- **Commander risk paid as credit.** `com_risk_rel` returned a negative risk as value, so a worthless job read positive
  (self38 f=38341: armhp `made=0 kept=0 com_risk=-91598 v=52100`). It is now clamped at 0.
- **Lab spam, no Construction Turrets.**
  - Winners on Comet Catcher (3 games): 3 turrets by 10:00. All 110 1v1 winners: median 4 at 10:00, 7 at 20:00.
  - Ours: gate21 0/1/1/1 at 10/15/20/25 minutes; self37 had 8 Bot Labs, 5 Vehicle Plants and 4 Hovercraft Plants.
  - Fix (lab.rs): a second lab of a kind we already have is priced against the cheapest turret our constructors can
    build for the same draw (`alt=`).
  - Fix: turrets in reach now count toward the advanced lab's build time. self40 weighed it at one Construction Bot's
    80 build power beside 22 turrets and never built it.
  - Fix (lab.rs, nano.rs): free metal is never less than what the forecast throws away (`spill_m`). The jobs given
    said spend 43.6/s against the engine's measured 21.6, so labs and turrets read `free=0` with the store full.
- **Self-play on gate21's tape, 30 minutes:**

  | Run | Labs | Turrets (10/15/20 min) | T2 lab | Moho |
  |---|---|---|---|---|
  | self37 | 17 tier 1 | - | 22:33 | 1 |
  | self40 | 5 tier 1 | 22 | none | none |
  | self42 | 4 tier 1 + armalab + armavp | 1/3/8 | 23:25 | 28:42 |

- **Still open:**
  - The advanced lab comes 11 minutes after the winners' 12:42, and the metal store is full at 10:00 and 20:00. At
    10:00 energy binds (lab `eFree=0`, pE=2.5).
  - The army defends at home 63% of its ticks (owner games: `defend` 5,253 of 8,270; f=19447: ours=2500, enemy=1180,
    defend kept).
  - Moves into impassable ground on the mountain map.
  - Commander deaths walking into tower range.
  - Log volume: ANV-SAFE 16,958 lines.

## 2026-12-05: gate20 hung in the AI at 18:10 (no result); hangs are now caught and replayable

- **What happened:** gate20 stopped inside the AI's update at f=32702 (18:10), in the commander's job search right after
  `weighed again: claims`. The engine waits on the AI, so the harness couldn't read STOP. The game was killed and the demo
  was lost. It has no result and does not count toward the streak.
- **Why it couldn't be replayed:** the tape was written out every 30 frames and ends at f=32700, so it stops before the
  hang. Replays with frames added by hand left the recorded game before reaching 18:10.
- **Fix (tooling, not gameplay):**
  - `tape.rs`: the tape is written out at every update and at the start of every job search (`tape::flush`, econ.rs).
  - `run_match.py`: a tape that stops growing for 120 s while the game runs means a hang. run_match kills the game
    and writes `g00/HUNG` with the last update on the tape.
  - `swing.py` prints `HUNG` with the result, and `check_game.py` prints it as the first FAIL.
  - `runs/gate20/g00/HUNG` was written by hand.
- **Suspect, not yet confirmed:** the commander's copy climb has no count bound beyond the gain test. gate20's copies
  per minute rose from e+14 to e+18. The next hang's tape will settle it.
- **Gate tape:** gate21 is played to record the new one (gate16 leaves its tape at f=1 since 26efae2).

## 2026-12-05: the opening order search weighs each first job with its energy beside it

- **Gap:** the lab came at 49 s with no extractor first. The 3 winners on Comet Catcher build two extractors, Solar at
  25-41 s, and the plant at 69-81 s; metal bank 640-840 at 1:00. Ours: 59 (gate19).
- **Cause:** a search gap, not a value. The extractor first was only played with its Solar where the value-per-second
  order put it, behind every near extractor.
  - Our own economy run scores the winners' order higher: extractor, extractor, Solar x4, lab `got=561235`, against
    530284 for the Solar first that won (gate19 tape, f=1, measured with a temporary probe).
- **Fix (econ.rs):**
  - Each first is played with its first energy job right after it as well (`plan(.., near)`).
  - After the energy copies, the lab moves one step at a time through the best order while that gains.
- **Feedback:**
  - gate19 f=1 now plays extractor, Solar x3, lab (`mex:got=547803`).
  - In self35 (self-play) the extractor first rose from 376k to 480k but still lost narrowly to the Solar first (484k).
  - Runs per game are unchanged: `plans.eval` 1,864 against 1,876 in self34.
  - Tests: 23/23.
- **perf_check gate16:** the replay leaves the recorded game at f=1 (it now picks the extractor where gate16 built a
  Solar), so it can't judge this code. A new gate tape is recorded (gate20).

## 2026-12-05: gate19 LOSS at 28:56 (streak 0 of 10); posts no longer turned every second

- **Result:** below the 1v1 winners on this map on both economy and army from 4:00 (metal income 11.2 against 15.8, army
  270 against 547). The base was erased at 22-24 and the army (about 9k) was wiped at 24:00-24:40.
  - Opening: lab at 49 s with no extractor first, extractors 4 against 7 at 4:00.
  - Extractors were lost to raids: 12 at 9:00 down to 2 at 15:00.
  - Their buildings were never scouted after 9:00. Spectator note: docs/spectator/gate19.md.
- **Attack-move:** none (`fight_to` has no callers).
- **Raid paths:** found from `raid_from`; `path init@raid_paths.miss` asked again 0 a minute (gate18: 98%).
- **Posts:** dropped 9 (gate18: 1,421). But moves still flooded: 2,267 at 22:00.
  - `decide --orders` now names each order's scope, a tool gap closed. It showed `@army.post` 1,884 and `@army.tick`
    1,566 in 21:00-23:00.
  - Cause 1: a post at a unit of ours ended "raider unseen" and was sent again the same tick (494 pairs), so 22-27
    members turned between it and the body every second (f=38107-38197).
  - Cause 2: a post's move was sent again whenever its point moved a tick's walk.
- **Fixes:**
  - An unseen raider's post at a unit of ours is judged on its disc, as the posting rule sends it.
  - A member's move is sent again only past its weapon's range.
- **Checks:**
  - self34 (gate19 tape, 23 min): 0 unseen-ends against 169-207 in self32/self33.
  - perf_check gate16: PASS. Tests: 23/23.
- **Next:** the opening (extractors before the lab, bank), metal waste in self34 (13 minutes), and keeping extractors
  against raids.

## 2026-12-05: a post kept by the rule it was sent with (querytardation, dithering)

- **The fault:** gate18 at 14:00 (decide) sent 937 moves in one minute, about 30 per unit; Mace #30066 got one every
  second. The order-queue reads followed: `Unit_CurrentCommand_getParams@update` was asked again 793 of 810 times.
  - The posting rule sent a post on what meets it once their army sees ours coming (`guard_react`, window capped at the
    raider's kill).
  - The keep rule, a tick later, judged it on everything that could reach it from now. #21802 at (2472,1909) was sent on
    `gs=284` and dropped on `gs=3561`, then sent again, every second.
- **The fix** (`army.rs`, `post_when`): each post keeps its moments as frames (when they learn of it, the end of its
  window). The keep rule judges with the time left of both.
- **Checks:**
  - self33 against self32 (gate18 tape, 15 min, team 0): 1 post dropped against 125, posts kept 280 against 114, new
    posts 296 against 584.
  - perf_check gate16: PASS. Tests: 23/23.
  - Self-play diverges after the change, so its other checklist lines are not this change's.

## 2026-12-05: raid paths walked from where a raider stands (querytardation)

- **The fault:** their base point (their labs' centroid) can be ground a raider kind can't stand on. From there the engine
  finds no path. In gate18, replayed to 23:00, 3,255 of 3,497 raid-path walks came back empty, for path type 30 at
  (6626,1667) with `trunk=0`. Each empty walk was asked again whenever a building of ours was gone, which made
  `path init@raid_paths.miss` 98% asked again, about 300 a minute.
- **The fix** (`est/raid.rs`, `raid_from`/`raid_open`):
  - Once per base and kind, one walk goes from our base toward their labs. The walk stops within their biggest lab's
    footprint plus the raider's (QTPFS `badGoal`: a goal it can't reach is searched toward the nearest point it can reach).
  - Its end is the origin of every raid path.
  - When that origin has no way to our base, no building's walk is asked. A building gone asks the one origin walk again.
- **Checks:**
  - gate18 replayed: `path init@raid_paths.miss` asked again 0 a minute. The 181 origin walks have no answer on the tape;
    a tape can't answer a question never asked live.
  - perf_check gate16: PASS. Tests: 23/23. self32 (gate18 tape, 15 min) ran.
  - The world model (`play.rs` COMMAND_PATH_INIT) returns the end point with no blocking, so self-play can't show a
    blocked origin. This is listed as unmodelled in SCRIPT_SIGHT.
- **Still open:** perf_check on gate18 fails on question growth in minutes 12-19. The order-queue reads in `update`
  (`Unit_getCurrentCommands`/`getId`/`getParams` about 800 a minute at 14:00, about 98% asked again) and
  `Unit_Weapon_getReloadFrame@w.micro` (606/788) are next.

## 2026-12-05: gate18 LOSS at 23:08 (streak 0 of 10); the commander's risk counted against standing still

**gate18 (889dd64, real game, spectator `docs/spectator/gate18.md`): LOSS at 23:08**: our commander was killed at home
under Cortex HLLT fire. We fell below the same-map 1v1 winners on both from 11:00, killed 6,750 and lost 25,826, and our
extractors fell from 20 to 5 between 11:00 and 22:00.
Against the winners:
- The opening spends the bank: 62 metal banked at 1:00 against their 764. Our lab came at 0:51 against their 77 s, with
  no extractor before it.
- Metal piled up unspent from 5:00 (1,171 against their 217), with the store full from 6:00 to 16:00 and no energy
  building from 4:02 to 7:59.
- Our army was below every winner at 5-9 (432 against 772 at 5:00).
- From 10:00 the army stood in defend on an enemy estimate 1.3-1.5x the truth.

Checks:
- No attack-move (`fight_to` has no callers).
- `decide --check` matches.
- No frame over 33 ms. `perf_check` on gate18 fails on question growth (150.5 per unit against 109.4). The repeats are
  `path init@raid_paths.miss` 98% asked again, `Map_findClosestBuildSite` 520/1840, `Map_isPossibleToBuildAt` 516/897,
  `getReloadFrame@w.micro` 606/788 and `reclaim.weigh` 323/326.
- 108 stale plans.
- gate18 is not the gate tape until perf_check passes on it.

- **Fix: the commander's job risk is set against what standing still risks** (`com_risk_rel`, econ.rs). At 7:41 the
  commander stood by (2968,1880). A Solar at home read `com_risk=199949 way=0.56`, so every job came out below zero and
  it stayed there idle while metal sat full. A job is now charged its risk less `stay`, the same risk for the same seconds
  where the commander is, so a job that takes it home is worth the safety it buys. Self-play self31 (gate18 tape,
  15 min) shows the mechanism acting: home jobs at `com_risk=-14719 stay=14719`, and far jobs still charged
  (`com_risk=300253 stay=85504`). perf_check gate16 PASS, tests 23/23.
- **Parity experiments, reverted:**
  - Chaining each builder's queued orders and plan jobs into the economy forecast made sim_check worse: gate18 went
    from metal 119 / energy 309 to 130 / 410, and gate17 from 234 / 412 to 246 / 439. Plans are dropped (108 stale), and
    two builders' plans named the same extractors.
- **Found, not yet fixed: the energy price flips between the floor and ~3-4 within half a second** (gate18 f=14791
  `pE=3.439`, f=14806 `pE=0.017`).
  - The price reads a forecast of the orders already given. Once those jobs end nothing draws, so energy never binds
    later.
  - At f=12600 that forecast gave `in30 e=1129 missE=0.0`; the store was at 0.1 by f=13050.
  - Every builder picked at the floor and started together.

## 2026-12-05: gate17 WIN at 23:20 (1 of 10); raid paths and the scout's look bounded by what changed

**gate17 (02c3587, real game, spectator `docs/spectator/gate17.md`): WIN at 23:20**, their commander killed in their base
(6324,1316). Below the same-map 1v1 winners on both from 6:00 (metal income 27.7 vs 34.1, army 648 vs 942), at their
median at 9-10, above it on metal, energy, extractors and army from 11:00. Lab at 0:50 (winners 70-82 s), first armed
unit ordered at 74 s. Killed 21,256 / lost 36,935: the win was the commander kill, not the trades. Largest gaps to the
winners: metal bank empty at 1:00-2:00 (60/13 vs 764/190), no extractor before the lab (0 vs 3), army at 4-5 (237/378
vs 547/772). No attack-move (`fight_to` no callers; `fight` in `[ANV-ARMY]` is `t_fight=`).

Querytardation: `decide --check gate17` matches (13,042 lines). **perf_check gate17 FAILS: 56 frames over 33 ms, worst
195 ms at 19:00**:
- `raid_paths.miss`: every move of their base (their labs' centroid, 1-3 a minute) cleared the raid paths and every
  tower job walked 65-89 again from their base. Now one trunk walk from the new base, each kept path continued from
  where the trunk meets it (a shortest walk's tail is the shortest from its start); a building near a path cuts it
  only from the first step near it, and the rest is walked from there.
- `army.scout` (44-48 ms at 21-23): every member searched their box's grid against every look; with their base found
  the look depends only on the sight, now worked out once per sight.
The gate17 tape can't time the new walks (asked from new points, they replay empty): the next real game records
gate18 and the perf gate moves to it. In self-play the paths are the world model's straight lines (pathing
unmodelled), so it can't judge them either. Parity: sim_check gate17 metal |err| 234, energy 412 (the opening's first
30 s spent too slowly in the model; from 9:00 under the truth by 330-760, growing with the economy): next.

## 2026-12-05: the plan's lab makes the army when the real one does; a plan 0.7 s off its forecast is kept

Querytardation: fewer re-plans (self30: the commander's f=1 plan ran to 3:39, where self29 threw it away at 18 s);
perf_check gate16 PASS (slowest frame 33 ms, no growth). Parity: sim_check gate16 metal |err| 69, energy 142
(unchanged). No attack-move: `fight_to` has no callers.

- **The plan's lab** (`sim::Crew`) made a constructor while any job waited, all game; the real lab picks Fleas once a
  raid is forecast (self27 2:03, raid=7402). Now the plan asks the lab's own pick (`Brain::lab_picks`, split out of
  `factories`) and turns to the army at `Crew::turn`: the forecast raid's arrival or the lab's start plus the
  enemy's first unit and walk (`[ANV-ORDER] ... sim h= army_from=<raid>/<after>`).
- **Plans thrown away 0.7 s off their forecast.** `follow_plan`'s span (store difference / net flow) was cut to whole
  seconds, so a store under one step off read as news: self29 f=541 `e=1060 where it foresaw (0, 1) e=1100 at 18 s`
  threw away `energy x3 > extractor > lab (53 s)`, and the re-plan walked the commander to six far extractors, lab at
  3:29. The span now rounds up to forecast steps, and a store moving toward the forecast's within one step is on it.
- Self-play (runs/sim/self30, gate16 tape, 12 min) against the same-map 1v1 winners (Comet Catcher Remake 1.8):
  lab 50 s (winners 70/77/82; self29 202), first armed 74 s (85/96/110), 4:00 metal income 22.7 (13.5/15.8/18.1),
  5:00 army 615 (468/772/815). Largest gaps now: 2:00 metal bank 0 (winners 190, spending ahead of income) and 4:00
  energy income 291 (winners 150, too many Solars).

## 2026-12-05: two faults in the plans' economy: planned upkeep paid from nothing, a walk skipped to the horizon

Querytardation: unchanged (no new question; the plans ran fewer dead runs). Parity: sim_check gate16 metal |err| 68 ->
69, energy 142 -> 142 (the logged states rarely hold a planned extractor finishing). No attack-move: `fight_to` has no
callers.

- **Planned upkeep** (sim.rs). A finished job's yield went into the income whole, an extractor's -3 included, and its
  metal came whatever the energy. The live state keeps upkeep apart (`eco_read`: `e_upkeep`, `m_upkept`, Recoil
  `CUnit::SlowUpdate`). In the plans, extractors made metal with the store at 0: gate16 f=391, the lab-first plan's
  energy was empty from 30 s on (`978,503,185,0,...`) and every Solar first scored lower. Now a negative yield is
  upkeep and its metal is paid only with it.
- **The steady jump** (sim.rs). With nothing running, `live.iter().all(paces <= 0)` held for an empty set, and with
  both stores full the run jumped to the horizon past the first job's start. Every plan whose first job lay a walk away
  finished nothing (gate16 f=1: `mex@1256,3704:got=0[... -,-,-...]`): the extractor first never competed, and the lab
  first won by default (gate16: the Vehicle Plant at 0:33 with no extractor). The jump now stops before the next start,
  as its sibling did.
- **Spill charged** (econ.rs). A plan pays for the metal and energy its run throws away (`spill=` in `[ANV-ORDER] sim`).
- **Self-play, 12 min, against the 3 same-map winners** (lab 77 s after 3 extractors, 3:00 e_inc 150, 5:00 m_inc
  22.7, army 772):
  - self24 (before): lab 153 s, 5 extractors first, 3:00 e_inc 90, 5:00 m_inc 22.7, army 361.
  - self25 (upkeep only): lab 16 s, 3:00 e_inc 144, 5:00 m_inc 31.8, army 777.
  - self27 (all three): lab 123 s after 5 extractors, 3:00 e_inc 50, 5:00 m_inc 13.5, army 279, the metal store full
    0:40-12:00.
- **The next fault, exposed by the jump fix:** the plan's crew assumes the lab makes a constructor for every job left
  waiting (`b44`, x=54k). The lab itself made 4 Fleas, then a Construction Bot at v=0.26 against fighters at 11-240
  (f=3705: `armck=7.141` < `armflea 15.6`, raid=7402). The two disagree on a constructor's worth. The winners make 2-3
  constructors, then Ticks. One of the two models is wrong; that is the next change.

## 2026-12-05: engine events read from the source: a salvo tells the shot; the converter level read once

- **The fire event**: Recoil raises `EVENT_WEAPON_FIRED` for every salvo of a unit running an attack order
  (CommandAI.cpp:1765-1808), not only for manual fire as SCRIPT_SIGHT said. The tape now keeps the unit's id (gate16's 1,967
  `E 19` lines had none), `Game::weapon_fired` keeps the shot, and `unit_last_shot` asks no reload of a unit told
  (`fire_told`, let go at our next order of it). The world model raises it by the same rule. Self-play self24 (12 min, gate16's
  facts): `ReloadFrame@w.micro` 7 of 26 asked again.
- **The converter level** (`mmLevel`) is read once: for an AI team only a human's message changes it
  (`game_energy_conversion.lua`:432-443); it was 225 of 225 again a minute (gate16 17:00).
- **The enemy's sight events** are taped with the unit's id, so a replay can judge keeping the enemy lists between them
  (59-60 of 120 again a minute at 17:00).
- **Income between team updates**: gate16 17:00's metal income changed 5 times, each by one extractor (1.1475). The 205 of
  210 repeats are a fact read at its cadence; reclaim, conversion and wind tell no event, so it stays read each update.
  `TEAM_UPDATE` stays 15, as measured (Recoil's source reads 30; kept for 30 the replay left the game at 1:00).
- **Kept place of seen enemy buildings** (`Enemy.exact`, per `CUnit::GetErrorVector`): tried, 0 change in
  `Unit_getPos@w.refresh` at 17:00, reverted. The 1,089 repeats are our own mobile units standing (pushable, no event).
- Querytardation: `decide --check` gate16 matches (16,491 lines). perf_check gate16 still FAILs at minute 17 (95.5 vs 94.5
  questions a unit, 135 units): the battle's reload reads, which the fire event removes only on a tape that carries it.
  Parity (sim_check gate16): unchanged. Attack-move: none (`fight_to` has no callers).

## 2026-12-05: gate16 (real game, 8893fa0): LOSS at 30:29; the new gate tape

Comet Catcher Remake 1.8, Armada vs BARb hard Cortex, spectator note docs/spectator/gate16.md. Below the 3 same-map 1v1
winners on both economy and army from 4:00 (gate15: 6:00): metal income 13.5 vs 15.8, energy income 78 vs 150, army 366 vs
547. Base gone at 18:00. Streak toward 10 wins: 0.

- **Opening**: Vehicle Plant at 0:33 before any extractor; energy bank at 0 from 0:40 to 4:00 with 405-978 metal unspent
  (vs_winners' top gap: unspent metal at 2:00, 405 vs 190). The commander's plan foresaw energy empty at 168 s yet priced
  it `pE=0.017`; the Constructor Vehicle priced the same shortage ~2: two counts of one fact.
- **Army**: 5:00-9:00 attacked (6626,2828), 2,150 from their real start (6899,684), into towers; `their_home` read as our
  own base 18:00-29:00 (as gate15). 14:40-17:00 split into ~12 groups, 23-25 mode switches a minute, half moving.
- **No attack-move**: no FIGHT order sent (`fight_to` has no caller); army orders are attack, defend, intercept, retreat,
  raid moves.
- **Querytardation**: frames all under 33 ms (worst 31 at 3:00; gate15: 20 over). `decide --check` matches the game
  (16,435 lines), so **gate16 is the gate tape** (CLAUDE.md's perf_check command points at it). perf_check gate16 fails one
  test: questions a unit at 17:00 97.3 against the first half's 96.6 (a fight minute, 135 units; asked again passes, 29.9
  of 33.5). Repeats left: economy at each pick, a rejoin resent every look at 22-24, a negative-value radar re-taken ~40
  times at 17-18.
- **Parity** (sim_check gate16, 360 states, 30 s): metal |err| 68 (bias +18), energy 142 (bias -11); 12-15 the model's
  flows hold 60-70% of the engine's draw.

## 2026-12-05: perf_check PASSES again; plans kept on a forecast the economy follows; a waited order read by its length

- **The forecast jumps moving stores.** The 19:00 frame (46 ms, gate14 replayed f=33662) was one plan search of 236
  forecasts and 201,923 one-second steps, 0.11 us each: the count, not the step. The jump covered only stores that
  stood still; a store moving by the same amount repeats the step too while its input covers every job and the upkeep,
  so it now jumps to its next event (no longer covering them, its cap, the converters' level). 25,186 steps, 29 ms;
  sim_check gate14 unchanged (metal 89, energy 124), 23 lib tests pass.
- **Querytardation: a waited order read whole at every frame.** gate14 replayed 30:00: the commander's 31-order queue
  was read whole (62 questions) at every frame for 330 frames, waiting on a build (`Unit_CurrentCommand_getId@update`
  9,024 of 9,024 the same). The arrival is the one queue change no event tells, and it moves the length, so the length
  is asked and the queue read only when it moved (`Game::orders_last`). Minute 30: questions a unit 212.8 -> under
  129.6, asked again 208 -> under 48.9.
- **Plans held on the economy** (econ.rs `follow_plan`): the forecast's stores are held within storage before they are
  classed, the seconds a store stands off use the engine's usage, and a store is wasting only when the step's net flow
  no longer fits its room (`<`, was `<=`: a full store spending its income read as wasting). gate14 replayed: economy
  re-plans 18 -> 7; the 4 left (18:00-18:30) are a true miss, the forecast spending metal the energy stall withholds.
- `perf_check runs/gate14/g00:0 --to 31:00`: **PASS** (slowest frame 31 ms at 5:00).
- The gate14 replay leaves the recorded game at f=1 (it opened extractor first; the Brain now opens lab first), so its
  order waits never end and the queue reads at minutes 0-18 (342-1,857 a minute) are the replay's, not a game's. A new
  gate tape (gate16) is recorded by the next real game.

## 2026-12-05: the forecast steps builders oldest first, as the engine does

Read against the engine: `CUnit::AddBuildPower` (Unit.cpp:1991-2030) takes a builder's whole step or none, and
`CUnitHandler::UpdateUnits` walks `activeUnits` in creation order (UnitHandler.cpp:207, 308, 442). sim.rs shared a
shortage out as one pace for every job; now each flow carries its builder's `born` frame (`Flow::rank`, logged as the
11th field of `[ANV-SIM] flows=`, read back by `sim_check`) and the oldest builder's job runs first. The world model
(play.rs) already did this. Test `a_shortage_stops_the_youngest_builder_not_every_job`; the lib tests compile again
(the `gaps` field had broken them, 4c64f5b): 23 pass.

- sim_check gate14 (375 states, 30 s ahead): metal |err| 84 -> 89, energy 120 -> 124. The totals barely move, as
  expected (the same draw, given to different jobs); the error is elsewhere (energy bias +55..62).
- sim age1 (12 min, gate14 tape, the same states with and without the age): metal 124 -> 125, energy 244 -> 262.
- What it changes is which job finishes first in a stall, which the plan search reads.
- `sim_parts.py` was stale twice: its pattern predated `upkept=` ("no [ANV-SIM] state at a captured frame" on every
  game since), and it set `make=` (the extractors' metal in full) against the engine's income after a stall. With the
  step's own cut (`upkept` x (1 - pace_e)), gate14's 381 states: metal income median error 0.00/s, energy income
  +0.08/s, energy draw against the engine's pull bias +3.1/s of 191. The misses are one-second reclaim spikes (11:15:
  66 between 29.5s), not modelled. The forecast's parts match the engine at its first second; sim_check's 30 s energy
  bias (+55..62) is what the state does not hold (jobs begun after it, losses), not a rule.

## 2026-12-04: one count for every price (the engine's build step); plans that hold

**What was wrong, read from the code** (owner: "you have a complete access to the entire codebase and keep guessing").
Seven hand formulas each guessed energy's shortage from today's flows. The engine has one rule: a build step is taken only
when the team holds both resources for it (Recoil `CUnit::AddBuildPower`, Unit.cpp ~2008-2030; `CTeam::UseResources`,
Team.cpp:148), so the pace is `min(metal held / wanted, energy held / wanted)`. The economy model (`sim.rs`) already ran
that rule; now it also records, each second, what the binding input lacked (`e_gap`, `m_gap`) and the metal the store
threw away (`m_spill`). Every price and shortage reads that one forecast (`Eco::e_short`, `Eco::cost`, the lab's
`gap_e_with`), made once a frame (`Brain::eco`). Job costs (energy, converter, nano, radar, lab) are the metal at pM less
what would spill, plus the energy at pE, in place of a fixed metal-equivalent rate.

**Plans that hold** (gate15 replayed to 22:00, `decide`):
- An energy copy (`e+N`, the same job again) was read through the walk table's diagonal, which is never filled. Every
  copy was planned at (0,0) with a path asked to the map's corner, and the plan was let go as "can't be built". Now it
  stands where the one before it stood, with no walk, as the search priced it, and when issued it takes the site the
  engine gives near there.
- A building lost sends its nearest builder to weigh it again only when it can get the ground back before a fighter of
  theirs reaches it.
- Plans let go: 197 -> 107. Jobs followed as planned: 181 -> 277.
- A waiting builder is no longer weighed again for another builder's new claim (gate14: claim-only re-weighings
  107 -> 64). `[ANV-PLAN] ... weighed again: <what moved>` logs the reason for each.

**Against the same-map winners** (Comet Catcher, in memory, our Brain both sides, gate14 tape, 12 minutes):
- extractors 2/4/7/7/10/14/18/23/33/35/36/36 (winners 2.6/3.2/5.8/8.6/11.4/14.4/17.1/20.0/22.3/24.3/26.9/28.1);
- army 21/183/291/636/852/1371/1620 to 7:00 (winners 8/107/338/602/850/1123/1583);
- bind2 (cost only) and bind3 (with the plan fixes) are the same to 7:00. In bind3 the army attacked at 8:00 and traded
  about even (killed 3,650, lost 3,794 by 12:00), army 3,217 at 12:00 against the winners' 5,464;
- energy is behind the winners every minute (835 against 1,245 at 12:00), and metal was wasted at 9-10 min.

**Frames:** perf_check on gate14 PASSES: slowest frame 30 ms at 1:00 with the machine 16% busy. The earlier 35-40 ms at
19:00 was measured with 43% CPU load from elsewhere; the same frame reads 26-31 ms in `decide`.
- gate15 FAILS:
  57-61 ms in the raid minutes 19:00-22:00, and the code before this change fails it too (57 ms).
- Next: a constructor's spot values are kept for one slow update (`Forget::Update`) and valued again every 16 frames
  when nothing they read changed; they should follow the events that change them.

## 2026-12-04: energy priced only where it binds; the world model's frame order; towers count the lab's coming fighters

- **The principle (owner: "deriving generic principles from basic math").** A resource is worth what one more of it
  buys, and nothing while the other input is what limits the jobs (a job draws metal and energy together, one share
  slows both). pE was positive whenever energy demand at full pace beat income, even with metal the scarcer input.
  Sim ord1: metal 0, energy full (1342-1650) 2:30-6:30; at 1:35 pE=2.14 put the second constructor on a Geothermal
  (475 s alone) beside three extractors, 3 extractors held 2:00-7:00. Now `dem_e_run` = upkeep + build draw x
  `m_cover`, the mirror of pM's `e_cover` (econ.rs).
- **The world model's frame order** now matches the engine (tape `F f` / `E 3 f` / events): the update, then the sim,
  then its events; orders applied at the sim after the update that gave them (examples/play.rs, play.rs). ord1: no
  unanswered questions, no misses.
- **Towers count the fighters our lab makes before the raid has killed** (`lab=` in the tower note, tower.rs): sim
  cvseq21 f=2266, `tower:armllt v=6745 have=0` against an extractor's 2291. Without it, pe2: 22 towers, extractors
  4/5/6 at 3-5 min; with it, pe1: 13 towers.
- **Result in memory, against the Comet Catcher 1v1 winners** (pe1, 10 min): extractors 2/4/6/7/10/12/14/15/18/22
  (winners 2.6/3.2/5.8/8.6/11.4/14.4/17.1/20.0/22.3/24.3); army 183/637/1156/1642 at 3-6 min (winners 338/602/850/1123).
- **Still open: the plan is a forecast nobody keeps.** The order search scored the Geothermal plan on 12 constructors
  from the lab (`b12`); the lab, deciding alone, made Pawns. Next: the lab's choice weighed through the committed
  plan's own run, and a replan only when the plan's forecast breaks.
- gate14 can no longer judge the code: the replay leaves it at 0:30 (an unanswered site question), and the frame it
  then times (44 ms at 1:00) is a guess. A new gate tape is recorded (gate15).

## 2026-12-04: a corpse answers as it stood (the model's 12-minute freeze); constructors valued as a schedule

- **The freeze (world-model parity).** Played 20 minutes in memory (sim cvseq20), our side stopped building at 8:00:
  metal full at 1600, waste climbing to 11,950, metal income 17.8/s to the end. Every job read `tw=1 won=0.00`, as if
  under an enemy tower: our base, (536,4536), (6312,520). The cause was our Flea #1238, killed scouting their base
  (f=10125). The model answered the AI's question about it as about a deleted unit, position (0,0). The engine still
  holds a killed unit until its death script ends, and the AI's update comes before the frame's events (the tape:
  `F f`, `E 3 f`, then `E 9`/`E 10`). So their Guard's `hit_reach` became 7428 and covered the map. Now the model
  answers a corpse as it stood (`play.rs` `unit_answer`), and `[ANV-HEARD] tower` logs any hit from past a tower's range.
  Sim cvseq21 on gate14's tape: extractors 7 at 8:00, 14 at 10:00, 46 at 20:00 (the Comet Catcher 1v1 winners: 20.0,
  24.3, 31.6); metal income 107.6/s at 20:00.
- **A constructor is valued as a schedule.** Valued by its first job only, the lab made one Construction Bot at 0:42
  and Peewees after (sim dying1: `armck=8.2` against `armpw=31`, metal 9/s at 3-6 min). Now each job carries its value,
  the value lost per second of wait and how long it holds its builder. The jobs go to whichever builder is free first.
  The constructor's worth is the schedule with it less the one without. Its inputs are logged on the lab line
  (`[best= jobs= frees= ...]`).
- **A second lab's expansion credit counts our own crew.** In sim cvseq the commander put up a Hovercraft Platform at
  1:50 for `x=187589` of `got=286574`: every open spot credited from the lab's constructors, as if no constructor of
  ours would ever take it. Now each spot counts only from when our constructors, and those our labs make, would get
  there (`crew_done`): `x=7371`, one lab to 5:00.
- **Still behind the winners early:** extractors 3/5/6/6 at 3-6 min (winners 5.8/8.6/11.4/14.4), army 237-819 at 3-6
  min (winners 338-1123). The next thing to work on.
- perf_check on gate14 to 31:00: PASS, slowest frame 27 ms. Tests 22/22.

## 2026-12-04: a killed enemy is no longer taken back from the engine's list (gate14's army flip)

- **The cause of the army's flip.** gate14 6:30-12:36 had 44 target switches in 50 attack orders. The army alternated
  between their commander and (2432,3744): the extractor #28556 their Rezzer raised from our own wreck, killed by our
  Pawns at f=12134. The deep capture shows nothing at that spot from f=12134 to 28976.
  - The engine still listed it at f=12135. A killed unit stays in the engine's lists until its death script ends.
  - `World::refresh` took it back as a new enemy and, never listed again, remembered it there for good. It was
    "taken in 2 s" at every look and never died.
  - Over the game: 61 such re-adds of 13 ids, 1 to 37+ frames after their destroyed events.
- **Fix** (`World::dying`): an id told dead is skipped while the engine keeps listing it. The first list without it
  frees the id. One id is one unit at a time, so this asks the engine nothing new.
- **The world model** (`play.rs`) now lists a corpse to the next frame, the least the tape shows. The length of each
  unit's death script stays unmodelled (README, SCRIPT_SIGHT.md).
- **Feedback.**
  - Replayed on gate14: the attack goes to their commander or defends, never to the corpse.
  - perf_check PASS, slowest frame 29 ms (was 33 ms: the corpse had been weighed at every look).
  - In memory on gate14's tape, 20 minutes, both teams: no unanswered question. The attack's targets stay within 300 of
    each other at their base.
- The attack line now names its target by def and id (`[armmex#28556 com=0 ...]`).

## 2026-12-04: frames under 33 ms on gate14 to 31:00 (perf_check PASS)

- **The gate is now gate14** (`perf_check runs/gate14/g00:0 --to 31:00`). It was FAIL: frames of 40 ms at 1:00, 17:00
  and 19:00, and the reclaim frame at 21:00 was 29 ms replayed and 68 ms live. Now PASS, slowest 33 ms. The replay
  parts at the same line as before (875, the f=316 idle fix).
- **Querytardation, the waiting builders:** a helper, or a builder whose last weighing found nothing, was weighed again
  every slow update. At minute 22, 120 weighings ran and 118 of them had unchanged inputs. Now each weighing keeps its
  key, `PickKey`: the wrecks, the base (a building or a non-fighter made, finished or lost, `base_gen`), the enemies
  known (`enemy_gen`), the claims and the economy's class. The same key ends the search as `unchanged`.
- **Reclaim:** a wreck that can't beat the best without its walk risk is out before the risk is priced. One frame at
  21:00 had made 525 `com_risk` calls (18 of its 29 ms); now 12 ms.
- **The economy model:**
  - Pace is clamped to [0, 1]. At gate14 f=1, a negative energy income ran jobs backward.
  - The running set is rebuilt only when a flow starts or finishes.
  - A step that repeats the one before (stores unmoved, no event) is jumped to the next event. At f=30166, 211k steps
    fell to 116k. Over 31:00 every pick is the same; 24 plan lines differ only in energy copies at an identical score.
- **The plan search:** a job's flow is made once a search per (job, job before), not again in each of 152 plans.
  Its paths are moved, not copied.
- **perf_check:** a freeze is read from the ended searches too. A commander that weighed twice in minute 26 and kept
  helping no longer reads as frozen. A failing frame now shows its ten heaviest parts.

## 2026-12-04: gate13; an energy copy where the energy runs out

- **gate13** (real, spectator `docs/spectator/gate13.md`): loss at 26:18, below the same-map winners on both from 3:00.
  The replay matches the game at all 12,849 lines; gate13 is the gate tape for the code it ran.
  - The plan was carried out as weighed: 5 Solars (0:12-0:54), then the Bot Lab, standing at 2:21.
  - The weighed plan was the fault. 775 of the 1,000 start metal went on Solars, metal income was 2.0 to 3:00 and no
    extractor stood until 8:22 (the winners: 3 extractors and 2 energy buildings, the lab at 77 s).
- **The cause:** the search only weighs a copy beside its energy job. The extractor-first and lab-first orders held
  their one Solar 25th, so each copy went 26th, bought nothing, and both scored `e+0`.
- **The fix:** the economy run returns the second energy first fell short (`sim::Out::short_at`). The climb also tries
  a copy before the first job done after it.
  - The search now leads with an extractor, the lab, 4 Solars, then extractors (`e+14 got=252140`, against 169,785 for
    the Solar first).
- **In memory** (gate13's tape, `--teams 1`, solo13) against the 3 same-map winners' medians:

  | min | metal income | winners | army | winners |
  |---|---|---|---|---|
  | 1:00 | 4.3 | 8.9 | 63 | 0 |
  | 2:00 | 8.9 | 8.9 | 117 | 155 |
  | 3:00 | 18.1 | 13.5 | 333 | 341 |
  | 4:00 | 20.4 | 15.8 | 603 | 547 |
  | 5:00 | 27.2 | 22.7 | 765 | 772 |

- **Cost:** the opening search ran 152 economy runs, a 101 ms first frame in memory (72 ms before). These are new runs,
  not repeats. The next gate tape measures them in the engine.
- **gate14 (loss at 31:44): the late idle erased the next job.** The builder now goes on as its building stands. The
  engine's idle for the finished order comes a command update later, while the next build is still on its way.
  - `on_idle` took that idle as the end of the new job and cleared it. The Bot Lab was ordered at f=301 and f=901 and
    erased both times, a Solar at 1606 and an extractor at 2236. The lab stood at 3:04 against the winners' 77 s.
  - Now an idle while a build is on its way (`Game::build_on_way`) leaves the job.
  - The world model had neither: a finished build order ended at once, and orders landed in the frame given. Now the
    order ends at the builder's slow update and the brain's orders land a frame later.
  - In memory on gate14's tape: the lab stands at 23 s. Metal income at 1:00/2:00 is 4.3/8.9 against the winners'
    8.9/8.9; army 63/171 against 0/155.
  - gate14 on the code it ran: metal income 6.6/11.2/13.5/14.6/15.8 at 1-5 min against the winners'
    8.9/8.9/13.5/15.8/22.7, against gate13's 2/2/2/3/3. Replay parity held at all 17,408 lines. perf_check FAILs:
    66 ms at f=1 (the plan search with its energy copies), and 66 ms at 21:00 (the commander's reclaim search over 59
    wrecks).
- **The builder goes on when its building stands.** The engine ends a build order at the builder's next command
  update and only then calls it idle, which our slow update met one look later.
  - gate13: each Solar stood at f=381, 696, 1011, 1326 and 1641; the commander was idle at +10 frames and given its
    next job at +25, every time.
  - Now `on_finished` frees the builder whose building it was, and the next update picks it (at most 15 frames).
  - The world model already freed it at the finish. In memory it fires finishes on update frames only, a granularity
    the engine doesn't have.
- **Still open:**
  - A second lab on 2.0 metal income: the Hovercraft Platform at 3:12 (`made=75084`); in gate12, the Vehicle Plant at 2:03.
  - The world model's Solar build time (8-9 s against the engine's 10.5 s).
  - The world model's stale replans at f=271 and f=541 that the engine did not have.

## 2026-12-04: the plan carried out is the plan weighed (energy copies)

- **The bug:** the plan search weighs an energy building again as a copy (`e+N`), under the same job index. Building
  the plan, the rest of the order dropped every index equal to the lead's, so all the copies went with the lead.
  - gate12 f=1: the search weighed 5 Solars then the Bot Lab; the game built 1 Solar then the lab.
  - The lab stood at 0:31 on one Solar's energy, with metal income 3.1 at 1:00 against the winners' 8.9.
- **The fix:** only the lead leaves the order. A copy whose kept site its original took goes up beside it
  (`follow_plan`'s `stand`), as the search priced it.
- **In memory** (gate12's tape, `--teams 1`, solo12 -> solo12b), against the 3 same-map winners' medians:

  | min | metal income | winners | army | winners |
  |---|---|---|---|---|
  | 2:00 | 7.7 -> 11.2 | 8.9 | 54 -> 162 | 155 |
  | 3:00 | 11.2 -> 13.5 | 13.5 | 216 -> 345 | 341 |
  | 4:00 | 13.5 -> 18.1 | 15.8 | 432 -> 615 | 547 |
  | 5:00 | 22.7 -> 27.2 | 22.7 | 594 -> 831 | 772 |

  At 1:00 it is still 4.5 against 8.9.
- **The world model against the engine:** the first Solar's site is (1384,3768) in memory and (1384,3624) in the
  game. The model's site rule differs from the engine's at f=1.
- **Next:** the replay of gate12 parts at f=1 now, so gate13 (one real game with a spectator) records the next gate tape.

## 2026-12-04: gate12, the new gate tape; site searches past the map

gate12 (Armada against BARb hard Cortex, Comet Catcher Remake 1.8; spectator note `docs/spectator/gate12.md`):
- **Result:** LOSS at 26:53, below the 3 players who won 1v1 here on both metal income and army from 3:00
  (11.2 vs 13.5 metal income).
- **It is the gate tape now.** `decide --check` matches the game at all 32,240 lines, and the gate is
  `perf_check runs/gate12/g00:0 --to 26:00`.
- **The gate on gate12:**
  - Both growth checks pass: questions a unit peak at 116.5 against a cap of 180.3, and repeats at 30.8 against 82.6.
  - The worst frames still fail: 20 frames over 33 ms, the worst 51 ms.
- **Site searches past the map:** a site search whose radius reaches the map's farthest corner is now kept as the
  answer at any radius. Each pick's growing walk had made a new radius, and a map-wide search again for the none it
  had (Geothermal at r=47,835 then 49,784, 14.5 ms each).
  - Frames over 33 ms: 20 -> 14, the worst 51 -> 48 ms. The replay still matches the game; the engine is asked as before.
  - What remains are the side searches of `site_in` (8 a def where the first site lands on our own ground, each new).
- **Gaps against the winners (spectator, check_game, vs_winners):**
  - The opening: the Bot Lab at 0:31 against the winners' first lab at about 77 s, after 3 extractors and 2 energy
    buildings. Then a second lab at 2:03 with metal income at 6.6; that pick valued the nearest extractor
    `v=-29753 risk=36900`. The metal store sat at 0 from 2:00 to 5:00.
  - The army never committed. Two 40-unit attacks were called off within 2-11 s (12:43, 15:20), and 393 mode changes
    followed. It was on `defend` at every check from minutes 8-14 and 16-26. It never uses attack-move.
  - Extractors fell from 21 to 6 at 19:00-23:00 with no rescues.

## 2026-12-04: querytardation on gate11: wrecks, teams, most health, idle menders, the order watch

`decide --check` and `perf_check` on gate11 to 25:00. Each fix names what changed, from the `[ANV-ASK-AGAIN]` lines:
- **Wrecks:** a kept feature missing from a `getFeaturesIn` answer is no longer let go. The engine's sight is a grid
  shaded by the ground, so wrecks went in and out of the answer and were read anew on each return: at 23:00,
  `Feature_getDef@reclaim_best` 527 of 574 the answer it had, one wreck 16 times; now 13 of 60. A reused id is told
  by more share or another place. The 512-elmo filing (`FEAT_CELL`) went with it.
- **Teams:** `unit_team` keeps -1 too, and a unit's creation lets it go. At 23:00, `Unit_getTeam@w.refresh` was 853
  of 858.
- **Most health:** let go only for the attacker, which alone gains experience (Recoil `CUnit::DoDamage`): 222 of 302
  -> out of the list.
- **Idle builders mend nothing** (Recoil `CBuilderCAI::SlowUpdate` -> `MobileAutoGenerateTarget`, attack orders only).
  The old claim that they repair in build range kept every hurt unit near one asked at each update: 957 of 1,397 at
  17:00 -> out of the list. A builder's queue is read only for a hurt unit within its reach.
- **The order watch** (`Brain::order_watch`):
  - Reads a build's queue once past the slowest arrival, then at every update only after a resend: 2,226 of 2,355 at 18:00.
  - My first cut of this measured the delay at the read's age, which ratcheted the slowest order from 55 to 261 frames
    by 23:00. Now an order is timed only when its arrival is known to the update.
  - A lost order's late watch ends once a later order to the same unit arrives: up to 7 had been read at every update,
    the oldest for 3,358 frames.
- **Fight spacing:** a group's spacing is `max(2r, blast+r)` for our armed defs, and splash reads it (gate11
  13:00-15:00).
- **Result:**
  - Frames over 33 ms at 25:00: 9 -> 7, worst 47 -> 42 ms.
  - Questions a unit: 163 -> 101 against a cap of 94.
  - Repeats a unit: 92 -> 30 against 27.
  - The gate still FAILS. gate11's replay parts from the game at f=0 (the `[ANV-RAID] ready=` change of 456786e),
    so its tape answers queues for orders the replay never sent: `never held` at 61 frames against a slowest of 55 in
    the game. It can't judge this code, so the next step is a new gate tape (gate12), one real game with a spectator.

## 2026-12-04: the gate on gate11: plan firsts, the replay's engine charge, menders

`perf_check runs/gate11/g00:0 --to 25:00` failed at first: 31 frames over 33 ms, the worst 157 ms at 1:00 and
248 ms at 17:00, and the questions a unit rose from 16:00. Three fixes, all checked in memory:
- **Plan firsts:** the plan pass played every job first. Now it plays the best job of each building first.
  - At 1:00, 484 economy runs (19 of 38 jobs extractors, a 157 ms frame) fell to 94 runs and 26 ms.
  - The opening in memory is unchanged (op02 against op01): metal income 8.9/13.5/18.1/18.1 at 2:00-5:00.
- **The replay's charge:** each replayed call was charged the live update's mean, so one slow live call made
  every replayed call slow.
  - At f=30587 the live update had one 13.4 ms map-wide Geothermal search. Charged to 16 replayed searches of
    radius 130, it made a 248 ms frame the game never had (live worst that minute: 49 ms).
  - Calls past the live update's count are now charged the game's mean for their callback.
- **Menders:** a hurt unit's health was asked at every read whenever any builder stood in reach, busy or not.
  - Now only a builder that repairs it, guards, or is idle counts as a mender (Recoil `CBuilderCAI`); a lab
    mends nothing.
  - At 18:00, `Unit_getHealth@w.refresh` was 2,931 of 4,008 asked again for the answer it had; it is now out of
    the top 8.
- **Result:** 7 frames over 33 ms (the worst 42 ms) and 31,055 questions at 18:00 (was 34,636). The gate still
  FAILS on questions a unit from 16:00.
  - Most of them are the queue reads of build orders in flight: 3,195 at 18:00 with 40 constructors.
  - No event tells when an order arrives, and arrivals measured 1-55 frames, so no read can be skipped. Tried:
    skipping reads before the fastest arrival. The fastest is 1 frame, so it saved nothing; reverted.

## 2026-12-04: gate11 (new gate tape), lost at 25:20; the raid clock before the first plan

- **Result:** a loss at 25:20, the first game of bccca9f (Wind Turbine blocked) and 63a8659 (their base).
  - Below the 1v1 winners on Comet Catcher on both economy and army from 3:00 (gate10: 5:00).
  - The spectator note is [docs/spectator/gate11.md](docs/spectator/gate11.md).
- **Checks of the two fixes:**
  - No Wind Turbine was ever an option or an order: 0 never-held orders (gate10: 5).
  - `their_home` was 612 from their start from 5:30 to the end. Before that it was 2,592 off, and 5,222 off at
    2:30-5:30, after a look ruled out the box centre.
- **Found: the opening's raid clock was its own echo.**
  - With no plan yet, the physical floor (0:25) stood for their first fighter. The first plan then read every
    extractor as raided and put the lab first (0:31). That lab became their clock.
  - `raid_check gate11`: their first fighter was forecast at the middle by 0:50; in truth it came at 1:30.
  - We held 3 extractors from 2:00 to 4:00 against the winners' 3/5/7. The builders made a tower, Solars and a radar
    instead.
- **Fix:** no raid is counted before our first plan. The lab that plan puts up is the clock (see
  [raid-model](docs/wiki/raid-model.md#the-clock-of-their-first-fighter)).
  - In memory from gate11's tape (op00 the old clock, op01 this one), metal income at 2:00/3:00/4:00 went from
    4.3/11.2/13.5 to 8.9/13.5/18.1, against the winners' 8.9/13.5/15.8. Army at 3:00 went from 183 to 237 (winners
    341).
  - The lab still comes first (0:25): the plan's economy run gains build power from the lab's constructors. Left
    as it is, since the curves meet the winners'.
- **gate11 is the gate tape** (it carries the `unitdef_blocked_*` answers gate10 lacked): `perf_check runs/gate11/g00:0`.
- **Still open from gate11:**
  - The army sat at `attack=0` with 1.6-3.1x the enemy's strength from 13:00, and judged itself even
    (`ours=13236 enemy=12976`).
  - No advanced lab in 25 minutes.
  - 17 frames over 33 ms, the worst 95 ms (a 45-job plan search after `a building lost on its ground`).

## 2026-12-04: gate10 (new gate tape), lost at 19:38; the Wind Turbine was blocked by the game

- **Result:** loss at 19:38 (4163e48). We were below the 1v1 winners on this map on both economy and army from 5:00
  (swing.py). Killed 4,019, lost 20,633. Spectator note: [docs/spectator/gate10.md](docs/spectator/gate10.md).
- **Gate tape:** gate10 replaces gate08 (`perf_check runs/gate10/g00:0 --to 25:00`). gate08's replay left the game at
  f=406, so it could no longer judge current code.
- **Found: the Wind Turbine was blocked by the game.** BAR's Build Blocking gadget blocks every wind def when the map's
  (windMin+windMax)/2 is under 5. Comet Catcher's is (1+4)/2 = 2.5. The gadget refuses the order without a word and
  publishes the block as the team rules param `unitdef_blocked_<def>`. We never read it, so in gate06-10 we gave 19
  turbine orders and none was held. Each was a builder's pick lost for ~100 frames, then a different pick. The 3
  winners on this map built 178 Solars and no turbine (`runs/replays.db`).
- **Fix:** `Defs::load` reads the param once for each buildable def and takes blocked defs off every option list
  (`[ANV-INIT] blocked by the game: armwin,corwin`). The in-memory world answers the param and refuses the order the
  same way. Before this, it let a blocked turbine be built, so the sims were wrong about the engine here.
  In memory, wb01 (gate10 tape, 12:00): 0 orders never held. SCRIPT_SIGHT.md and the engine-questions wiki are updated.
- **Found: their base read off outposts.** With no lab of theirs seen, the costliest building known in their box was
  taken for their base, even while their start was still open. A look was also counted as empty whatever it saw. So a
  tower line at (6832,2576) became their base from f=12600 to the end, 1,893 from their start (6899,684).
- **Fix:** an open start comes first, chosen by their buildings, and only a look that saw no lab rules a start out.
  Replayed on gate10: 220 off to 11:00, then 750 off. A whole-reach look geometry was also tried in the replay and
  reverted: fewer starts were ruled out, the outposts pulled the pick south, and it ended 1,300 off.
- **Still open from gate10:**
  - 55 extractors built, 15 standing.
  - The lab made one constructor and then Pawns.
  - No advanced lab.
  - Site cost reached 237 ms at 14:00.

## 2026-12-04: gate09, lost at 20:54; buildings left without a site

- **Result:** loss at 20:54 (611c7b7). We were below the 1v1 winners on this map on both economy and army from 4:00
  (gate08: from 3:00). We lost 19,119 metal and killed 935. Spectator: [docs/spectator/gate09.md](docs/spectator/gate09.md).
- **What acted:**
  - Their start: after the scout died, it read (7568,1536), 1,080 from BARb (gate08's guess was 5,200 off).
  - The opening: lab at 0:31 after one Solar (gate08: three Solars, lab at 0:53).
  - Attack-move was never used (`fight_to` has no caller).
- **Gaps against the 3 winners:**
  - Extractors: 6 against 10 at 5:00; 14-15 against 22-25 from 8:00 to 19:00.
  - Energy income under theirs every minute from 2:00 (212 against 510 at 9:00), stalled in minutes 11-20 with the
    metal store full from 8:00.
  - One constructor, then 11 Pawns: a second constructor read 1.2 against a Pawn's 91, which was almost all the
    forecast raid (`raid=6314` at f=1980).
- **The cause of the energy stall: no site.** `[ANV-PICK] nosite=` named the Wind Turbine and the Energy Converter in
  296 of 354 builder picks and the Solar in 228. In gate07, only sea buildings and geothermals went without a site.
  - Since 10acbd1, every metal spot, builder and lab site counts as ground, and a site that falls on one was searched
    again only from the four sides of each ground it overlaps.
  - In a base, those sides land on the next ground, so the search came back empty.
- **The fix:** the last stage walks the map's grid at the building's width plus spacing, ring by ring outward from
  the place asked about. The first ring with a square clear of our grounds that the engine's ground takes gives the
  site.
  - The grid is the map's, not one about the builder. About the builder, every step made new squares and none of the
    engine's kept answers were reused: 1.69M `Map_isPossibleToBuildAt` in one minute of gate08 replayed, with callers
    asking out to radius 64,000.
- **Checked in memory** (gate09 tape, 14 minutes; misses in the builder picks):

  | building | old code | ring stage |
  |---|---|---|
  | Wind Turbine | 44 of 142 | 0 of 167 |
  | Energy Converter | 37 | 0 |
  | Solar | 57 | 0 |

  - Only the sea buildings still miss.
  - This world model refused far fewer sites than the engine did, so its energy curve barely moved (562 at 14:00,
    against 621 on the old code). The real game is the test.
- **perf_check on gate08:** its worst frame is 243 ms at 1:00, where the replay answers "no" to every square the
  tape never asked. Every later minute matches HEAD's. gate08 can't judge this change, so gate10 records the new
  gate tape.

## 2026-12-04: gate08 (new gate tape), lost at 34:01; site searches asked again

**gate08** (Comet Catcher Remake 1.8, Armada vs BARb hard Cortex, code 10acbd1): lost at 34:01, under the 1v1 winners on
this map on both economy and army from 3:00 (11:00: metal income 20.4 against 54.8, 9 extractors against 25). It is the new
gate tape (`perf_check runs/gate08/g00:0`): FAIL, 152 ms at 1:00 in `plans`, questions per unit over at 13-16:00.
- **Querytardation in the site search.** Of gate07's 3,969 engine site searches, 825 asked again a question already asked
  from the same point, 636 for the same answer. 304 were a search from a site the engine had just passed (its own
  nearest answer at any radius). Every site given is now kept as its own answer: gate07 replayed to 25:00, searches
  910 -> 696, asked again 192 -> 148. Still open: a building lost sends its nearest builder through a full job search
  from where it stands, every option's site asked afresh (gate07 19:00: 52 searches, 189 ms in one frame).
- **Miscalculation: the forecast left out the storage a finished building adds.** gate08 f=406, 736, 1066, 1636: the
  commander's plan went stale on "economy (0, 1) ... where it foresaw (0, 0)": the store full at 1050/1100/1150, the
  forecast capped at the old 1000. Each replan put a Solar before the lab (lab 0:53, metal 2.0 at 1:00; winners 8.9).
  The simulator now adds each finished job's storage (`Flow::sto_m/sto_e`, from its def). gate08 replayed: no
  economy-stale plan before 1:52 (was 4).
- **Their base forgotten with their buildings.** From 9:47 to 16:15 the army attacked (7496,5872), the start
  reasoning's second guess, because the four buildings of theirs seen (x 4224-6175) were dead and their memory with
  them. Every building of theirs seen is now kept (`their_built`) and the start fallback takes the start left nearest
  them: gate08 replayed, the attack at f=17647 goes to (6771,1378), 710 from BARb's start.
- **Spectator (docs/spectator/gate08.md):** the army attacked an empty guessed start (7496,5872) from 9:47 to 16:15 while
  BARb's start (6899,684) had been passed by the scout at 3:14 and its units seen in the north-east; three Solars before
  the lab (0:53), metal income 2.0 at 1:00 (winners 8.9); the lab made 12 fighters and no constructor to 5:47; energy
  90-206 all game (winners 150-660). No attack-move.

## 2026-12-04: sites off the builders, the lab's ground and the metal spots; constructors paid for in a plan

Judged in memory (`play` on gate07's tape, 6 and 15 minutes) and against the 1v1 winners on Comet Catcher.
- **The commander's first Solar went under it.** The engine's site search passes the ground a mobile unit stands on,
  and a metal spot's (`ClosestBuildPos`): gate07 f=1, a Solar at (1384,3688) with the commander at (1377,3694), the frame
  up only at f=226. Sites now stay off our builders, off a lab's chosen ground, and off every metal spot for anything but
  an extractor. A site on such ground is tried beside each piece it overlaps, each side's square first (one test).
- **That dropped the lab from every plan** (a Solar on the lab's ground; the order keeps only the one worth more): the
  labs are now weighed first, so their ground is known when the rest is sited. A lab is never re-sited from where its
  builder stands (it went onto a metal spot, op_x f=271).
- **Constructors in a plan were free**: the plan's lab bought one per open spot (`b10`). Each now costs itself, its
  extractor and the fighters the lab doesn't make meanwhile.
- In memory (op_lc, 6 minutes): metal income 2.0 / 4.3 / 11.2 / 18.1 / 15.8 / 29.5 at 1-6:00. The 1v1 winners' median on
  this map: 8.9 / 8.9 / 13.5 / 15.8 / 22.7 at 1-5:00. Still behind them at 1-3:00 (the lab goes up second, at 25 s; theirs
  at 77 s after 3 extractors and 2 energy), above them at 4:00. op_lc's 2:00 store is 95 metal.
- Merging the pieces into one rectangle (to cut the searches) put the sides past all of them: 8.9 metal/s flat from
  1:00 to 4:00 (op_z). Kept apart.
- perf_check on gate07 FAILs as it did when recorded (19:00, 187 ms; it was 159 ms in the live game). The replay leaves
  the game at f=1 now: the new code asks build tests the tape never recorded, and the tape answers each with "no", so
  the cheap side test can't be judged there. A new gate tape is due (one real game).

## 2026-12-04: gate07 (new gate tape), lost at 35:20; scout death points held until seen

**gate07** (Comet Catcher Remake 1.8, Armada vs BARb hard Cortex, code 41258df): lost at 35:20 (f=63562). Under the
1v1 winners on this map on metal income, energy income and extractors from 1:00, and on army from 2:00: 3 extractors at
4:00 against their 7, 7 at 10:00 against 24, two labs by 4:00. Killed 5,422 metal, lost 16,180. It is the new gate tape:
`python -I tools/perf_check.py runs/gate07/g00:0 --to 25:00` (CLAUDE.md points at it). It FAILs: frames over 33 ms
(159 ms at 19:00 in `jobs/lab.site`, 106 ms at 1:00 in `plans`) and questions per unit at 16:00 (123.1 against 104.9).
- **Scouts sent down the same deadly road.** A scout's death point was dropped as soon as we knew more of them anywhere,
  so it held one send at most: gate06 sent 33 scouts to (8076,72), none got there, ten died one after another at
  (3511-4029, 2001-2120) from f=39307 to f=43207, and BARb's start (6899,684) was never seen (`bases=0/1` all game). A
  death point now holds until one of our units sees it and lives. Replayed on gate06 to 31:00: 9 sent, 3 dead.
- **One post per raider split the army.** 15,922 of 25,208 posts were `n=1`: each raider got its own post, sized on a
  guard counted to our arrival only (gate07 f=24667: three raiders 220 s from (1808,4240), one Pawn each on `gs=28`). The
  fight now starts at the later of our arrival and the raider's, and the raiders a post's guard counts in full there are
  covered by it (`fought_at`; a kept post's become `joined`). Replayed to 18:00: posts `n=1` 8,083 -> 804, posts of 3-5
  115 -> 450; heaviest AI minute 2.1 -> 1.5 s. The body at 17:00 was still 244-1,048 against 12,000 of theirs known: the
  loss starts in the economy (under the winners from 1:00).

## 2026-12-04: order waits, unseen wrecks and def facts asked once

Judged on gate06's tape replayed (team 0). The replay now parts from the game where the queue is read at other frames,
so gate06 can't judge the questions any more: a new gate tape is due (one real game).
- **A build's wait outlived nothing it waited for.** An event of the unit (the order before it done) ended the wait
  for a build not yet in its queue. After that the queue was read again only at the resend, so each order was seen
  held only then. The slowest order grew by 2 frames with each: gate06 `[ANV-DELAY]` 53, 55, 57 ... 113 frames over
  the game, against 30-32 at first. Now an event keeps a build's wait. The wait ends when the build is in the queue,
  when the Brain gives it up (`Game::order_given_up`: read as lost, or the builder given another job), or at twice the
  slowest arrival measured (`order_delay`, when the Brain reads it lost).
- **Moves resent to the place they had** left the queue unchanged and were waited for until an event. Now such a wait
  ends at the slowest arrival measured. `Unit_getCurrentCommands@update` at 16:00 went from 3,397 to 2,128 (the rest
  are builds in their first 30 frames: no event tells an arrival).
- **Wrecks out of sight are remembered.** The engine answers `getFeaturesIn` only with features in our sight
  (`CAICallback::GetFeatures`, `IsInLosForAllyTeam`). A kept wreck missing from the answer was let go, then read
  anew back in sight, one wreck 12 times a minute. It is now let go only where one of ours sees its place.
- **Def facts asked once.** `UnitDef_isAbleToMove` was read at load and again at each def's first unit (23 of 23), and
  `FeatureDef_getContainedResource` was read at load and again at the first wreck looked at (23 of 64). Both are now
  kept (`def_moves`, `fres_seen`), and perf_check's fixed-facts line is clear.

## 2026-12-04: the frame cap removed; querytardation in makes, searches and parked enemies

All judged in memory on gate03's tape (sims q10-q20, team 0, Comet Catcher). Gate03 parts from the current code at f=5865,
so a new gate tape is due before `perf_check`.
- **Frame cap removed** (owner: "remove the frame cap", "it hides issues"). `[ANV-SEARCH]` (new, per builder a minute,
  with how each search ended) showed the cap at work. At 18:00, 1,558 job searches were begun and 18 finished; the rest
  were cut in the job draw and begun again (q18 `cut.jobs`). With no cap there were 38 searches (q19). The worst frame
  was 19 ms and the builders took 1,109 ms of AI time that minute.
- **Converters' metal** is computed from the gadget's `mmUse` (filled by efficiency, the best first) instead of asking
  each converter. `mmUse` is read only while a converter stands.
- **Stalled extractors:**
  - They are asked again only when the metal income moved.
  - They are asked only if one can be denied: its half second of upkeep above the least energy in store this team
    update or the last (`e_low`).
  - Result: 1,431 of 1,476 makes the same, gone from the top repeats (q19 to q20).
- **A parked enemy** (still, and no unit of ours can reach it before it could reach us) is not read again (q13:
  `Unit_getPos@w.refresh` 1,323 of 3,343 repeats).
- **play.rs heals.** It applies auto and idle healing (`idleTime` since the last damage or build step). The defs' heal
  rates are now per second: the engine stores them per slow update.
- **Nanoframe health** follows from its progress (Recoil `AddBuildPower`: `maxHealth` × each step) while it is unhit:
  `Unit_getHealth@w.refresh` at 18:00, 738 asked to 311 (sim q20 to q21).
- **gate04 played the old build** (lost 29:52; `docs/spectator/gate04.md`). `install.ps1` builds nothing and copied
  `target/release`, while the commit had been built into `target/tools3` only. `install.ps1` now refuses a DLL older
  than the newest source file. gate04 counts as a second game of gate03's code: the same army split at 12-16 min
  (defend points swapped every 1-2 s, retreat/defend every 1-7 s), the base lost to one Leveler/Brute push, metal full
  with no energy from 15:00, and the commander re-picking ~120 times a minute 3,500 from home. gate05 records with the
  right build.
- **The order's build sites, asked only where the order goes (gate06 replayed to 25:00):**
  - The order search's walk table asked for a build site for every non-extractor kind from every job's stand before
    searching: 105 engine searches in one frame at 23:00. It now asks one only for the pairs the order takes, as with
    the walks: a site placed from a stand is within the builder's reach, so the walk starts at none.
  - The 716 picks are identical to before. Engine time 4,188 -> 3,722 ms; site searches 1,933 -> 1,611. Worst frames:
    23:00 148 -> 110 ms, 25:00 131 -> 113 ms, 7:00 78 -> under 33 ms.
  - Still FAIL. The slow frames left are `plans`: one economy-sim run per job tried first, 128-297 runs in one pick (1:00,
    14:00, 23:00-25:00).
- **The tower job's raid, asked once (gate06 replayed, 15:00):**
  - At every site the first raid was worked out, then thrown away, because the tower would stand later. That happened
    at all 38,556 sites, with 16,302 first raids worked out for nothing. Now the raid is asked once, at the later of the
    two times. Tower time 620 -> 601 ms in the heaviest minute (within noise).
  - Raid paths asked again after a building came near their course (probe, 0:00-18:00): 695 re-asks.
    - Lengths barely changed: median 0.2%, 90th percentile 1.1%. Only 21 changed by more than 2%.
    - Courses moved a median 91 elmos: a route of the same cost, drawn differently.
    - The building's distance from the course doesn't tell the 21 apart, inside the corridor or in the step's allowance.
    - So the rule stays. These re-asks cost about 80 ms a minute.
  - The failing frames are not the tower's (35-40 ms). They are `site`/`order`/`plans` at 14:00 and 23:00-25:00
    (108-148 ms).
- **Kept build sites, freed ground (gate06 replayed):**
  - A kept "no site" (Geothermal, def 121, from the base) was let go at every loss within its search's reach, and it
    was searched again 283 times. It is now let go only when the freed ground can take the kind: water as deep as it
    needs, a vent only where a Geothermal stood (`UnitDef_isNeedGeo`, exposed), then one small search on that ground.
  - The replay answered a site search missing from the tape as a site at (0, 0, 0), so builders planned at the map's
    corner. It now answers with the place asked, as a missing path is the straight line.
  - Measured: the site searches' engine cost is about 0.5-0.8 ms each and spread over every kind (3.0 s to 23:10). The
    number of searches is the lever, not one kind. perf_check still FAILs: 162 ms at 23:00 (`site`/`order`), `jobs`/
    `options` about 14 ms a pick.
- **Plan searches bounded, gate06 replayed to 25:00:**
  - **Reclaim.** A builder that turned to a wreck threw its searched plan away and searched it all again after each
    wreck. Now the plan is kept and begins when the wrecks are in.
  - **Taken jobs.** A planned job another builder took is skipped, not the whole plan. That cause had been 76 of 180
    plans let go at 23-25:00.
  - **Energy copies.** Each first job gets one run with energy free, which bounds what copies can buy. It held on 4,124
    of 4,125 climbs, and climbs it can't win are skipped. The firsts climb best first, starting from the best plan's
    copies. The largest search went from 505 runs to 175.
  - **Kept build sites.** They are let go only when a removal is within their search's reach, no longer at any loss on
    the map (f=40935: 121 searches on one frame).
  - **Result.** AI time at 25:00 went from 3.7 s to 3.0 s a minute, and the plan searches' worst frame from 186 ms to
    64 ms. perf_check still FAILs: `site`/`order` 155 ms at 23:00, and `jobs`/`tower` 40-70 ms once a pick.
- **Querytardation in the builders' search, from gate06 replayed to 25:00:**
  - **Lab sites.** 11,759 searches came down to 1,341. A search that found no site is now kept: 8,112 had found none and
    were searched again at every pick. The kept site answers any radius, and the search centre is on a grid of the lab's
    width. Kept sites now stay while a builder can still ask, not one update. `Map_findClosestBuildSite@lab.site` has
    left the heaviest list.
  - **Plans.** A building lost now stales only the plans with a job on its ground, plus the nearest builder's. Before,
    any building or builder lost threw away every plan. Those drops went from 501 to 143.
  - **Energy copies.** Climbed only when the run lacked what energy buys. They still win at 23-24:00, so the climb stays
    there.
  - **Result.** The AI's time at 25:00 went from 4.6 s to 3.7 s a minute. perf_check still FAILs, on 10-18 frames a
    minute at 23-25:00: 128-142 ms plan searches of up to 431 economy runs, and `site`/`order` at 74 ms.
- **gate06: the new gate tape** (lost 33:53, commander killed at home; `docs/spectator/gate06.md`). Trades 21.6k
  killed / 47.9k lost (gate04 4.7k/24.3k); the army is above the 1v1 winners' median 13:00-32:00, the base held the
  12-15 min push. Below the winners on both from 3:00. perf_check FAILs: 461 frames over 33 ms, all in the builders'
  job search (`lab.site` asks `Map_findClosestBuildSite` 2,012 times a minute; `cv.hold` 171 ms; `plans.sim` 270
  orders). The army still flips targets (47 changes at 12-16 min, over seven points); their start never scouted.
- **gate05 crashed at load** (`docs/spectator/gate05.md`). `getFeatureDefs` counted 999 slots and wrote 998 ids, and
  the read of wreck names asked `FeatureDef_getName(0)`. Ids of 0 are now skipped. This is the second load crash from a
  0 left in an engine list (gate01).
- **Splash weighed by the target side's spacing** (`Defs::spacing_of`, by target def). One median over both armies
  made a Leveler's dps on us swing 268-529 between reads a second apart. The enemy value swung 9.6k-12.4k and the
  defend point flipped between posts 1,700 apart (gate04 f=22207-22447). In memory the army's target changes went from
  181 to 129 over 20 minutes (q21 to q22).
- **Remaining repeats at 19:00 (q20):**
  - `w.refresh` health and progress;
  - `lab.site` build-site searches;
  - `Economy_getUsage@safety`.

## 2026-12-04: no attack-move, our own targets; querytardation from gate02; gate03

- Owner: "army should not use attack move, thats very noob" and "targeting should absolutely not be automatic". Every
  army, hunt and commander order is now a MOVE plus `CMD_UNIT_SET_TARGET` (`[ANV-AIM]`): the foe that dies soonest and
  hurts most (the square law), picked by the micro. No FIGHT order is left. `play.rs` plays set-target.
- Owner: "players think about the range of the enemy units when doing wreck reclaim and the danger levels to the
  commander". `foe_reach` (reclaim, sites, the commander's risk) now counts towers: inside an armed building's range a
  spot reads as reached now. Before, only mobile foes counted, and a wreck under a tower's guns read as safe. A builder
  queues the next wrecks from where the last one lies (`[ANV-RECLAIM] more queued`), with the time spent taken off each
  foe's reach. The commander's walk to a wreck is priced by `com_risk`, as its other jobs are.
- Querytardation in gate02 replayed (perf_check FAIL: questions a unit at 253 in minute 18 against 178 at most in the
  first half). Each of these was the answer it had:
  - `Economy_getUsage@eco` 2,280 of 2,330: now kept for the team update. The engine writes `resPrevExpense` there only.
  - `Unit_getCurrentCommands@cv.head` 1,424 of 1,426: a lab's count while a build was waited for. A count now reads the
    queue whole while a build is waited for.
  - `[ANV-SAFE] leave`: a fleeing constructor got a new cover point every 15 frames as the army slid (81 queue reads in
    300 frames). It now keeps its end while that end is out of every foe's reach (`leave_to`).
  - State orders (set-target, fire state, cloak, priority) don't enter the queue and are not waited for.
  - After these, minute 18 is at 224. The rest of the gap is the replay leaving the recorded game: the new orders reach
    labs the real game never ordered, and the tape has no queue for them. gate02 can't judge this code, so gate03 is
    recorded with it.
- Parity (`tools/parity.py`): speed, wind, forecast and flank PASS. `cargo test`: 22 passed.
- gate03 (Comet Catcher, Armada vs Cortex, a5c3718): lost at 25:05, when the commander died at home. It is the new gate
  tape (CLAUDE.md). perf_check: slowest frame 26 ms; one minute over (18:00, 258.3 questions a unit against 250.8);
  FAIL. Spectator: docs/spectator/gate03.md.
  - Below the same-map winners on both from 3:00. Builders were 2-3 against 3-10 from 3:00 to 10:00. Extractors were 5
    against 15 at 6:00. Energy was under every winner to 18:00, while metal banked full at 11-12 min. Only the Bot Lab
    was weighed at the start, while the winners open a Vehicle Plant. We never reached tier 2.
  - The attack at 16:50 went 1,560 from their real base: their start was never seen, and 16 of 21 scouts died in one
    lane. The commander chose to fight 6 Brutes and a Reaper with t_die 6-17 s against t_kill 37-42 s (f=44895).
  - The commander re-picked every 15 frames at 3:22-3:36 with every option negative, which is querytardation. 13% of leave
    steps flipped between near-equal covers.

## 2026-12-04: a weapon's range now; experience found unmodelled

- `CWeapon::range` changes in play only through Lua. In BAR: `unit_xp_range_bonus.lua` grows the `rangexpscale` units'
  range with experience (armmav, up to x1.6; built in 2 of the 111 replays in `runs/replays.db`). Such a unit's range is
  now asked after each hit it lands (ours, theirs in sight), kept while it lives (`World::range_now`), logged
  `[ANV-REACH]`, and read by the threat checks through `World::reach`. `hit_reach` is now dropped at the shooter's death
  (it grew all game).
- Found on the way: BAR's modrules give *every* unit experience (`experienceMult` 0.3) worth up to x3.5 max health and
  x2.25 fire rate. The fights count def health and reload; `play.rs` gives no experience. In SCRIPT_SIGHT (still blind)
  and the README's not-modelled list; next after flanking.

## 2026-12-04: a crash at load, and a new gate tape

- Owner: "so play a ffresh real game if need be ffs" / "record a new tape whenever necessary, note it down" (now in
  CLAUDE.md §3). The current code was installed, and one real game was played to record the gate tape.
- gate01 (Comet Catcher, Armada vs Cortex) crashed while loading the AI, before frame 0. The ground's setup
  (`start.rs` `ground_of`, 74e2221) asked `UnitDef_MoveData_getDepthMod` of def 0. `Defs::by_id` fills the id gaps
  (id 0 always, since the engine's ids start at 1) with `Def::default()`, whose path type 0 let it through the
  `path_type >= 0` filter, and the engine read a null def. The fix: a gap has path type and speed class -1. No sim could
  show it, because a tape answers every callback. Spectator: docs/spectator/gate01.md. The run was copied from
  `runs/rs276`, a name an earlier 8v8 run already held.
- gate02: the same setup, recording the new gate tape.

## 2026-12-04: the flanking bonus, read and played

- Recoil `CUnit::GetFlankingDamageBonus`: each hit's damage is `avg - attackDir . flankDir x dif`. The unit's flanking
  side swings toward each shooter by a mobility that a hit spends and every slow update refills (`flankingBonusMobilityAdd`,
  x1000 at birth). BAR (modrules): mode 1 on every unit, 1x on the side it faces up to 2x from behind.
- `core-rs/src/flank.rs` copies it, with the engine's `isqrt` (`fastmath::isqrt2_nosse`). The brain reads the def facts
  (`Def::flank`, five callbacks, once per def) onto the tape. `play.rs` keeps each unit's side, refills it in the slow
  update and multiplies every hit. An older tape has no flanking facts, and its hits stay at 1x.
- `tools/parity.py flank`: 1,200 hits over modes 0-3 against the engine's function, worst difference 1.1e-7. PASS, with
  speed, wind and forecast.
- Still open (SCRIPT_SIGHT): no decision uses it. Our units fire through `fight_to`, so the engine picks their targets.
  Owner, 2026-12-04: "targeting should absolutely not be automatic". That is next.

## 2026-12-04: parity with the engine's own code; hover and ship speed; the wind blended as vectors

- New `tools/parity.py` (+ `core-rs/examples/parity.rs`): the engine functions each model copies are cut verbatim from
  `ref/recoil` (2026.09.03, the engine the games run), compiled with g++ beside a shim, and given the same cases as our
  Rust. `speed` 6,480 cases (every move class; slope, direction, depth, terrain, water damage): worst 4.7e-4, between
  whole elmos only (the depth table's interpolation). `wind` frame by frame on the same draws: 4.5e-6. PASS.
- `ground::speed_mod` now models hovercraft (slope on land; on water full speed unless `noHoverWaterMove`, water damage
  >= 1e4) and ships (only where the water is deep enough), and the water's cost from `Map_getWaterDamage` as
  `MoveDefHandler.cpp` derives it. The slope term's direction is a cosine (`centerNormals2D` is normalised in 2D).
- `forecast` failed on its first run: from the mean strength ours read 0.38-0.48 high (13.82 against 13.37 +- 0.05 on
  0-25 over 15 s). The engine blends the *vectors* (`mix(oldWindVec, newWindVec, smoothstep)`) and takes the length,
  shorter than the blend of the lengths when the wind turns. `wind_chain` now carries each step's frames
  (`WindChain::blend`): worst 0.18, inside 3 s.e. + half a bin; PASS on 36 cases.
- perf_check rs275 to 25:00: FAIL on questions a unit (minute 15: 228.6 against the first half's 214.7; 24: 230.1),
  slowest frame 31 ms. HEAD passes (its first half 313.9, most later 253.4): every minute now asks fewer a unit than
  HEAD; the first half fell more. The replay parts from the game at line 386 (the enemy start's likeliest, walked on
  the corrected slope term), so rs275 no longer plays the game it recorded: the gate tapes need re-recording. No
  install until it passes.
- **rs275's record is lost** (tape, infolog, demo): to run HEAD's perf_check I linked `runs/rs275` into a temporary git
  worktree by a junction, and `git worktree remove --force` deleted through the junction. `runs/` is not in git and no
  other copy exists; only `runs/same/base*` (its decided log and orders) remain. The perf gate needs a new 1v1 gate
  tape. Never link a run into a worktree; pass the run's absolute path instead.
- README restructured: contents; install before internals; one section of models with how each is checked; the rule
  table, walk rule, checks, the builder's plan and frame budget moved to `docs/wiki/engine-questions.md`; the order
  counts of in-memory games to `docs/wiki/offline.md`; a documentation map linking every document and wiki page.

## 2026-12-04: terrain speed in the walk models and the world (ts02)

- Every walk the brain values (`walk_len`, `travel_secs`, the start's walks) was length / def speed on any ground. The
  engine moves a tank or bot at def speed x `CMoveMath::GetPosSpeedMod`: 1/(1 + uphill slope x `slopeMod`), x the
  water's cost and `GetDepthMod` under water, x the terrain type's speed. Now read once with the ground and costed per
  step (`ground::speed_mod`; the coarse pieces keep each way's time, uphill one way is downhill back); play.rs moves by
  the same factor. Hovercraft and ships keep their def speed (their own engine rules, listed in the README).
- The first run asked `getDepthMod` 724,278 times: move types report the engine's default depth (1e6), one ask per
  elmo. Now once per move type down to the map's deepest water: 1,808 a game (ts02).
- The rs279 tape predates these facts (factor 1): ts02 equals ts01 to 8:00, perf_check rs275 PASS (slowest frame 23
  ms). The factor's effect needs a tape recorded with them: the next real game (1 per 50 sims).

## 2026-12-04: the wind forecast by the engine's walk (wf01)

- `Game::wind_ahead`: the engine's wind walk as a chain over its length (Recoil `EnvResourceHandler::Update`: a uniform
  step of up to max/2 on each axis every 15 s, the length clamped to [min, max]). It is built once from the map's min and
  max on a lattice, with the clamped ends exact. From the reading now it gives E[min(strength, cap)] over the brain's
  horizon, which `energy_rate` uses for a turbine; it replaces the readings' mean, which starts at the engine's first
  value of 10. The chain's mean on 1..19 is 14.20 (the unit test holds it within 0.05 at twice the resolution).
- wf01 (rs279 tape, 8 min): the forecast reads 14.3 at the start (now 10.0) and 14.7 in a gale (now 19.0).
- Against the Supreme Isthmus winners (team 0): metal at 2:00 13.5 (winners 8.9), but the lab at 136 s (winners 33-64;
  up01 had it at 18 s on the same tape, so the opener swings that much between games). The top gap is unchanged:
  energy income 83-102 at 4:00-8:00 against the winners' 483-663, and stalls now cut extraction as in the engine
  (3:00: metal 4.3 with the energy store at 1). It is the next to work.
- perf_check rs275: PASS, slowest frame 23 ms.

## 2026-12-04: upkeep asks beside the builders, as in the engine (up01)

- **The rule** (Recoil `CUnit::SlowUpdate`, Unit.cpp:1134-1141): each unit pays half a second of upkeep every 15 frames,
  all or nothing, with no priority over the builders; an extractor whose upkeep isn't paid makes no metal. `sim.rs` paid
  upkeep first and `play.rs` paid it every frame; both now follow the engine. The model cuts upkeep by the shortage's
  share and the extractors' metal with it (`[ANV-SIM] upkept=`). The world pays make and upkeep in each unit's slow
  update, staggered by id.
- **A double count removed** (`econ.rs` `sim_state`): the model started from the measured metal income. That income
  already held a stall's cut and BAR's converter metal (the gadget pays through `SetUnitResourcing`), and the model then
  cut and added them again. It now starts from the metal the facts make (`m_full`).
- **sim_check, 30 s ahead.** up01 (this code, rs279 tape, 8 min): metal |err| 39, energy 107. wind01 (before):
  metal 113, energy 305.
- **Against the Supreme Isthmus winners** (`vs_winners --map`, up01, team 0): lab at 18 s (winners 33/45/64). The largest
  gaps are the 8:00 bank (1 vs 842) and the 5:00-7:00 energy income (110-137 vs 358-605). Metal income sits at 4.3 from
  5:00 to 7:00 (4 extractors with 3 upkept); the next gap to work is the energy.
- **perf_check** (rs275, to 25:00): PASS, slowest frame 24 ms. Its freeze check counted only fresh searches, so a minute
  in which every builder took its planned next job (`[ANV-PLAN] next as planned`, rs275 minute 4) read as frozen. It
  now counts planned jobs as decisions.

## 2026-12-04: the wind read from the game; the engine's rules audited

- **The wind was never read.** `energy_rate` took (min+max)/2 of the map's wind range (10 on Supreme Isthmus, 1..19);
  the engine's wind is a walk (Recoil `EnvResourceHandler::Update`: each 15 s the last vector pushed by
  (rand-0.5)*max and clamped to [min, max]) that blows ~14.2 there: every wind turbine priced ~30% low, and the
  in-memory world drew the same wrong wind, so it could not show it. Now `Game::wind_now` reads `Map_getCurWind` once a
  frame, `energy_rate` uses the readings' mean capped by the generator, and `play.rs` walks the wind as the engine does.
- wind01 (rs279 tape, 8 min self-play) against the 3 Supreme Isthmus winners: the turbine's rate rose 10 -> 12 -> 13.9
  as the readings came in; the opener is unchanged (4 extractors before the lab at 98 s; winners 0-2 extractors and
  2-5 energy before a lab at 33-64 s). The engine's wind starts at (min+max)/2, so the first plan still sees 10:
  the forecast over a producer's life should follow the engine's walk from the reading, next.
- Callbacks: 211 offered, 52 called. Checked one by one: sight comes through `getEnemyUnitsInRadarAndLos`, converters
  from BAR's `energyconv_*` params, the extractor radius from the map (all covered); a weapon's range now, the flanking
  bonus and the unit limit are not read (terrain speed: read since ts02) (SCRIPT_SIGHT *Still blind*).
- Audit of every modelled engine rule against Recoil and BAR source: upkeep is not paid first (asked all or nothing
  every 15 frames; an unpaid extractor makes nothing, rs052 11.2 -> 6.6/s) and a stall does not slow every job alike
  (a builder's step is all or nothing) - both wrong in `sim.rs`/`econ.rs` and the world; the world also lacks ground-
  traced sight, flanking, splash, veterancy, construction decay and build stance (README *play*).
- README: the in-memory loop written out (a tape of a map with winners, play, `vs_winners --map`, `play_check`,
  `perf_check`, 1 real game per 50); the flowchart's lanes and yardstick brought up to it. perf_check rs275 PASS.

## Milestones

| # | Target | Status |
|---|--------|--------|
| M1 | 1v1 vs BARb hard, every game | **not met.** The early "2.25" (2026-11-23) came from a build that still ran BARb's logic. Since the rework (constants → decisions, flags folded) no full 1v1 has been won yet |
| M2 | 1v2 | not met (lost 2026-11-25, Comet Catcher, dead at minute 11) |
| M3 | 1v3 | not started |
| M4 | **1v6 on all map types** | not started; the harness supports it (`batch.py --pool big --n1 6`) |

## Method

- **Reason first, test second** ([CLAUDE.md](CLAUDE.md) §0). Fix what a strong player would call obviously wrong,
  as computed decisions, in batches; then play a few games to see the batch work. Tests confirm; they
  don't substitute for reasoning.
- **Read what the AI did.** Each test reads the build log (`[ANV] built`), the builder pick log
  (`[ANV-PICK]`: the job taken and the best of each other type), the economy line per minute and the
  Director's strength ratio, then compares the curves with the replay database's winners.
- **No hand-picked numbers** ([AUDIT.md](AUDIT.md)). A fix that adds a cutoff, band or gate is a bug.

## Layout

- `core-rs/`: the AI, a Rust library built as `SkirmishAI.dll` (`src/brain/` decides: start, economy, sites, army).
- `Anarva/stable/`: what BAR needs besides the library (`AIInfo.lua`, `AIOptions.lua`).
- `tools/`:
  - `install.ps1`: installs the built library into the one `Anarva` folder.
  - `swing.py`, `batch.py`, `run_match.py`: headless matches with the swing stop.
  - `replay_db.py`: the replay database.
  - `analyze_maps.py`: map analysis.
- `.github/workflows/ci.yml`: build, clippy and tests of the Rust core.
- `ref/` (gitignored): unit defs, replays.

## 2026-11-25: first games after the rework

1v1 vs BARb hard, mostly Avalanche and Throne, 6–14 minute caps unless noted. Each line is a symptom, its
cause and the fix (details in issues #81–#88).

| Symptom | Cause | Fix |
|---|---|---|
| reclaimed its own wind turbines from frame 660 | horizon = time played × share, so 0 s at start | horizon = enemy time to match what we own + map crossing |
| Cortex Anarvā ordered Armada extractors and turrets | random side: the core learns the faction when the commander spawns | redo side-specific init when the side changes |
| reclaimed fresh Thuds | "obsolete" = worse than the single best buildable unit | outclassed by a higher factory tier |
| no extractors at start; energy storage at 0:43; metal storage at 0:32 | "storage full" gates; the game starts full | overflow = income beyond what build power can spend |
| builders never compared jobs by time | (band × 1e12 + seconds) packed in a float lost the seconds | exact key; job time = travel + build + payback at shadow prices |
| lab first, then 20 LLTs over extractors | ranked by cost; NOW/NORMAL bands | stock-aware payback; defence below income |
| far extractor jobs invisible | 2000-elmo radius for extractors vs 10000 for energy | removed |
| 14 extractors, metal full, energy 30/s | energy priced at the converter rate while it bound; energy queued only once stalled | shadow price; energy queued whenever needed, planned for factory output |
| lab built only constructors (army 86 for 10 min) or 49 constructors | "behind → unlimited constructors" | claim walk time over the horizon, army first while weaker |
| bigger army read r=0.3, never attacked | D-gun counted as 111k dps: commander = 113 Pawns | D-gun excluded: commander ≈ 4.6 Pawns |
| crash in every longer game | scripts moved units across task modules | core refuses cross-module / nil / player moves |
| commander pulled off every job (40 claims in 5 min) | script forward claims overrode the core | removed; script decides only risk |

Full-length games (30-minute cap) so far:
- Avalanche: lost at minutes 12, 10 and 10.
- Throne: lost at minute 20, and crushed at minute 19 (army 86 vs 12,870) when the run was cut.

The latest batch (D-gun and strength fixes) is being played.

## Experiment log (early build, 2026-11-22 to 11-24; not re-measured since the rework)

| id | what | result |
|----|------|--------|
| t1 | first build vs BARb hard (Avalanche) | behind at 45 min; found army-power undercount and reclaim-as-loss bugs (fixed) |
| role-hist | fight-task histogram | armies almost never launch (0–6 attacks vs 109 lone arty tasks) |
| b1 | first build vs BARb hard, 12 games | **7W 3L 2D (2.33)**, mostly points; all losses from the team-1 start |
| replays | top duels, rated 38–55 | see finding 4 |
| b2 | new bundle vs BARb | stopped: lower energy curve locked out fusion |
| b3 | new bundle (BARb energy curve) vs BARb, 12 games | 3W 8L: economic death spiral |
| h1 | all modules vs first build | 3W 4L 1D |
| h2 | without production and scale knob vs first build | 2W 4L 2D |
| h3 | all modules, strategic gated, vs first build | 1W 5L 2D |
| h4 | without strategic and fortify vs first build | 0W 6L 2D |
| h5 | first-gen configs, all modules, vs first build | 1W 4L 1D (6 games) |
| h6 | first-gen configs, modules mostly off, vs first build | 0W 5L 1D: always-on scouting, AA, recall and fusion recycling hurt |
| h7 | **everything new off** vs first build | **5W 3L (1.67): the new default** |
| h8 | h7 + reasoning modules bundle | 3W 4L 1D |
| h9 | default + waves + quotas vs first build | 2W 1L 1D, 3 incomplete |
| h10 | default + production vs first build | 3W 2L, 3 incomplete |
| r6 | default + production (± waves) vs default, both sides | 0W 4L 2D after 6 games: no constructors from the chooser; stopped and fixed |
| r7a | default + production (fixed) + waves + quotas vs default | 3W 2D 4L (10 of 16): no gain |
| r7b | default + production (fixed) vs default | 4W 1D 4L (10 of 16): even; losses on mixed/water with an eco gap |
| perf | throughput | 7 parallel engines run below real time with idle CPU; now 1 variant × 4 games in parallel |
| team replays | top ≤4v4 team games | boom harder and T2 5–6 min earlier than duels |
| r8 | default + constructor-rich opener vs default, 16 games | **13W 2L 1D (6.5)**, 4 commander kills, all map types: **shipped on** |
| r9 | + scale knob vs default (with opener), 16 games | **9W 4L 3D (2.25): shipped on** |
| r10 | + production + map-driven constructor share | 2W 1D 8L: the chooser loses fights; stays off |
| abs1 | **current best vs BARb hard**, 16 games both sides | **6W 6D 4L (1.5)**; 3 of 4 losses are commander kills; water weakest |
| r11 | + commander safety vs BARb hard, 16 games | **9W 3D 4L (2.25)**, 6 commander kills, ≥2:1 on every map type: **M1 met, shipped** |
| m2-base | 1v2 vs BARb hard, big maps, separated starts | **0W 11L 1D**: out-ecoes each BARb, but the army is ~40% of their combined; the commander dies when pushed back |
| m2-fortify | 1v2 + Fortify | 0W 9L 1D: no help |
| m2-commsafe | 1v2 + commander works only in the protected zone | 0W 3L: the base itself gets overrun; root cause is the economy |
| r12 | 1v1 vs BARb: + waste handling (converters, nanos) | 6W 7L 3D (0.86) vs 2.25: rejected |
| r13 | 1v1 vs BARb: + moho gate + payback tech gate | running |

## 2026-11-26 night: findings to carry forward

- Single-game tests on Canis River, one at a time (owner rule). All lost; best mid-game so far: 19 extractors,
  3 factories, army 3004 at minute 12 (then lost the big fight to Pounders vs massed Pawns).
- Fixed tonight (each from a traced cause): raid churn (launch on the same test a raid must keep passing),
  evacuation flip-flop (escape jobs carry value), energy price cap, extractor metal discounted only while energy
  binds, splash and dodging in unit strength, a factory's raid loss = its lost production (the last one: the game).
- Win-probability model (replays, relative to the opponent, AUC up to 0.87): energy-income lead and extractor lead
  decide 1v1s. Against BARb our biggest costs are energy at minute 3, metal income at minute 4 (8 vs 16/s) and the
  army from minute 6 (BARb 1866 vs our 129).
- **Next (the opener/start model):** winners take 3 extractors by 60 s from a start next to a 3-spot cluster because
  the commander then boosts the lab: a boosted lab (150 + 300 build power) draws ~3x a lone lab's metal. Our opener
  and start choice plan for an unboosted lab, so after one extractor and a solar they build the lab and every later
  extractor is a 500-1300 elmo walk (Canis, round 35). Model the commander's boost in the opener's draw and the
  start choice, then re-test.
- Tried and reverted: planning the opener for the boosted lab's draw. The lab came at ~3.5 min (the opener waited for
  an income the commander alone can't reach) and there was no army until minute 8. Winners take 3 extractors early
  because the spots are near their start, so the lever is the start position: the start choice still prefers a
  central start, 500-1300 elmos from later spots, because the expansion tail over the whole map outweighs the first
  minutes' walks.
- **Start position experiment (Canis River, one game each):** the players' cluster start (2464,5696), forced for one
  game, against the model's choice (2960,5296). Cluster start: 8 extractors at minute 4 (vs 4), 21 / 4 factories /
  army 3632 at minute 12, 26 extractors / energy 1496 / army 6407 at minute 16 (winners 28.9 / 1567 / 7807), army
  6108 vs BARb's 4670 at the end; lost on points (structures). The model's start (best earlier game) collapsed after
  minute 12. The start model is wrong: it still scores the central-forward start 1.5% higher. Suspect raid exposure
  (a forward start is nearer the enemy; the model counts only the first raid). Next: value repeated raid exposure in
  the start choice, then re-run the comparison.
- **Fixed matchup (Anarva Armada vs BARb Cortex, Canis River, one game each):** the commander now judges catch time
  by the enemy's current speed (a raider shooting buildings stands still). Extractors lost before minute 8: 8 -> 1;
  lab lost at 13.6 min instead of 3.4; minute 12: 16 extractors, 4 factories, energy 734, army 3321 (winners 26.6 /
  2.5 / 1021 / 5027). Lost at minute 14 to BARb's push (Pounders, Incisors, Brutes, Mist).
- **Next:** (1) scouts overbuilt - 52 Fleas from minute 8 to 14 (winners build ~1 per game); a scout's value must
  count its expected life and the scouts already out. (2) against Cortex's splash and fast raiders the lab still picks
  Pawns (78); Hammer/Rocko land 15-28% of shots on fast raiders. Check what Armada players field against Cortex in
  the replays (unit time map by matchup) for the reason, then the decision.
- **Armada vs Cortex, players' reason (replays.db, 28 Armada winners vs Cortex):** by 8:00 they build ~17 Pawns, ~10
  Blitz and ~6 Rovers (vehicle plant), **6.2 light laser towers**, 2.8 Fleas. Anarva in the same matchup: 0 towers by
  8:00, a 2nd and 3rd bot lab instead of a vehicle plant, 52 Fleas from minute 8 to 14.
  Causes to fix: (1) a tower is valued at one raid's expected loss, but Cortex raids repeat - it protects against
  every raid over the horizon (loss rate at the spot x horizon), so valued tower orders never beat an extractor;
  (2) the second factory is always another bot lab (BestLab); players add the vehicle plant for fast raiders;
  (3) scout overbuild.
- **Towers vs Cortex:** valued over repeated raids now (raids per horizon = horizon / raider round trip), and the
  energy switch no longer takes builders off valued jobs. Still 1 tower by 8:00 from 10 orders: no tower order fails
  ([ANV-BUILDFAIL]); they expire untaken - a job's lifetime is the minimum walk + build, so a tower that loses a few
  job comparisons expires before a builder is free. Next: a valued tower keeps its claim for as long as the danger it
  answers lasts.
- **Tower orders, traced with [ANV-TOWEREND]:** fixed three causes (pre-emptive orders live for the horizon; not
  auto-aborted for an unsafe path - towers go where raids come; an untaken order yields to a better site). Still 1
  tower by 8:00 against Cortex (players 6.2): the valuation itself. A site's expected loss = value x its share of all
  exposed value x raids per horizon concentrates on the best site; others sit barely above a tower's cost and lose to
  an extractor's horizon yield. Missing: what a tower kills (raiders' value) and the constructors it keeps alive.
  Next: value a tower by the raiders it would kill over the horizon as well as the loss it prevents.
- **Geothermal at 2:53 (cmd_m13):** all 300 E/s priced at the short-energy price made a 560-metal geo 2122 from base
  beat every extractor (killed 6:12; 5 extractors at 4:00 vs winners' 9). Winners' first geo: 5:15 earliest, 10:37
  mean, Canis 13:41 (replays.db, 31/107 1v1 winners). Fix: energy is worth pE up to production's need, the rest at the
  converter price; plants get the same site keep as extractors. That alone under-planned energy (133 E/s at 8:00,
  stall from 7:00) because the plan ignored the bank; it now counts income + bank / horizon (cmd_m15: one stall, at 14).
- **Towers, still 1 by 8:00:** a raid now clears several sites before it's answered and a tower counts the raiders it
  kills; orders are still worth 106-222 vs a cost of 94. Root cause: an extractor's own value ignores its raid risk
  (only the distance keep), so the tower that keeps it alive can't look worth it. 8 extractors died before 8:00 to
  Grunts/Instigators (cmd_m15). Next: price an extractor by its measured expected life at its site (ANV-JOBS producer
  life, 380 s), and a tower by the life it adds to the producers in its reach.
- **Metal price, continuous (cmd_m17 vs cmd_m16, Armada vs Cortex, Canis):** "metal floats" only fired when the bank
  would fill within one job; 1100/1250 at 10 M/s read as not floating, pM stayed 1, extractors beat turbines while the
  lab waited for energy. Now pM = spend / (income + bank/horizon once producing). Extractors built by 4:00/8:00 5/11 ->
  8/14, metal income at 8:00 17.6 -> 21.3, energy 331 -> 420 (winners 521), first construction turret 5:15 (winners
  4:42). Still lost (min 14): army 108 at 4:00, 702 at 8:00 vs winners 660/2044. Tower kills now limited by raiders
  seen (not 1): order values 192-337, still 1 tower by 8:00.
- **Army trades, self-reclaim (cmd_m19-21, Armada vs Cortex, Canis):**
  - Constructor value x the metal share we spend (script `Economist::MetalShare`, via the new `AiSmoothMetalPull`).
  - Unscouted raid spots expect the towers-per-extractor seen at their mean threat: ten lone Pawns at 5:40 had died
    to light lasers (3 kills / 193 losses); next game raids went 4-19 strong, 35 / 115.
  - EcoReclaim tore down new turbines at 2:29 and rebuilt them (metal back counted in full with 580 banked); now the
    metal back is priced at the metal share. cmd_m21: metal income 17.7 / 30.6 at 4:00 / 8:00, extractors 8 / 17,
    3 towers by 8:00, army 2416 at 12:00 (winners 5027); still lost at minute 14 (losses 1451 and 2435 at 10:00 and 12:00).
- **Army and commander, 2026-11-26 night (Armada vs Cortex, Canis, one game each):**
  - Ops sum each unit's threat x its SurfPower against the seen mix (EffThreat); army at 12:00 2430 -> 2862 -> 3510.
  - Commander: one test to start and keep a fight (CommNet); death risk from current health (was max) and from
    focus fire while the fight is won, shared among our units standing in the enemies' range now. Winners'
    commanders have an enemy within 600 only 4-9% of the time (replays.db comm, 1v1 winners). cmd_m37: the commander
    survived to 20:00 for the first time; the army collapsed at 9-10 min (lost 797 + 1382) and the base fell by 15.
  - Factory choice vs the enemy seen and scouts by per-cell survival: still a bot lab (Pawns 0.07-0.11 vs Flash
    0.06-0.11); Fleas 50 -> 0 by 14:00.
  - Open, in order: the army's collapse at 9-10 min vs Raiders/Levelers (composition and where it fights); the
    bank full again from minute 8-11 in most games (build power); towers still 1-4 by 8:00 vs 6.2.
- **Ops and commander, continued (cmd_m40-42):** ops infer the defence from their own losses (square law: strength x
  metal lost / killed) - 10-26 pull backs per game instead of 0; the commander's fight risk is the highest of where it
  stands, half way and the target (it had walked past Thuds toward a resurrected Pawn). cmd_m42: the commander
  survived until BARb's push reached the base at 14:13 (army 2592 at 13:00, lost 4767 in minute 14).
  Earliest gap again: 3 / 6 extractors at 4:00 / 8:00 (winners 9 / 19) with 500-1000 metal banked minutes 4-9.
  (Note: one headless game hung in pregame with no AI loaded, cmd_m39; batch's --minutes cap didn't stop it -
  runs are now wrapped in an outer timeout.)
- **Next (the earliest gap, cmd_m42):** in minutes 2-7.5 builders picked reclaim 361 times vs 91 extractors; by 5:00
  3 extractors and 13 turbines (winners 8 and 10.9 by 4:00). The pick log: reclaim 2.27 builder-s per metal of value,
  extractor 76 (33x worse). The extractor isn't undervalued by a slip but by a loop: its yield counts over the value
  horizon = measured producer life (~190-380 s, short because raids kill extractors), discounted by the spot's keep
  share, less 50 M + 500 E. Raids -> short life -> extractors look break-even -> fewer and undefended -> raids.
  Players break it by defending (towers 6.2 by 8:00, army presence) and holding 19 extractors at 8:00. Fix to
  reason out: value an extractor over the life it has where we defend it, and charge the defence (tower / army time)
  as its cost, instead of the life measured while undefended.
- **Army curve now at the winners' (cmd_m49, cmd_m56, committed e3ca9bd):** 5578 at 12:00 (winners 5027), 10266 at
  15:00, ratio 4-28 - yet lost: 17 kills all game, never at their base, and the commander dies (19:27, 1527 out).
- **Enemy base as a target - tried four ways, reverted:** valued at the game (ours + theirs) with its defence as the
  seen threat, the judged threat, the judged threat with a win gate, and the peak enemy army ever seen. All four games
  weak (cmd_m51/53/55/58: army 918-1836 at 12:00) vs both without (m49/m56: 4212-5578): early base attacks of 4-13
  units at 1:46-8:17 spent the army before it grew - early on even the peak seen is small. Their base needs to be
  seen (scouting) before it can be judged; Fleas are at 0 since the per-cell scout survival.
- **Commander in builder safety (cmd_m60):** its build jobs are weighed like any builder's with its loss priced at the
  game; it survived the game (4 retreats). The game was lost to a single lab: one factory all game (0:50) with 12-13
  builders, income 21-23 M/s and the bank at 1100-1400 from minute 10; the army collapsed at 11-14 (Rogues, Grunts,
  Thuds). A second lab scored 34-637 builder-ms per metal vs extractors 57-173 and towers 11-97 and lost every pick
  (winners: 2nd factory at a median 7:29, 94 of 103 games). Next: a factory is valued only by the overflow it absorbs
  (~9 M/s here) - what it adds is army, and the army is what holds extractors and wins fights. Value production
  capacity by what its units are worth to us (the Production fight value of its output over the horizon), the same
  measure the lab's units are chosen by, instead of the overflow alone.
- **Second factory and the commander (cmd_m61-69):**
  - The factory choice returned the advanced lab whenever tech allowed it (2247-3620 metal, value -1154..-3378 at the
    builders' prices), so no second T1 factory came. It now competes on that value: 3-4 bot labs per game.
  - Commander risk: escape is getting out of the enemies' reach (at home the factory was 0 s away, risk 0 in a base
    fight); the commander draws all the fire in reach (the enemy shoots the game); no fights while it escapes.
    Deaths moved but remain (14:45, 14:05, 15:44): the last one walked 1194 out to a build job - the core picks the
    commander's jobs without risk; builder safety acts only once danger is there. Correction: the job pick already weighs
    the site (CommanderTask -> CommWorth: P(death there) x the game); the risk is low where the danger is out of
    sight - a Mist outranges our sight, so a far site reads safe until it is seen. Next: the unseen part of the risk
    (CommFog) for the commander - players keep it within reach of the army and away from enemies (an enemy within 600
    only 4-9% of the time, replays.db comm), i.e. they treat unseen ground near the front as dangerous.
- **Commander deaths, continued (cmd_m71-81):** fixed in turn - the fight gain counted even if it dies; the redirect's
  safe job never held (50 redirects in 50 s 1242 out); ops pulled back on a revealed defence read from the first
  second (57227-90056) and relaunched fresh at the same group (~15 times in 40 s, 7586 lost to Levelers in a
  minute) - now the kill time gates it and pulled-back defences are remembered; the commander wasn't a defended asset
  and only raids could be recalled; the site risk counted the escape only, not the job. cmd_m75: commander alive at
  20:00, army 6060 at 17:00. Still the pattern in most games: the commander dies 1400-1800 out to Thuds / Mists,
  artillery that outranges our sight - the unseen danger (CommFog places it at their base). Next, in order: the
  unseen artillery around the front (where enemies were last seen, not their base); the composition against
  Levelers (130 Pawns lost to splash in cmd_m75).
- **Unseen enemy placed with the seen ones (cmd_m83):** CommFog measures the hidden army's distance from the known enemy
  nearest the spot (was their base). Kills/losses 78/79, the best trade yet; the commander died at home at 14:00 in a
  base overrun (15 Grunts + 7 Rogues; the army 500 away, strength 84 vs 25) - every safe place was in the fight. Next:
  the escape goes away from the danger (behind the army), not to the nearest factory when the factory is the fight.
- **Commander deaths, tallied (20 games, cmd_m33-85):** all at 12-19 min, mostly 13-15; killers Thud 10, Leveler 10,
  Raider 7, Rogue 3, Mist 3, Grunt 2; half near base (<650), half far out (>1000). One cause, many routes: BARb's main
  push of splash units (Thuds, Levelers) arrives at 13-15 min and the commander is in it wherever it stands.
  Escape-to-the-army (guard a soldier) took it to the front - reverted. Next: answer the push itself - see it coming
  (its direction and strength from the last-seen enemies) and meet it with the army and towers before it reaches the
  base, while the commander steps back from its path; and stop massing Pawns into splash (130 lost to Levelers).
- **Pawns into splash (cmd_m75 minutes 15-17):** Production scored Pawn 0.36-0.47 per metal vs Warrior 0.24-0.29, Hammer
  0.17-0.21, Rocko 0.11-0.14 against a mix with Levelers - the Pawn wins on dodging (enemy hit chance 0.41-0.52, as if
  it moves at top speed under fire), yet Levelers killed 130 Pawns. The dodge term also rests on a measurement (Hammer/
  Rocko 15-28% hits on fast raiders), so it is real for raiders on the move; whether massed Pawns in a fight move like
  that isn't knowable from unit facts. Next: measure each of our types' hit rate taken from each enemy type live in
  this game (the damage events), and let it replace the modelled HitChance once there are hits to count. Live game
  data, not a replay table. Script blindness to add to SCRIPT_SIGHT.md: per-shot hit/miss by attacker and victim type.
- **Live trade (committed c87b9db) and the conversion gap:** unit choice corrected by each type's live damage dealt /
  taken (Pawns x0.13 vs Levelers): the lab builds Warriors and Hammers; two games (cmd_m89, cmd_m92) with the
  commander alive at 20:00, army 14080 / 10102 (winners 12967), ratio 3-17x - both lost on points: BARb's buildings
  29343-29651 vs ours 850-1720 and its metal income 87-154/s vs ours 20-22 (winners ~37). The army never ends the game.
  Enemy base as a target, now six games with every gate tried (seen / judged / peak / win gate / their commander):
  all six weaker than the build without it - reverted for good. A base we can't see can't be judged; the army needs
  to see it (scouting, or the army's own advance as a scout) and our late economy must grow past ~20 M/s.
- **Idle army holding the most exposed producers - tried two ways, reverted (cmd_m96, cmd_m98):** at the most exposed
  producer the army went forward and was destroyed by minute 14; gated by "we win there" both games still collapsed
  (army 0 by 12-14, extractors to 0-1). The committed build (c87b9db) stays the best: army 10102-14080 at 20:00,
  commander alive. Its open gaps: raiders kill our buildings late (41 in minutes 16-19) while the army waits at home;
  our metal income stalls at ~20/s (winners ~37, BARb 87-154); the army never ends the game.
- **Inherited constant removed - unit-target reclaim (cmd_m99/m100):** every reclaim of a unit (stuck or unfinished
  ones of ours) carried a fixed cost {1000, 0} and 0 s of reclaim time, so it read 1000 metal for nothing and builders
  reclaimed 1352 times in minutes 10-16 while extractors stalled at 11-12. Now its metal x build progress, its build
  time x progress at our reclaim speed. Extractor picks 193 -> 890, extractors 22-23 at 10-12 min (winners 26.6),
  metal income 44-46 (was 27). Lost: the commander died at 14:08, 1116 out, a Gator beside it.
- **Commander at base (cmd_m102):** with the redirect's safe job held, the commander still died at base (17:52, a Pyro):
  its safe job was guarding a factory 303 from base, inside the base fight. Cause in the scoring of safe places:
  a spot's risk uses EscapeTime = the walk to the nearest factory, so a factory in the fight reads as the best
  escape and a quiet structure far from it reads dangerous. Next: escape = leaving the reaching enemies' range
  (their longest range over our speed, from where they are), not reaching a factory.
- **Ops keep the launch's catch test (cmd_m104/m106):** the army (48-51) followed one fleeing unit to their base while
  their push took ours and the commander; a running op now ends when its target is out of reach and moving away at
  least as fast as the squad. cmd_m106: commander alive at 20:00, army 8046 at 12:00 and 11669 at 18:00 (ratio up
  to 11.5) - lost on points: extractors 22 -> 7 from minute 12 to 18 (raids), their buildings 33231 vs ours 2255.
  Open: the late extractor erosion and the army that never ends the game.
- **Catch share in unit power - reverted (cmd_m108):** multiplying every unit's power by the share of the enemy it can
  catch pushed the lab back to Pawns (35, the fastest bot) and Levelers wiped the army at minute 12 (6304 lost).
  Catching raiders is a separate job from holding the fight: it needs its own (fast) units valued by the raids they
  stop - towers, or a vehicle answer - not a factor on the main army's choice.
- **Raider hunters as a production job - reverted (cmd_m110):** valued by the measured raid loss rate x catch share x
  win chance, shared among hunters: 24 of 69 units went to it, mostly Fleas and Pawns (fast and weak), the army was
  2701 at 10:00 and the game lost at 11:49. Command has no hunting role (a squad moves at its slowest), so hunters
  built were spent as weak fighters. A raid answer needs both: a unit that wins against the raider class and catches
  it, and a separate squad for it. Until then towers (covered producers live 1240-5572 s vs 171-308 uncovered).
- **Why the strong army sits idle (cmd_m111, skip log):** a raid spot is worth one extractor (~750) and its defence
  counts every enemy that can reach the squad on its way (40-67 of our ~100): every raid read -2000..-4000. Valuing
  the enemies on the way as gain too (cmd_m113) launched 22 raids from early on and the army never grew (518 at 12:00)
  - reverted. The mismatch is real but the cure has to be the defence side: what fights the squad on a long walk is
  not their whole army (it can't be everywhere), and an early raid must not trade the army's growth for one spot.
  Pattern of the last ten tries: targeted fixes of inconsistencies held; every change that adds aggression or a new
  role regressed in its first game. Single games vary widely - changes of that kind need several games each.
- **Raid defence sampled along the path (cmd_m115 g00):** an enemy counts where it can reach the path by the time the
  squad is there (now / half way / target) instead of Cover(squad, whole walk). Armada vs Cortex: commander alive,
  army 12796 at 20:00 (ratio 14.5), extractors 20 at 12:00, our buildings 4535 at 20:00 (baseline 850-2255), 13 raids
  without an early bleed; points loss (their buildings 28429). Note for testing: `--games 2` swaps seats - g01 had
  Anarva as Cortex (a different matchup: 139 raids, 125 pulled back). Compare like with like by repeating
  `--games 1` runs.
- **The real trade (cmd_m116, 35-minute cap, ended 19:11 with the commander):** damage taken 133978 vs dealt 59937
  (0.45), units killed 29 vs lost 208. The Director's ratio (2-17 in strong games) compares our army with the enemy
  army in sight, so it flatters us whenever theirs is unseen; the harness dmg_out/dmg_in is the honest yardstick.
  The gap to close is the trade itself (how and where our army fights), before conversion or scoring.
- **Their commander (cmd_m118 damage log, cmd_m120 test):** BARb's commander dealt 91731 damage to our Pawns in one game,
  more than all other enemies together - it fights at the front, and its death would end the game. Valued at the game
  when all our free strength beat its defence: 7 ops went for it, it survived, trade 0.33, lost at 14:01 - reverted.
  Its threat (D-gun, 3700 hp) is underrated by the generic threat number; the live trade per enemy type (damage it
  deals us / damage we deal it) is the honest measure of what it takes, and the next thing to wire into its defence.
- **Live enemy threat (cmd_m122) - reverted:** each enemy type's threat x sqrt of its live trade against us over the
  average made every defence larger; the army avoided fights, the base fell, lost at 11:35 (trade 0.37). The tallies
  stay exposed (AiDamageFrom/To). Of the last 20 tries, the changes that held were fixes of inconsistent or inherited
  logic (reclaim 1000, keep vs launch tests, rez pool, escape time); every change of how bold the army is regressed.
- **Fire order by dps per remaining health (cmd_m124, cmd_m125, two like-for-like games):** units shoot the armed enemy
  in reach with the most dps per health left (Lanchester's order), buildings after; was metal value per health.
  Trade 0.85 and 0.95 (the five games before: 0.45-0.89), commander alive in both, army 5846 / 13390 at 20:00 -
  both points losses (their buildings 27465-31728 vs ours 3605-4072). The trade is now near even; the economy gap
  (our extractors fall to 7-9 by 20:00, their income 87-239/s) decides the points.
- **Towers not one at a time - reverted (cmd_m127/m128):** 29 of 38 producers were lost uncovered (covered live 1364 s
  vs 152 s, cmd_m125), so the one-order-at-a-time tower gate was dropped: two games, trade 0.49 / 0.47 (the build
  before: 0.85 / 0.95), the first lost at 16:30 with 2 extractors at 8:00; towers 5 / 16. Builders on towers are
  builders off extractors early; the tower rate needs the builder's time weighed, not just the site's value.
- **Tech 2 (cmd_m129-m132) - reverted:** BARb's income runs 87-239/s on upgraded extractors, ours 20-40; we never build
  the advanced lab. Its tech gate wants the lab's cost banked (it costs more than our whole storage) or moho payback
  under the next extractor's (always 28 s, raided spots reopen). Affordability over the build time and the moho
  upgrades in the factory value: the gate passed once (payback 68 s vs horizon 153 s) but no advanced lab was built,
  and the two games traded 0.63 / 0.51 (vs 0.85 / 0.95) - reverted. The core's factory job ranks the lab by
  build-power value only (negative), so even an approved T2 lab loses every builder pick: the core needs the same
  upgrade value the script computes.
- **Tech 2, second try (cmd_m133-m135) - reverted:** upgrade value shared by the factory choice, the tech gate
  (affordability over the build) and the factory job (AiTaskAdded sets its value). The gate approved the advanced lab
  once, but no tier-2 factory job was ever created, so nothing carried the value and no lab was built: the step from
  "allowed" to an enqueued factory job (core FactoryManager / AiIsSwitchTime) is where T2 stops. Next: trace that step.
  Also learned: cmd_m131/m132 (no lab built either) traded 0.51-0.63 vs 0.85-0.95 for the same effective behaviour -
  single-game variance is that wide.
- **Tech 2 path wired end to end (cmd_m136):** our tech decision names the next-tier lab itself (NextTierLab: our
  constructors' build options) for both the switch and the factory choice (was BARb's config pick, never higher tier);
  the factory value and the factory job carry the extractor-upgrade value; affordability is judged over the build.
  The gate still answers "not yet": moho payback 154-179 s vs the next extractor's 28 s, and the surplus doesn't cover
  the lab during its build. With the gate closed play is unchanged. The decision now rests on that return-rate
  comparison: whether the next extractor's 28 s should count its measured short life (uncovered producers live
  ~150 s) - an extractor that dies before it pays twice isn't the better investment.
- **Other maps, same build (Armada vs Cortex):** Gasbag Grabens lost at 15:50 (trade 0.45, commander dead), Feast of
  Hades lost at 17:52 (trade 0.51, commander dead) with the winners' economy (26 extractors, 53 M/s at 12:00) and an
  army of 15456 at 16:00. The gaps are not Canis's: the fights lose ~2:1 and the commander dies when the fighting
  reaches it. Those two decide every game; economy and army size are no longer the gap.
- **Trade from live damage (cmd_m138/m139) - reverted:** Assess::trade = (killed + owned metal) / (lost + owned metal)
  reads ~0.8-1.0 while the damage exchange runs 0.45-0.89 - the prior (all we own) swamps the evidence. Replaced by
  damage dealt / taken from the per-type tallies shrunk by our army's health: two weak games (lost at 16:00; economy
  to 0 extractors by 16:00). The tallies are biased: damage from unseen attackers ('?') isn't counted, so the AI read
  1.6 while the real exchange was 0.67. A trade input needs all damage taken (the harness's dmg_in counts it).
- **Honest trade, all damage counted (cmd_m140/m141) - reverted:** with all damage taken in the tally the AI read
  0.6-0.7 (honest) and both games were lost at 13:00 (trade 0.47 / 0.31). Knowing it loses fights, the army waited
  while BARb grew. The measurement is right; acting on it by caution alone doesn't win - the fights themselves must
  get better. Core fix kept (AiDamageFromAll = all damage taken).
- **Splash lanes and their commander's live threat (cmd_m143-m147) - both reverted:** lanes one enemy aoe apart:
  trades 0.53 / 0.53. Their commander dealt our Pawns 163168 in one game (cmd_m144); its threat scaled by its live
  trade alone took it off the top of the damage log, but the trade stayed 0.56 / 0.46 and both games were lost -
  Grunts, Gators and Rogues took its place. Every single lever moves the losses to the next enemy unit.
- **Game value = ours + theirs (cmd_m149/m150) - reverted:** pricing a lost game at what we own plus what we'd take
  (all commander risk tests, the last factory, a threatened commander): the commander still died (15:20, 19:26),
  trades 0.75 / 0.60. Its deaths are not a pricing question at the margin - the commander is in the fight because the
  fight comes to it (base pushes) or because its jobs are where the fighting is.
- **Against BARb as Armada (cmd_aa1, Canis):** lost at 13:13, trade 0.68, commander dead - the same failure as against
  Cortex and on the other maps. Across three maps and both BARb factions the two decisive gaps are the same: fights
  trade ~0.5-0.95 against us, and the commander dies when fighting reaches it (13-19 min).
- **Experiment - the commander never fights (cmd_nf1/nf2):** CommDefend off; the commander still died (17:10 at base,
  15:34 1228 out) with 0 fights. Its deaths aren't caused by its fight decisions: it is killed where it works when
  their army arrives. The answer is the army's: meet the push before it reaches the commander, or keep the commander
  where the army is between it and them.
- **Route-aware safe place (cmd_m152/m153) - reverted:** the commander's safe job scored on the risk half way as well
  as at the destination: trades 0.49 / 0.55, one economy collapse (army 0 at 20:00), one commander death at base.
- **Concentration kept (cmd_m155-157, #93):** stragglers join the squad's centre before fighting; trades 0.84 / 0.63 /
  0.77, no regression. **Combined build reverted (cmd_all1-4):** tech gate by return over life, raid value, choke line
  and turret by fight model together: 0 Flashes, no T2, up to 31 light lasers, economy collapsed (5-12 extractors).
- **What winners field (replays.db):** Canis winners by 12:00: 22.9 Flash, 21.7 Pawn, 8.2 Flea (fast raiders); Feast
  winners (mostly Cortex): 46.9 Gators. Defences: ~10-13 light lasers by 12-16 min plus heavy lasers, AA, mines -
  light lasers are what players build. The gap is the army: theirs fast raiders in numbers, ours slow Warriors/Hammers
  from a bot lab; the opener picks the bot lab by strength per metal, so the vehicle plant (Flash) never comes.
- **Raid value reverted (cmd_lab2-5, Canis, Armada vs Cortex).** Per-raider bound: 89/235 Fleas, economy gone. Marginal
  (shared open spots): 20/16 Fleas, trades 1.21 / 0.69, but extractors lost by 8:00 rose to 10 and 9 (vs 4 and 9 without:
  cmd_m155/156) and income fell to 14-16 M/s - production spent on raiders left our own spots unanswered. Extractors
  built by 4/8/12 min: ours 6-7 / 15-19 / 28-29 (cmd_m155/156) vs Canis winners' median 9 / 22 / 30 (replays.db): the
  earliest gap is the opening's expansion rate, before any raid.
- **Opening: extractor before lab, enemy lab by symmetry (op0-4, Canis, Armada vs Cortex).** The opener took the lab
  the moment it was affordable (28 s) and the first constructor a tower at 109 s against a lab-first raid estimate
  (99 s; BARb's first unit came at 2:00). Now an extractor the commander builds first is weighed (its yield until the
  lab's first constructor could reach it vs the lab's production lost), and the enemy's lab is expected when ours stood.
  Lab 59-97 s (winners ~61), first tower 207 s (winners ~217). Extractors built 4/8/12 min: 8/15/24 and 5/18/29 (before
  6-7/15-19/28-29; winners 9/22/30); income at 12:00 40 and 50 (before 41-45). Both lost: op3 on points, op4 by the
  commander's death at 12:28 with 25 extractors standing.
- **Commander fight exposure (op5-6):** P(death) at the target now counts the fight's time under fire plus the escape
  (escape alone let it fight Levelers 1561 out at stake-risk 36, op4). Both still lost with the commander dead, but
  after the army fight was lost: op6 defended the base against Thuds 759 out (stake 6260, trade 0.49), op5 had no
  army left by 16:00 (trade 0.30). The deaths follow the army's trade, which is the gap now (0.3-0.85 over op3-6).
- **Unit mix per enemy type (sp1-2):** a unit is valued by what it adds in a separate fight against each enemy type seen
  (WinShare saturates where a matchup is won); splash and hit chance weighted by the damage each enemy deals. Before:
  84-107 Pawns and nothing else (owner: "do you build anything else than fucking ticks?"); now Pawns, Maces,
  Centurions, Rocketeers, Flashes, Pincers, Stumpies (sp2, t2e-g). Income at 12:00 up to 58-65.
- **Tier 2 reaches the game (t2a-g).** Four blocks found in turn: (1) the gate compared against the next extractor and
  "banked" metal - production spends all income, so never; now the upgrades' return (producer life after the build /
  payback) against production's best value per metal; (2) producer life before any loss was the sum of all exposures
  (10575 s at 2:00 - lab from 2:00, army starved, t2a); now the mean age; (3) payback lacked the T2 constructor and
  the time until lab + constructor + upgrades stand; (4) factory.as also required FactoryValue > 0 (overflow it lets us
  spend), always negative for an advanced lab - the gate stood open 7 min with no lab (t2d/e). Now: advanced lab at
  9:23 / 11:57, first upgraded extractors 13:15 / 13:52, 6 and 3 by 15-18 min (t2f/g) - replays.db 1v1 winners: lab
  10%/50% at 8.4/12.7 min, first upgrade 9.8/14.8 min (107 winners, 34 ever upgrade). Both games lost (trade 0.52 /
  0.69), the commander dead at 18:32 and 15:33.
- **Where the army dies (t2e-g):** mostly within 1000 of our base after 12:00 (t2e: 13571 of ~15000), while ops lost
  ~1000 a game. Command sent every free unit to any defended target: all 66 units to a raid spot worth 614 at defence
  2.5, five times in 8 s (t2e 12:56). **Tried and reverted (tm1-2):** a unit joins an op only while its added gain beats
  its metal x time away / horizon - ops shrank to 1.1 units per raid and 5.6-8.9 per enemy op, but trades 0.43 / 0.64,
  income 12-20 at 8:00, both lost: units left out of ops get no defending orders, so the army only fought in smaller
  pieces. The gap is that idle units at home don't hold a position or gather; that needs a defence posture, not
  smaller ops. #60 (retreat at 50% health) checked: already live in the core (ShouldRetreat), config ignored.
- **Grouped reinforcements and commander walk-out, reverted (rf1-3, cs1-3).** Free units joined a running fight only as a
  group stronger than what can reach their path (waits 8-24 per game): trades 0.66 / 0.79 / 0.50 / 0.35 / 0.52 / 0.49,
  all lost - no change from ~0.55-0.6. The commander's "walk out of their reach" safe job fired 0 times in 3 games: its
  deaths came where it stood outside every known enemy's reach (Reaper at 823, an unseen attacker 2651 out, a
  Leveler at 318), i.e. from enemies not seen in time, not from a missing escape. Six games of the same code ranged
  0.35-0.79: single-game differences of this size are noise.
- **Radar (#99, owner raised it three times):** Brain::Radar values a radar by what it covers that isn't under radar
  (the commander at the game's value) x the unseen share of the enemy ((ours - seen) / total). rd1-3: 3-4 radars per game,
  first at 1:22 / 2:16 / 1:42 (1v1 winners: median 3.3 min, 5 by 12:00). Trades 0.56 / 0.55 / 0.60; rd3 the closest
  game yet (pts loss, army 5600 vs 6900 at 20:00, commander alive); rd1/rd2 commander dead at 202-415 from base.
  Facts gained: RadarRange, CloakCost, CloakCostMoving, DecloakDistance (gen_facts.py); CmdCloak bridged.
- **Commander home + cloak (ck1-3, #65/#99):** deaths at 13:56 / 19:30 / 18:00 (was 12-15), two at 194-226 from base
  (base overrun), trades 0.46 / 0.77 / 0.76; cloak used (risk 2-54 vs energy ~1 metal-eq/s). But unwatched-ground refusals
  (43-206) kept the commander off early extractors: 4 at 8:00 in ck2/ck3. Fixed: ground is known empty before the
  earliest enemy raid can arrive (Opening::raidArrive). Granularity (#101) added in the per-type fight value.
- **Batch bt1-3** (commander known-empty ground before raids, upgrade constructors within life, anti-nuke after a
  silo could exist, granularity #101): trades 0.45 / 0.94 / 0.49; bt2 the closest yet (pts loss, army 7203 vs 7641 at
  20:00, commander alive); bt1/bt3 lost at 12:00 (commander at 1247 and 168). No anti-nuke built (was 14 picks at 13 min).
  No T2 lab in any of the three. 4 extractors at 4:00 in all three: the opener now takes a third extractor first (spot 49,
  ~20 s path detour on Canis) and the lab stands at 86-101 s.
- **Upgrade assists (#102, owner):** the core refused extra builders on any job its current build power finishes within
  BARb's goal build time (config constant) - no T1 constructor ever joined a T2 extractor upgrade. Removed; the join value
  (W/B - W/(B+b) at the job's yield) decides. An upgrade's yield is now the extra over the extractor it replaces (was its
  whole output, ~4/3 too much).
- **Tier 2, staggered upgrades at all build power (as1-6):** as1-3 (before) never opened: the payback counted all n
  upgrades by one constructor before any earned (1251-1820 s). Now upgrade k earns from k x tau, tau at all our build
  power (#102 assists). as4-6: gate opens again, labs at - / 14:56 / 7:34, still no upgrade by the end; all lost (0.82 /
  0.75 / 0.43). as6: income 75.6 at 12:00 (our highest) with an army of 162. **Next:** ProducerLife is floored by
  Horizon() (the earliest the enemy could take all we own), which is huge early: the gate read 36x vs the army's 24x and
  opened at 1:48 (as4). The floor must not make an early life look long.
- **Tier 2 on measured life (ml1-3, mu1-3):** the tech gate uses the producer life measured in this game (exposure /
  losses, or mean age), not floored by Horizon(): it opens at 3.8-5.1 min, labs at 9:34-12:39, first upgrades 13:31 and
  15:23 (mu2/mu3) - replays.db 1v1 winners: lab median 12.7 min, first upgrade median 14.8. Upgrade-spot rejections are
  logged ([ANV-MEXUP]). All games still lost (trades 0.38-0.64): T2 timing now matches the winners; the army's fights don't.
- **Units fight what is in reach (fr1-3):** Command moved squads with plain moves; units with an enemy in reach didn't
  fire in 20-35% of contact samples (mostly Pawns beside Gators on group moves: forward-arc weapons can't shoot what
  they walk past; [ANV-IDLE], id1). Now a unit with a visible enemy it can hit attacks the one with the most damage per
  remaining health (retreats excepted). Trades **1.23** / 0.92 / 0.75 - the first above 1; fr1 army 10685 vs 4590 and
  fr2 6909 vs 6341 at 20:00, commander alive in both, but both lost on points: their buildings 37785 / 28174 vs ours
  3968 / 2990. The stronger army never pressed their economy. Next: attack when ahead.
- **Square-law defence memory (sd1-3):** a pull-back's revealed defence is S x sqrt(lost/killed) (square law, as
  FightGain prices loss) and is forgotten when the place is in sight again; max skip defence 23-370 (was 34795, fr1).
  Trades 0.78 / 0.97 / 0.78, armies near even at 20:00 (5543 vs 6141, 5747 vs 6711), but extractors fall 10-12 -> 3 and
  buildings 1065-3880 vs 28-29k: the loss is now our economy, not the army.
- **Towers at raided extractors (tw1-3):** the core skipped every non-urgent job where enemy influence was negative, so
  tower orders at raided extractors stood untaken (up to 139 s) and were replaced unbuilt. Lifted for defence jobs (the
  builder's risk is weighed by builder safety). Towers by 8/12 min: 4/7, 2/3, 3/4 (was 1/4, sd3; winners 6.2 by 8:00).
  Trades 0.64 / 0.42 / 0.62, all lost; extractors still fall (lost 14-23 per game).
- **Path-length opener (pl1-3):** the commander's walks are priced by the engine's path length (bridged AiPathLength);
  the lab at 60-61 s (winners ~61) in two of three. pl3: 25 extractors and 50.8 M/s at 12:00, army 2x BARb's at 20:00
  (17186 vs 8315) yet lost on points (buildings 5085 vs 28810): "army idle while stronger" minutes 12-20.
- **Fight gain by the square law (sq1-3):** FightGain read WinShare S/(S+D) as a win probability - a squad 5.5x the
  defence carried a 15% chance of losing everything and pulled back from undefended raid spots. Now the stronger side
  wins losing metal x (D/S)^2, the weaker loses all and kills (S/D)^2. Army idle while stronger: 1 minute per game (was 9).
  sq2 the closest yet: trade 0.99, 97 M/s at 16:00, buildings 15820 vs 29276, army 7314 vs 8200 (pts loss). Pull-backs
  still 54-103 per game.
- **Outranged units close or leave, reverted (or1-3):** a unit inside a visible enemy's reach but out of its own
  closed on it if faster, else left its reach. Outranged hits 5-14%, standing still under fire 9-12% of contacts
  (before 5-23% / 5-15%): no measurable change; trades 0.83 / 0.52 / 0.87, all lost (or1 buildings 10850 vs 24830).
- **Early army gap (replays.db, 107 1v1 winners):** army 602 / 1110 / 2010 at 4 / 6 / 8 min vs ours 108-267 / 270-324
  / 486-810; income 19 / 31 / 41 vs ~10 / 16-23 / 29-33. Winners lose ~2 extractors by 12:00 (ours 14-23); only 40% of
  theirs have a tower within 400 - the army holds them. Their commanders REPAIR (assist) 33-39% of minutes 1-5.
- **Commander assists the lab, reverted (ca1-3):** valued at its build power x the lab's metal per build-second, capped
  by spare metal, x production's value per metal. It took the commander off expansion (3-4 extractors at 4:00), all lost
  at 13-17 min, commander dead in all three. Assisting only pays with the income to feed it; ours is half the winners'.
- **Opener: extractor-first charged the simulated lab delay (ob1-6):** the lab now stands at 50-67 s (was 60-119);
  all three full games lost (trades 0.6 / 0.52 / 0.89), 3-6 extractors at 4:00 (winners 9).
- **Start position (st0-1):** Canis winners stand at the centre of a triangle of three spots 127-179 away (e.g.
  (2525,5854), (1634,5323)) and build them at 9/16/23 s; our candidates (cluster averages of 4-5 spots) never included
  it, and we chose (2464,5696), 51 from one spot and 248 from the next. Each spot's triangle with its two nearest is now a
  candidate: (2528,5877) scores 132244 vs 128689, and the pick became (1627,5323) - a winners' start. But from there the
  opener builds one extractor, a solar and the lab: the extractor-first test compares "extractor then lab" with "lab
  now" and the extractor's energy makes the lab wait; winners build extractor x3, solar x2, then the lab (~61 s). Next:
  weigh short sequences (extractor, plant, lab), not single steps.
- **Opener sequences, reverted (st2-5):** trying extractor -> plant -> lab in the extractor-first test left one extractor
  before the lab; charging the lab's delay only past the earliest raid gave three commander extractors but 30 s apart
  (13 / 43 / 77 s) and the lab at 101-105 s, and moved the start pick to (2400,6000) with 300-380 walks between spots.
  Income at 4:00 9.9 either way (winners 19). The opener's single-step tests interact with the start valuation; a
  short-sequence plan (the retired rollout planner) is the next approach, not more single-step terms.
- **Bounded opening plan search, reverted (sp1-4):** before the lab, every plan of up to three steps (the three nearest
  extractors by path, energy plants) then the lab, scored by the plan value. Re-planned each step, the lab never came
  (8 extractors and 16-20 M/s by 4:00 - the winners' income - but no lab, no army); committed to the taken plan, four
  extractors then the lab at ~134 s (worse than the committed opener's lab at ~52 s). The plan value counts resources
  gathered and nothing of the army needed by the earliest raid, so more extractors always beat the lab. The opener
  plan value must count the army the raid needs (#41 just in time) before a sequence search can help.
- **#103 raid term (dr1-4):** producers beyond the commander's defence reach (its speed x the producer's health over a
  raider's dps + its range) meet the raid with only the lab's units. Start picks: the two triangle centres Canis
  winners use ((1627,5323), (2528,5877)). The re-applied plan search still chose four extractors and the lab at ~108 s
  (these spots are within reach, so the term charges nothing): planner dropped again, the term kept. What stops
  players at three extractors is the army needed by the first raid, not losses beyond reach.
- **Lab only once energy covers its draw, reverted (en1-5):** 4-minute checks looked better (13.9-15.7 M/s, 6-8
  extractors, 82-84 E/s at 2:00), but in full games the lab stood at 75-87 s and extractors at 4:00 were 2-4; trades
  0.72 / 0.59 / 0.56, 17-22 extractors lost, all lost; the checklist's first gap became "no factory at minute 1". Winners
  have both by minute 1 (the lab and 79 E/s): with 2-3 extractors and two solars before the lab, which our single-step
  opener can't reach without the army-by-raid term (#103/#41).
- **Constructor queue in the extractor-first gain, reverted (cq1-2):** charging each spot the wait for every open spot
  nearer the lab made far spots look most valuable: the commander walked off, no lab by 4:00 (2-3 extractors, 5 M/s).
- **First lab by plan value (vehicle plant), reverted (vp1-5):** choosing the lab by the plan value (constructor speed in
  TailGrowth) picked the vehicle plant (armcv walks 54 vs 36). Army at 4:00 doubled (330-361) but extractors stayed 1-6
  through 12:00, income 4-23, all three lost at 17-19 min with the commander dead (trades 0.69 / 0.56 / 0.63): the
  constructors didn't expand faster in play, and production went to Rovers, Flashes and mine layers.
- **Commander division of labour, reverted (dv1-2, #105):** on a walk-dominated job (walk > its build time) with a
  constructor around and energy short, the commander built the best plant at base instead. Triggered 3-6 times, but
  3 extractors and ~8 M/s at 4:00 (no change): the first constructor came at 111-128 s, so there was little to divide.
  The constructor timing itself (the lab's first products) comes before the division.
- **Commander near base by comparative advantage, reverted (dv3-4, #105):** walk-dominated jobs left to constructors,
  the commander on base energy or assisting the lab (11-13 times a game). No change: 3-4 extractors and 8-10 M/s at
  4:00, 8-9 units. dv4 had four constructors by 142 s and still 4 extractors by 4:00 - the constructors don't expand
  (their picks go to radar, towers, winds). The constructor job choice is the next piece of #105.
- **Radar from the earliest raid (rr1-5):** nothing hidden can be near before the earliest enemy raid can arrive, so a
  radar is ordered only when it would stand by then. First radar 152-197 s (was 80-136 s; winners' median ~198 s,
  replays.db). Full games rr3-5: trades 0.77 / 0.82 / 0.79, all lost at 17-18 min with the commander dead near base;
  rr5 reached 26 extractors and 54.6 M/s at 12:00, 89 at 16:00. Kept (timing matches the replays, no regression).
- **Both halves of the division of labour together, reverted (cd1-7, #105):** constructors redirected from jobs that
  cost them relatively more than the commander to the nearest open extractor; the commander kept at base on energy or
  the lab assist. 4-minute checks: 11-13 units (was 8-9), 6 winds, but 3-4 extractors; full games cd5-7: extractors
  1-7 all game, trades 0.63 / 0.36 / 0.39, all lost (12, 15 min, pts). The redirect enqueued extractor jobs at the
  nearest open spot regardless of whether it could be held; outer spots died (10-18 lost) and income never grew.
- **Plan over within-reach spots and plants, reverted (nr1-2):** restricting the commander's pre-lab plan to spots
  within its build reach plus plants brought back "energy forever": solar after solar, no lab by 4:00 (re-planned each
  step, "one more plant then the lab" always beat "the lab now"), and the start moved to a corner. The plan value
  rates any producer before the lab above the lab: it must count what the lab's units are worth by when they are
  needed (#103/#41) before any search over it can work - the core of the #105 design.
- **Committed within-reach opening plan, reverted (nr3-9):** with the plan taken followed and the pool limited to spots
  where the walk is shorter than the build (+ plants), the commander builds three extractors at 13/35/48 s and one solar,
  the lab at 69-97 s. Full games: trades 0.52 / 0.66 / 0.63, all lost; nr7 29 extractors and 57.7 M/s at 12:00 (pts loss).
  4:00 income still 8-10: the first minute isn't where the 4-minute gap is.
- **Replay walk-through (winner d346036b, Canis) vs ours (rr5):** their lab makes 2-3 constructors then a Tick about every
  3 s; constructors claim 10 extractors at 700-1660 from start by 4:54 with towers/radar forward; 165 E/s at 2:00. Our
  lab made 7 constructors by 4:18 and almost no army (54-108), constructors claim <1 extractor each.
- **Army composition vs players (28 Armada-vs-Cortex 1v1 winners, faction from the commander):** metal per game
  559 / 2251 / 4590 / 6478 by 0-4 / 4-8 / 8-12 / 12-16 min vs ours 233 / 1180 / 3949 / 4841. Theirs: Pawn/Rover/Flash
  early, Flash 42% at 4-8, Stumpy 25-32% and air from 8 min. Ours: Centurion 61-72% from 4 min (speed 45 - catches
  nothing). Per-type fight value dropped the speed/reach factor: next fix.
- **Reach factor in the per-type value, reverted (rc0-3):** each unit counted against an enemy type only by its speed
  over theirs. From a bot lab alone that means 100% Pawns (rc1-3), trades 0.77 / 0.67 / 0.30, all lost at 17-18 min
  with the commander dead. The winners' mix (Flash, Stumpy, air) needs a vehicle plant and air, so composition and
  factory choice move together.

## State at the end of 2026-11-26

Kept: fights (in-reach fire, square-law pricing, decaying revealed defence), radar timed to the earliest raid, towers
at raided extractors, tier 2 by measured return with assisted upgrades, the commander's watched-ground rule and cloak,
granularity and per-type unit value, path-length walks in the opener, triangle start candidates. No 1v1 win yet:
the first four minutes are at half the winners' income and army, and extractors are lost from minute 6. What helped
and what didn't is consolidated at the top of CLAUDE.md; the opening design is on issue #105.
- **Constructors on non-extractor jobs counted as spare, reverted (cv1-5):** the lab made 4 constructors instead of 7
  and 11-15 Pawns by 5:00 (army 324-648 at 4:00, was 54-270), extractors lost 10-13 (was 14-23); but with 2-4
  constructors by 8:00 that still don't claim extractors, extractors stayed 2-11 and income 6-37; trades 0.80 / 0.63 /
  0.78, all lost at 18-19 min with the commander dead. Fewer constructors pay only if each claims extractors: the
  constructors' job choice has to change with it (#105).
- **Spare-constructor count + constructor redirect to extractors together, reverted (cj0-3):** 53-59 redirects a game,
  army 270-540 at 4:00, but extractors 3-13 and 14-17 lost, income up to ~26; trades 0.46 / 0.85 / 0.54, all lost with
  the commander dead. Even together, redirected constructors take the nearest open spot on our side whether it can be
  held; the winners' constructors claim far spots under the cover of a Tick swarm and forward towers/radar. Holding the
  spots (what makes a far extractor worth claiming) is the missing part of #105.
- **Army measured against winners (#106):** replay analyzer now logs squads and the alive army; 6 Armada-beat-Cortex
  replays vs ours: winners 14-22 combat units at 6:00 (ours 5), singles spread early then one main squad that mostly
  stands in its own half; main squad Rover/Pawn early, Flash/Pawn 6-10 min, Mace/Stumpy from 10. Details on #106.
- **Hold state (hd1-4, #106):** free units stand at the median point of our extractors and the base (least summed
  distance), not the base centre. Trades 0.67 / 0.83 / 0.97, commander alive in 2 of 3 (0 of the last 6), extractors lost
  12-19; all lost (18 min, pts, pts). Kept: the structure players use; the early army is still too small to hold much.
- **Hold + constructors on non-extractor jobs counted as spare (hc1-3):** trades 1.04 / 0.89 / 0.91 (best set average,
  ~0.95), combat units at 6:00 9 / 17 / 8 (was 5; winners 14-22), commander alive in 2 of 3. Lost on points twice
  (buildings 1467 / 1730 vs 30726 / 32476) and once at 13:00: extractors still fall (4-15 held, 12-19 lost) and our
  buildings are a tenth of BARb's. Kept. Next: what the buildings gap is made of.
- **In-fight defence by the square law's inversion (df1-3):** D = S x sqrt(lost / metal sent), independent of kills
  (lost/killed read 448-491 in the first seconds: 205 launches pulled back 1-2 s later in hc2). Pull-backs 21 / 15 / 33
  per game, largest defence pulled back from 50 / 91 / 26; **commander alive in all three** (first full set); trades
  0.76 / 0.77 / 0.92, df3 killed 119 units for 93. All lost on points: BARb's buildings 20-37k vs ours ~1k (#107).
- **Enemy buildings over the horizon (#107), reverted (ev1-6):** valued as ours (yield over the horizon, factories by
  their production) the army hit BARb's economy (their buildings 14-18k at the end, was 20-37k) but over-committed:
  trades 0.46 / 0.64 / 0.67; with our losses also valued over the horizon (metal + share of income/army) 0.46 / 0.62 /
  0.46, economy collapsing in ev4. The principle holds; our fight estimate can't carry a higher stake yet - more value
  means more fights we can't win. Kept: extractors valued at the metal of their own spot, not the map average (owner:
  "different metal spots have different values"), in the enemy value, raid loss and threatened-producer value.
- **Per-fight range gap and splash vs measured squad spacing, reverted (fs1-3, #108):** both sides' power computed
  against the units actually at the fight (SurfPower with the squad's median nearest-neighbour spacing). The army got
  far more cautious (206-591 skipped fights a game, 31-82 pull-backs) and traded worse: 0.57 / 0.50 / 0.64 against
  0.76-0.92 committed. The model's numbers are not calibrated to what fights actually cost: the next step is to check
  the per-fight estimate against measured fight outcomes ([ANV-FIGHT] lost vs killed per op) before it decides.
- **Owner's game fixes on Comet Catcher (cc1-2):** no lab/builder energy waits, energy planned for lulls, one energy price
  for plants, radar warning value, T2 lab job carries the gate's return, spare-constructor rule reverted. cc2: no energy
  stall, 18 advanced solars, 4 radars, T2 lab 13:03, extractors 24 and 66 M/s at 12:00 (the owner's game: 8-10 and 20).
  cc1: raided from the start, extractors 2-5, energy stalls at 4 and 16 min. Both lost on points (buildings 0.5-11k vs
  34-40k); trades 0.63 / 0.61. Next: Defend (answer raids, #106) and towers at our far extractors (BARb's 13.5k defence).
- **Detachments and caretakers (df4-5, Comet Catcher, Armada vs Cortex):** threats are weighed with no free units (the
  whole army out on a raid never looked at Grunts at our extractors) and answered by the nearest units detached from
  lower-value ops; caretakers offered whenever none is queued and valued by the builders (BARb's quota built 0 all game).
  df4: 13 detachments, 1 lab 0 caretakers, bank 1068-1399, army 367 vs 2894 at 12:00, lost at 15:25. df5: 97 detachments,
  10 caretakers, army 4195 vs 6055 at 20:00, kills 114/145, points loss; but 43 extractors lost, metal 52 -> 18 M/s from
  12 to 20 min (BARb 40 -> 105). Next: towers at raided extractors.
- **Constructor value bounded by the horizon (sw5-6):** yield x work/2 summed every free spot was quadratic in the spot
  count (22597 vs a Pawn's 183 at 2:00); now the claim schedule V(N+1)-V(N) within the horizon (500-640). Constructors
  still win (ratio 1.9-4.8 vs Pawn 1.4-3.0) because the fighter's value is the marginal WinShare of one global battle:
  behind (12 vs 236), one Pawn adds ~0.009 of the stake. Raids are local fights against single raiders; the fighter is
  worth the raid losses it stops - next. Swing at 4:00 both runs: metal 6.6-8.9 vs 18.1, damage share 0.13-0.22.
- **Fighter value per enemy group (sw7):** each seen enemy group (single linkage within weapon range) is a fight with
  stake dps x H x our producers' metal/hp; the larger of that and the global fight stands. sw7: BARb's seen units were
  one group, so no change (groups 73-93 vs per-type 113-144). Swing moved to 3:00 on buildings (820 vs 1430) with metal
  income equal (11.2): we bank 808 vs 580 at 1:00 and 507 vs 142 at 3:00 - BARb's commander spends ~600 in the first
  minute (2 extractors + 3 solars), ours ~370 (2 + 2).
- **Losses fed back (fb1, owner: "ignores losses? is there no feedback loop?"):** a claimed extractor yields until the
  horizon or its measured life (no floor); the producer metal lost per second, over the horizon, joins the stake an
  army defends. fb1: metal 15.8 = BARb at 4:00, 68.6 vs 43.3 at 12:00 (best yet); but bank 2643 vs 1 and army 1966 vs
  5330 at 12:00; army 11844 vs 7685 at 20:00 with kills 22/141 - it doesn't engage. Points loss.
- **One defence for launch and continuation (fb2):** the running op read Cover(squad, whole walk) - 16.5 where launch read
  7.5 for the same spot: launch/pull-back every update, 24-30 units idle. Now the launch terms. Pull-backs 37 -> 11, the
  army raids (28 units at 8:00) - but constructors walked 3400-4570 out and died (399 extractor picks, 5 built).
- **Producer job value capped by measured life (fb3):** the core's extractor/plant value runs to the horizon or the
  measured producer life x the spot's keep against our producers' mean keep (SetProducerLife). fb3: 40 extractors, 3
  constructor deaths, metal 57.1 vs 38.9 at 12:00 and the bank spent; but army 1188 vs 5745 - lost at 14:00.
- **Reverted: unseen enemy army from its estimated economy (fb4).** Earned (estimated income integrated) - killed -
  buildings at our static per extractor read 60-113k strength against BARb's real 5-12k army metal: unscouted spots
  count as possibly theirs and integrate into an army that doesn't exist; fighters looked useless against it, the
  bank sat at 1030-1403. The unseen army needs sight (scouting), not a prior.
- **Scouting was zeroed by a dictionary read (sc1-3):** a missing key leaves the out value undefined - CellSurvival read
  sent = died = the cell's z (2800, 560), survival 0, so no scout ever had value (0 scouts all game, fb3; we saw 50-56% of
  BARb's army). Every unguarded `get` (20, incl. Production's per-type unit counts, caretaker use, unit facts) now checks
  the return. sc3: cellSurv 1.00, 4 scouts out by 3:00. Rule added to CLAUDE.md: end a game at the swing (tools/swing.py).
- **Sight after the scout fix (sc4):** enemy army known 3836 vs real 4226 at 12:00 (fb3: 3195 vs 5745). Lost at 19:00.
  The gap stays the opening: metal 8.9 vs 18.1 at 4:00 - our 7 extractors by 3:12 die to the first Gators (1:43 on),
  BARb towers its own from 2:06. swing.py now counts energy as a gap only when our bank is empty and theirs isn't.
- **it1 -> it2:** a boost (assisting the lab) ended only when energy bound; the first constructor boosted 37 s instead of claiming. Now it ends on any better non-boost pick: first constructor's extractor at 107 s (was 157), the 2:00 swing gone; next swing 3:00 army 162 vs 386.
- **Fighter valued against the enemy at its ready time (it3):** measured growth of the strongest enemy surface strength seen x (build + walk). it3 stopped at 2:00 on buildings 565 vs 640 (one solar; the opening varies by seconds run to run) before any growth was measured (grow 1.00) - not yet judged.
- **fg1 (full game, all of today):** ready-time growth 1.02-1.07 (small). The lab swung to the army: 91 Pawns, 6
  constructors; army 2104 vs 2938 at 12:00 (fb3: 1188 vs 5745) but metal 6.6 vs 15.8 at 4:00 and 20.4 vs 55.5 at 12:00,
  banks 1000-1500 unspent from 12:00. Points loss. Between fb3 and fg1 the same lab choice (constructor vs fighter) swings
  the whole game from economy to army: the two values come from different models (claim schedule vs win share) and
  their balance, not either one, is what decides. Next: one model for both - each unit's value as the metal it adds or
  saves over the horizon in the same simulation (claims that survive the measured raids vs raid losses it prevents).
- **[ANV-CONVAL] logs the constructor value's inputs (cv1):** 0 before the lab (no constructor to build), then 626 -> 371 -> 86-167 as constructors are added and the horizon shortens with measured losses (H 272 -> 146, Lm 1081 -> 426). The fb3/fg1 split (454 vs 0.02 at 1:00) is the timing of the lab's first pick, not the formula: run-to-run variance, judged by mechanism.
- **Replay view, first 4 minutes (replays.db: 24 Armada bot-lab 1v1 wins vs fg1):** winners by 4:00 - 0 towers (0-1),
  9 extractors (6-10), 5 constructors (3-6), army 609 metal / 12 units (365-826). fg1: 1 tower, 4 extractors, 4
  constructors, army 150. Winners don't tower early; they build MORE of both economy and army - we are not choosing badly
  between them, we spend too slowly (the 2:00-3:00 swings: commander, lab, constructors idle or late, bank standing).
  Next: spending throughput from the first minute, not towers.
- **Energy planned for the bank we can spend (en1-3):** winners make 174 E/s at 2:00 vs our 70 with the same metal, and
  spend their bank (214 vs our 562). Our plan spread the bank over the planning horizon (10711 s early: 0.05 M/s). Now
  the bank adds bank / job window, at most the idle build power's pull (en2 asked full capacity for any bank: 673 E/s at
  8:00, army 378 vs 2485). en3: energy 387 vs 408 at 8:00, bank 127/33/22/11 at 4/6/8/12 min (was 500+), metal 31.8 vs
  27.2 at 8:00. Army still behind (679 vs 2176 at 8:00, 3266 vs 5570 at 12:00); energy high mid-game (886 vs 688, 2942
  banked at 12:00). Points loss.
- **Energy need counts the bank (en4, mechanism not confirmed):** a gap needs a plant only if it would empty the bank
  before one comes online. en4 still reached 1020 E/s with 3230 banked at 12:00 - plants also come from the builders'
  own picks (payback at the energy price), not only the need trigger; to trace next. Lost at 14:00 (army 1824 vs 6615).
- **Bank energy bounded by the plant (en5):** a plant for the bank's extra spending pays only while the bank lasts, so
  the extra energy is at most bank x the best plant's make per metal. en5: energy with BARb to 8:00 (427 vs 486), army
  1479 vs 1890 at 8:00 (closest yet); but the plan still climbed 330 -> 800-900 E/s and energy reached 1342 with 3860
  banked at 12:00, army 603 - lost at 14:00. Suspected loop: the plan's E/M ratio is measured from what we pull, and
  building energy-costly plants (advanced solars) raises it - more plants raise the plan that orders plants. Next: the
  ratio from what spending the metal produces (factory and builder output), not from the pull that includes the plants.
- **Plant construction out of the energy ratio (en6):** no overshoot (485 E/s vs BARb's 818 at 12:00; plan 177-719).
  The game went another way: metal 4.3-11.2 M/s from 6:00 (extractors lost to raids), lost at 16:00 - one game, the
  energy mechanism judged on its own. Games swing between economy and army losses run to run.
- **en6 raids, traced:** Incisors killed 5 solars, 2 extractors and a constructor 200-400 from base at 3:00-5:20. Responses
  went in piecemeal: e.g. 2 units at strength 8.4 vs defence 10.8 (expected loss 8846) while the rest stayed on other ops.
  The detachment refused more units because each costs its op a share of the op's value, and op values for a single
  raider read 15000-16000 (EnemyValue + OursThreatened): detaching never paid, so a losing 2-unit fight went ahead instead
  of a winning one with the army. Next: what a raider target is worth (the damage it can do before it is stopped, not the
  sum of everything it threatens), so the detachment's arithmetic can concentrate the army at home.
- **A raider's threat to the commander by its kill chance (rv1):** was the whole game's value for any raider in reach of
  the commander (15000-16000 per home op, no op gave units to another). Now GameValue x CommPDeath x this enemy's share of
  the threat near it. rv1: 44 detachments; ahead at 8:00 for the first time on both - army 918 vs 540, metal 39.2 vs 31.8,
  bank 114. Then 43 extractors/solars lost before 7:00 and metal 20.4 vs 56.4 at 12:00; points loss.
- **rv1 losses, traced:** nearly all to single Grunts at outer extractors 640-1920 from base, 5:00-12:00. A Grunt kills an
  extractor in seconds; our units need 30-50 s to walk there: an answer sent after the raid starts is too late for far
  extractors however well it is chosen. Winners (replays.db): singles spread early across their half, then one main squad;
  ~2 extractors lost by 12:00 vs our 12-19. Next: pickets - a unit stationed by each outer extractor group, worth the
  raid losses it prevents there (measured loss rate at that group x how much sooner it arrives than the main army)
  against what it adds to the main squad's fights.
- **Pickets (pk1):** a unit stationed by an extractor where losses were measured and the army can't arrive before one
  dies; worth losses there per second x H x its win share against the raiders seen there, against its metal at the lab's
  value per metal of army. pk1: 229 assignments (e.g. Pawn -> (624,4160): 1620 lost in 391 s, win 0.77, 487 > 27); 28
  extractors lost; army ahead at 12:00 (1857 vs 1231), kills 116/208. But metal stalls at ~20 M/s from 8:00 while BARb's
  grows (50.4 at 12:00): expansion after 8:00 is the gap now. Points loss.
- **pk1 expansion after 8:00, traced (not yet fixed):** 8-12 constructors, 64-74 unclaimed spots, but 6-8 extractors: 8
  built vs 22 lost after 8:00. 6 constructor deaths only. 328 job switches ([ANV-SWITCH]) - e.g. "1->4 left 1672": a
  caretaker job dropped for energy with 1672 build-s left, the "any job yields to energy when energy binds" rule - jobs
  left half-built. Lead to confirm next: how often that rule fires now that the energy plan moves more.
- **Reclaim no longer steals extractor jobs at their price (rc1):** the job left is worth its yield over the horizon
  (AssetValue), not its cost x a build-power share. [ANV-SWITCH] in pk1: mostly to RECLAIM (type 16) - 49 extractor and
  24 energy jobs dropped; "to energy" was only 21. rc1: extractors 14 at 12:00 and 24 at 20:00 (pk1: 6-8), metal 109 vs
  133 at 20:00 (closest yet), army 7687 vs 9980; but a weak opening (2-7 extractors, army ~170 at 4-8 min) and still 31
  extractor jobs dropped for reclaim. Points loss.
- **Commander may assist (ca1):** BARb's CBRepairTask::CanAssignTo refused every commander; winners' commanders spend 27%
  of their time assisting, and winners field 5 constructors + 12 fighters by 4:00 - more than one unassisted lab can make.
  ca1: 153 commander assist picks; army ahead at 12:00 (3107 vs 2880), kills 100/150. But 6 constructors and 2
  extractors at 4:00, and 2-3 extractors after 12:00 (metal 6.6 vs 155 at 20:00). Next: what the constructors did instead
  of extractors in ca1 (assisting builds too?).
- **Pickets from seen raiders (pk2):** before any measured loss, each seen raider's reachable sites (it gets there and kills before our army arrives) carry 1/n of it. pk2: 2 extractors lost before 6:00 (rv1/ca1: 3-5), army 2417 vs 3024 at 12:00; but extractors stayed at 4-6 (metal 15.8 vs 45.6 at 12:00). Points loss.
- **One op per raid spot (rs1):** raid spots carry no id, so the same corner was picked each update ([ANV-AWARE] aw1: ops [1@6800,752 1@6800,752 2@6800,752]). Now an op's spot is taken. rs1: distinct targets; but army 108 at 3:00 and 2 extractors at 4:00 - the opening again; lost at 18:00.
- **Opening replay view (24 Armada bot-lab 1v1 wins vs rs1):** winners place the lab at 58 s (46-65); its first 3 minutes
  make 4 constructors and 12 combat units, mostly Ticks (armflea), e.g. "ck ck flea flea flea pw flea flea flea pw".
  rs1: lab at 128 s; 8 of its first 12 units constructors, 4 combat units. The opening plan to build as one decision:
  lab by ~1:00 (what delays ours past 2:00), then the Tick's value - it is a raider and scout at 1/4 of a Pawn's cost,
  valued by us as a scout only - and constructors only while a spot can be claimed before the raids we see.
- **Plants off the lab's site (lb1-2):** PlaceNextTo put solars on the planned lab footprint (nearest-home direction): 17 failed lab starts 53-110 s, lab at 128 s in rs1. Now plants keep clear of the lab sites: lab at 75-78 s, 0-2 failed starts (winners 58 s).
- **Reverted: raider value (tk1).** Raid targets per visit over the scouts' life - Scout::Life() is the horizon until a
  scout dies, so a Tick read 17-980 visits (value up to 4571): the lab built only Ticks, no constructors, metal 6.6 vs
  48.6 at 12:00. The raider's value needs its measured life (raiders lost per raider-second), not a floor; without a
  measurement it has no basis yet.
- **Reverted again: raider value with measured raider life (tk2).** Life measured right (13-28 s early), but one visit
  counted a whole raid target's value (~600, assumed killed) while raids killed almost nothing (4 kills by 12:00): 143
  Ticks, 7 Pawns, 6 constructors, lost at 14:00. The value must be what raids actually kill: enemy metal killed during raid
  ops per raider-second, times the raider's measured life - 0 until a raid has killed something.
- **Raider worth from measured raid kills (tk3):** enemy metal killed within a raider's reach on raid ops, per raider-second, x the raiders' measured life, at the unit's dps against theirs; 0 until a raid has killed. tk3: no runaway (19 Ticks, 124 Pawns, 7 constructors; raid values 19-110); even at 4:00 (army 354 vs 344), metal 40.5 vs 43.3 at 12:00; then collapse 12-16 min (metal 2.0, army 617 vs 6228). Points loss.
- **Enemy memory in production (mm1):** types seen and out of sight still count, fading over the horizon. mm1: a mixed
  lab (72 Pawns, 63 Maces, 21 Ticks); but kills 12 vs 151 all game - ops "target gone" after losing 3800-7000 metal for 0
  killed. Owner: "maybe your fighting principles are kinda bad", "you had 1 unit type bulked in one ball".
- **Attack-move for routes and pickets (ft1):** on a plain move squads walked past what shot them. ft1: still 13 kills vs
  75; 71 ops, 7 killed anything (925 metal). The fighting itself needs redesigning from the replays (winners: one main
  squad holding their half, mostly idle; singles spread early; fights taken with an edge), not another term.
- **Formation from replays (#116):** new `[REPLAY] FORM` analyzer line; 4 winners' replays played back. In contact,
  short-range types lead (Pawn, Blitz, Pyro at the front) and longer-range ones stand back by about their range edge
  (Mace +161, Can +181, Samson +457). Single-type squads are normal. Table in REPLAYS.md. Next: each of our units fights
  from its own reach in contact.
- **Fight from own reach (kt1, #116):** `Facts::FiresMoving` exposed (every common land fighter of both sides has turret
  weapons); Micro steps a unit that outranges the nearest enemy back to its own reach. kt1: 11 kite orders (Pawns rarely
  outrange what they meet), but ops with kills 38/72 and 5335 metal killed (ft1: 7/71, 925), kills 52 vs 223; ahead at
  4:00 (metal 27.3 vs 15.8); army behind from 8:00 (1317 vs 4230 at 12:00). Points loss.
- **FIRST WIN vs BARb hard (pk3, pts_win at 20:00, Comet Catcher, Armada vs Cortex):** producer losses recorded at
  their full cost (metal + yield until rebuilt, MexPorc::RaidLoss) instead of their price, so pickets are worth what
  they save: 351 picket assignments, 4 of 27 extractors lost 4-12 min (kt1: 15 of 22). Metal 59.4 vs 36.1 at 12:00,
  116 vs 50 at 16:00, 199 vs 94 at 20:00; buildings 81015 vs 25579. Armies close at 20:00 (5476 vs 6135) and kills
  40 vs 261 - the fighting gap (#116) stays. A points win, not a kill. Next: repeat it, other maps.
- **Repeats of pk3's build (rp1-3):** rp1 Comet loss at 13:00, rp2 Comet points loss, rp3 Canis loss at 17:00. 1 win in
  4 games on this build: pk3 was not yet a repeatable result.
- **rp2 deaths traced (#116):** BARb has more army AND more buildings with about our income: we lose 3-5x the units.
  Pawns die to Incisors (39: fast raiders they chase) and Pounders (26: splash on clumped Pawns - our splash term read
  1.00 for Pawns); 40 deaths at 2500-3000 from base in ops of up to 46 units pushing into their side. Next: splash
  counted per enemy type against our spacing, no chasing what outruns us, and pushes valued with the defence they meet.
- **Pickets hold their posts (pc1-2):** on attack-move they chased Incisors away (39 Pawn deaths to Incisors in rp2); plain move to the post: 15-18. Both games lost (18:00, 15:00). Record on the pk3-line builds: 1 win in 6.
- **Op depth logged (dp1, `forward` in [ANV-FIGHT]):** all 32 ops were in our own third - 3938 metal lost, 0 killed;
  lost at 15:00. Not deep pushes: fights at home. Micro totals: 292 contact-seconds, fired 185, outranged 103 (hit with
  nothing in our reach), no reply 89. Pawns (range 180) are outranged by Incisors and Pounders. Next: the army's range
  against what they field - the lab's per-type value with the range gap.
- **dp1 production traced:** the lab isn't idle - metal bank 0-20 from 6:00. Metal is low (8.9 at 6:00, 22.7 at 10:00 vs
  BARb 22.7 / 41.7) and goes to energy: 21-28 E per M with 1700-2600 energy banked, against the winners' 12-15 E per M
  (replays.db medians). Extractors 3-4 at 4-6 min (winners 9). Next: the builders' plant picks while energy is banked -
  the planner's need test counts the bank now (en4), the builders' payback pick does not.
- **Energy need vs the next plant (en7):** the bank against one plant's online time, not the whole gap's (quadratic). en7: energy still 405 E/s with 2167 banked at 8:00 (~20 E per M): the builders' own plant picks (payback at the energy price) are the remaining source. Army 594 vs 2036 at 8:00; points loss.
- **Builders' energy price counts the bank (en8):** plant picks with 1500+ energy banked 149 -> 47 of 124-277. Energy still 367-560 E/s with 2000+ banked; army 279 vs 2089 at 8:00; lost at 12:00. Army production by 8:00 stays at 300-600 metal in every recent game against BARb's 1300-2100.
- **First-8-minute spend split vs winners (REPLAYS.md):** winners ~9070 metal by 8:00, army 3242 (36%), energy 1858, extractors 950 (~19); ours 5000-6600, army 700-1100 (12-18%), energy 2000-2560, extractors 600-650 (~12). Both levers: more extractors early, less energy.
- **Energy plan's inputs logged ([ANV-EPLAN], ep1):** planned 128-474 E/s in the first 8 min - near the winners' actual 173/239/334/513 at 2/4/6/8 min; ratio 11-19 E/M (winners ~12-15). Our energy looks high per metal because our METAL is low (income swinging 5-23 M/s as extractors die). Root gap: extractors (~12 by 8:00 vs ~19), not energy.
- **Builder roles (REPLAYS.md):** winners' commanders build 16.5 of 31 energy buildings and 4 of 19 extractors by 8:00; constructors claim the spots. Ours reversed. Opening plan design point: assign jobs across builders by comparative advantage (or charge the commander's walk with its risk and the base work it leaves), not each builder's own best pick.
- **Commander by comparative advantage (cr1):** a commander job scored by the time it saves over the best other builder. cr1: 16 extractors by 8:00 (was ~12), metal 36.4 = BARb at 8:00; commander still mostly extractor picks (234, much of it before constructors exist); army 756 vs 1940 at 8:00, lost at 13:00.
- **Lab keeps its priority (lp1, WIN on points):** BARb's RecruitTask dropped the lab to low priority whenever metal was short - with the bank spent, always; builders took the metal. lp1: army 3780 vs 4720 at 12:00 (cr1: 1242 vs 5872), metal 167 vs 137 at 20:00, buildings 62235 vs 32919; kills 41 vs 247. Second win.
- **Repeats of lp1's build (lr1-3):** lr1 Comet points loss, lr2 Comet loss at 15:00, lr3 Canis loss at 17:00. Record on the latest builds: 2 wins (pk3, lp1) in 13. Army at 8:00 now closer in some games (lr1 1359 vs 1543) but swings run to run (lr2 324 vs 2020); kills still 22-81 vs 138-180.
- **lr2 traced:** metal 42.7 vs 28.4 at 8:00 but army 324 vs 2020: the lab made 24 units in 8 min and no caretaker existed (nano=0). Build power is valued only on spendable metal (unspent income + bank), ~0 now that constructors draw everything. Next: value lab build power by what the metal does as army vs in the builders' jobs (value per metal of each), not by leftover metal.
- **Lab build power by army vs builder value per metal (bp1-2):** caretakers 1-2 by 8:00 (lr2: 0). bp1 loss at 14:00 (army 810 vs 3100 at 8:00), bp2 loss at 18:00 (540 vs 995). Record on the latest builds: 2 wins in 15.
- **Reverted: realized-value feedback on fights (rz1-2).** Gain on value x (killed/value of ended ops): ops 30 and 14 (was ~70), losses per game down, but the army stood by - rz1 lost at 13:00 to an army of 2416, rz2 points loss. A passive army concedes the map. (Finding kept: 304 ops in 8 games, the 54 that lost >500 each were predicted to lose ~1000 and launched because the summed target value was larger; trade 0.45.)
- **Square law's losing case corrected (fg2-3):** the weaker side kills (S/D)^2 of the defenders' metal, not of the target's value. Losing fights are no longer launched; fg2-3 still lost (18:00, 19:00), trades 8304 lost / 2948 killed and 10659 / 2771 - so the losses come from fights predicted as WINS: the defence at launch is underestimated (unseen units, reinforcements arriving). Next: the defence an op meets, measured from how fights went (defence revealed vs predicted).
- **Reverted: measured defence ratio at launch (dr1-2).** Launch defence x (defence ops met / predicted): trades 0.30 and 0.60, losses at 15:00 and 13:00 - no change. Record on the latest builds: 2 wins in 21.
- **Fight replay view (dr2):** ours Pawns only (range 180), 316 from the nearest enemy; BARb a mixed squad (Brutes, Mists 700, Pounders, Incisors, Wolverines 710) holding 1050-1400 away - outranging us 4x. Next: the lab's answer to a ranged mix (units that reach them: range, speed to close, or artillery of our own), judged per enemy type as seen.
- **Why the lab stays on Pawns vs the ranged mix (dr2):** Rocketeer (475, unguided slow missiles: hit 0.17 vs moving targets, correctly) and Mace (380) don't reach Mists/Wolverines (700-710); no bot-lab unit outranges them. Winners' squads (README army tables): Pawn early, Flash/Pawn 6-10 min, Mace/Stumpy from 10 - vehicle-plant units that close fast or soak the range gap. Next: which lab to run against the enemy mix as seen (the vehicle plant's answer vs the bot lab's), a production decision above unit choice.
- **Second factory among new kinds (vp1-6):** a duplicate lab brings no new units (caretakers give build power cheaper);
  the core's held factory choice is re-decided while unbuilt; BestLabVsEnemy no longer falls back to the opener's bot
  lab when nothing is in sight. Now it ranks the vehicle plant first (vp6: armvp 0.06 vs armhp 0.04 - on its scout,
  with no enemy mix in view), but no vehicle plant was built: vp5 no second factory, vp6 an advanced bot lab and another
  bot lab at 708 s from another path. All lost (12:00-19:00). Record on the latest builds: 2 wins in 27. Open: which
  path still orders bot labs; scoring factories against the remembered enemy mix (Production's memory), not the mix in
  sight.
- **Vehicle plant built (vp7):** the factory re-decision no longer aborts a job a builder is on (it flipped vp/advanced lab). vp7: vehicle plant at 402 s (winners' second factory median 7:29), but it made 27 Rovers (scouts) and 20 Blitzes; vp8 none. Both lost (17:00, 19:00). Record: 2 wins in 29. Next: why Production values the Rover so high from the vehicle plant.
- **[ANV-TRADE] per-type live trade (tr1):** Pawn dealt 8670 / got 13426 (0.65), Tick 3722 / 13083 (0.28) over 18 min; only Pawns and Ticks built, no vehicle plant this game; lost at 18:00. Record: 2 wins in 30. Every unit type we field trades below 1 against BARb's mix.
- **What kills Cortex units in Armada wins (REPLAYS.md):** Stumpy/Bulldog vs Pounders and Brutes, Blitz and light lasers vs Incisors - vehicles and towers, not Pawns. Our Pawn/Tick army trades 0.65/0.28. Next: the vehicle plant every game and the Stumpy's value (armour soaking the range gap) from unit facts.
- **Why the vehicle plant isn't built reliably (tr1, vp8):** its job is valued only as build power (leftover metal it spends), which swings +1061 -> -489 with the bank: tr1 builders took it 41 times and dropped it; vp8 never. A new kind of factory is worth its units (what its best units add over the best we can build now, per metal, x the metal it will turn into units). Next: pass BestLabVsEnemy's per-lab value to the core's factory value.
- **Factory edge (fe1-2):** a factory of a kind we don't own gets value from its units (LabVsEnemy edge x metal it processes). Still no vehicle plant: AiGetFactoryToBuild returns the advanced bot lab first whenever the tech gate allows it - a fixed order, tier 2 before any new T1 kind. Pawn trades 1.01-1.37 in these games; both lost (16:00, 13:00). Record: 2 wins in 32. Next: tier 2 vs a new T1 kind decided on the same edge (what each lab's units add), not by order.
- **Tier 2 vs new T1 kind by return per metal (fe3-4):** the new kind's edge reads 0 - LabVsEnemy scores a lab by its single best unit's strength per metal, where Blitz ~ Pawn. fe4 (vehicle plant by another route at 517 s) trades: Centurion 1.22, Blitz 0.58, Pawn 0.31, Rover 0.19, Tick 0.13 - our heavy T1 unit is the only one above 1, and the lab rarely builds it. Both points losses. Record: 2 wins in 34. Next: the lab's unit values against our own measured per-type trades (the [ANV-TRADE] data the live term already reads).
- **Scout worth measured (sv1-2):** enemy metal first seen within a scout's sight per scout-second x scout life (the model before scouts serve). Ticks 27 -> 1-2 per game. The lab then made almost only Pawns (71, 64; trade 0.50-0.56) and no Centurion: a unit's live-trade correction needs it to have fought, and before that the model rates the Pawn higher per metal. Both lost (16:00, 14:00). Record: 2 wins in 36.
- **Canis River, current build (cn1-2):** two points losses; army at 8:00 596 / 1080 vs BARb 2665 / 2408, at 12:00 2492 / 2096 vs 5827 / 5010; cn1 ended with armies level (3805 vs 3920) but buildings 8540 vs 30363. Same picture as Comet Catcher. Record on the latest builds: 2 wins in 38.
- **Reverted: squad spacing by the enemy's blast radius (sp1-2).** Pawn trade 0.50 / 0.54 (before 0.50-0.56); lost at 14:00 and 19:00 - splash is not what loses the fights. Record: 2 wins in 40.
- **#116 design (1), unreachable enemies give no power (rc2-3):** against an enemy that outranges us and is at least as fast, a unit's power is 0 (it never closes); power scales by the reachable share of the mix. rc2: 6 Centurions dealt 17806 / got 15144 (1.18) vs 62 Pawns 7851 / 27694 (0.28); rc3 kills 47 vs 46 (first even count). Both lost (18:00, 15:00). Record: 2 wins in 42. The first army change that moved trades.
- **#116 design (2), factory follows composition (fc1-2):** with (1) in SurfPower the vehicle plant is now built every game (677 s, 373 s); it makes Blitzes (trade 0.42 / 0.69) and Rovers, no Stumpies; no Centurions this time. fc1 points loss, fc2 loss at 14:00. Record: 2 wins in 44. Next: why the Stumpy (1800 hp, range 350 > Pounder's 315) loses to the Blitz in the vehicle plant's pick.
- **Stumpy vs Blitz in the vehicle plant (fc1):** Stumpy 0.21/metal (per-type 59, hit 0.28 - slow shells vs the fast part of the mix) vs Blitz 0.25 (per-type 24, already x0.46 by its live trade). Close; the Stumpy's cost (225 vs 110) and mix-wide hit chance decide it. Next (design 1 continued): a unit's value against the types it's for - its hit chance per enemy type, not averaged over the mix - so a Stumpy is judged on the Pounders and Brutes it hits, the Blitz on the Incisors.
- **Current build repeated (cb1-2):** back to Pawns only (92, 71; trades 0.69 / 0.40), no Centurion, no vehicle plant; cb1 loss 14:00, cb2 points loss. rc2's Centurions and fc1-2's vehicle plant were game-dependent: (1) zeroes power only against enemies both longer-ranged and as fast - BARb's artillery is slow, so Pawns still read as able to close on it. Record: 2 wins in 46.
- **Closing damage (not changed):** gapDmg is a weighted average over the mix, and the global mix weights each enemy by its strength (sqrt(dps x hp)), not by count - so a sum over enemies needs the mix rebuilt with unit counts beside the strength weights. Design note for #116: the fire a squad takes while closing = sum over enemies in range of dps x gap / our speed, shared over our units.
- **Closing damage summed over enemy units (gd1-2):** Mix carries the units each entry stands for; gapDmg = sum of count x dps x gap / our speed over our army count (hypothetical mixes keep the average). gd1-2: lab still mostly Pawns (32, 43), one Centurion (2.51); lost at 12:00 and 16:00. Kept (correct arithmetic); not enough to change the pick. Record: 2 wins in 48.
- **Live efficiency per metal (ef1-2):** a type's correction is its damage dealt per metal fielded over the mean of our fought types (the sqrt-of-trade correction missed rc2's Centurions at 4.5x the Pawns per metal). ef1-2: lab still Pawns (only type that fought: efficiency 1 against itself); Pawn trades 0.85 / 0.80 (recent 0.28-0.70), kills 89/129 and 50/111; ef1 points loss, ef2 loss at 17:00. Record: 2 wins in 50. Still open: trying a type that hasn't fought.
- **Reverted: one fought type corrected against the model (ex1-2).** The next type up was the cheapest (ex2: 56 Ticks, lost 13:00), not the heaviest; ex1 Pawns again, points loss. Record: 2 wins in 52. What a 'try an untried type' decision needs: the untried type's value with the model's measured error for units like it (by size/cost), not just the tried type marked down.
- **Reverted: candidates compared at equal metal (gm1-2).** nb copies for the costliest fighter's metal, granularity included: still Pawns (30, 39) - Gran flattens toward 0.71 for an army of any size, so extra bodies cost little. gm1 kills 61/62, lost 16:00; gm2 points loss. Record: 2 wins in 54.
- **Formation (#117, fm1-2):** Facts::DirectFire exposed (Rocketeer, Centurion direct; Mace/Pawn/Blitz/Stumpy arc). In contact each unit stands at its own range from the nearest enemy (short range front, long range behind); direct-fire units of a squad spread sideways on the line. fm1-2: 164 / 226 placements; army still nearly all Pawns (little to arrange), Pawn trades 0.70-0.71, one Centurion 1.31; lost 13:00 / 16:00. Record: 2 wins in 56. Kept: it acts only in contact and is what mixed squads need.
- **swe1 -> swe2 (swing method, spectated):** swe1 swung 3:00 on metal (6.6 flat 2-4 min): constructors assisted the next constructor 35 times (valued as build power). Assist on a constructor now worth one extractor's yield sooner: swe2 constructors 59 extractor picks, 0 assists; swing moved to 4:00 (metal 8.9 vs 13.5, army 291 vs 258 ahead).
- **swe3 (scout warning value):** the Tick rose 0.64 -> 1.6-1.95 per metal but still lost to Pawn (2.69) and constructor (2.82); first scout ~200 s again. Swing at 4:00 on army (183 vs 430; winners 609): before any enemy is seen the lab takes their army = ours and never prepares for the raid. Next: fighters valued against the raid due by the opener's computed arrival time (#41/#103 'army by the first raid').
- **Reverted: fighters valued against the modelled raid (swe4).** Raising the expected enemy lowered each fighter's share gain (the win-share trap: far behind, one unit adds little): Pawn 0.71 vs constructor 2.08, army 54 vs 215 at 3:00 - a minute earlier swing. The first raid's real stake is the producers it can kill before an answer, not a share of a big fight: value fighters by the raid loss they prevent (as pickets are), not by win share against a larger army.
- **First-raid fighter value, swe5-8 (swing method, spectated, one game each, a fix between):**
  - swe5: raid loss a fighter prevents (opener's raid model) - duel 0.01-0.02 (SurfPower vs sqrt(dps x hp) scales); army 108 vs 215 at 3:00.
  - swe6: duel on one scale - firstRaid 85492 (whole stake), all Ticks, army 504 vs 215 but metal 8.9 vs 11.2 at 3:00.
  - swe7: raider rate capped by income - ahead on metal (11.2 vs 8.9) and army (442 vs 258), totals level (1107 vs 1108); swung on buildings (no constructor in 12 units: the value used the whole horizon, ~10700 s early).
  - swe8: value over one lab slot - too small (192): constructors first, army 0 vs 146 at 2:00.
  - The window is between one slot and the horizon: how long the raid goes unanswered if not now, which depends on the lab's next picks. Next: the unanswered time from the lab's own queue of values.
- **swe9, unanswered-time window:** fighter value over the time the raid will have gone unanswered (>= one slot). Lab: Pawn, constructor, Pawn, constructor, Pawn, Pawn, then Ticks; at 4:00 army level (309 vs 301), buildings ahead (1455 vs 1280), total ahead (1764 vs 1581). Swing at 4:00 on metal (6.6 vs 18.1; damage share 0.19).
- **swe10-11:** square-law duel (Ticks no longer chosen as raid answers): swe10 army 540 vs 355 at 4:00 but 12 Pawns in a row, metal 6.6 vs 20.4 (the raid model's raider count kept growing). Raider count from sightings once seen: swe11 lab Ck Pw Pw Pw Ck Ck Ck Pw Pw; at 3:00 metal 11.2 vs 13.5, buildings 965 vs 1000, army 162 vs 258 with 471 metal banked (lab throughput). The early game is now near parity; the swings are within a unit or two.
- **swe12 (bank over a job window):** at 2:00 ahead on metal (8.9 vs 6.6) and army (162 vs 146), buildings 460 vs 640 (one solar); 532 of the start bank unspent (winners 214); no caretaker yet. Early game near parity on every stat; stops now at one-building gaps. Next: spending the start bank as fast as winners (commander + first constructors).
- **swe13-14 (raid targets):** unseen spots capped at our extractor count (swe13: ops still to 6800,752 / 6960,5888, swing 4:00 on metal 11.2 vs 18.1); raid-spot yield valued until the enemy could rebuild, as a seen extractor (swe14: stopped at 2:00 on buildings 495 vs 790 - one solar in the opening, before any raid; 543 of the start bank unspent vs winners' 214). The 2:00 opening gap recurs in about a third of runs (swe8, swe12, swe14).
- **swe15-20, the late lab:** the commander failed to start the lab 11-15 times (lab at 81-104 s vs ordered at ~51 s): out of build range behind our solars (swe15: stopped 206-239 from a site needing ~192), then overlapping the commander when placed beside it (swe16), then its own half-built frame on the site with the job unaware (swe18-19). Now: lab placed at the commander's build distance, and a builder continues its own unfinished building found on the site. swe20: lab at 85 s, 3 failed starts; stopped 2:00 on army+buildings (694 vs 786, buildings level 640). Pickets from the modelled first raid (swe18+) and raid-target caps (swe13-14) are in; the first fighters still reach their corners early in some runs.
- **Spectator, swe13-20:** no game kept a fighter home before the first raid - single Pawns left for the far corners
  each time (raid-spot value cut 250 -> 58-96 but still positive, and a free unit takes any positive target); the
  modelled-raid pickets never fired before contact (nR near 0 at 2:00); the first raid (1-2 Grunts or an Incisor,
  2:49-3:06) cost 1-2 extractors every game. Next design step: a free unit leaves for a raid only when the raid beats
  what that unit would save at home when the predicted raid arrives (picket value at the arrival time, not now) - one
  comparison across Pickets and Command, not two separate thresholds.
- **swe21-25 (Comet Catcher, one game each with spectator + swing stop):**
  - swe21: launches weighed against home ("stay home", 693 lines): no early corner raids; stopped 4:00 on income (6.6 vs 20.4), 3 extractors at 4:30.
  - Replay view, Comet Catcher Armada winners (replays.db ea25036b Hellontoast, 18a2046b Artur91): vehicle plant at 69-77 s, a constructor vehicle every 40-60 s with Rovers between, extractors 3/6/8/12 and 3/5/7/9 at 2/3/4/5 min. Our opener chose the lab by its fighter's strength per metal only: the bot lab.
  - Lab now chosen by its plan value (with the wait to cover its draw); horizon's map crossing at the earliest raider's speed before we have an army (army speed 0 made it 11590 s and the hover plant won, swe22-23, no lab at all); energy gap carried by the bank like metal ("90/s short of 90" held the lab); every building placed at the commander's build distance (wind failed 42-102 times).
  - swe24: vehicle plant at 64 s; stopped 4:00 on income (4.3 vs 18.1): 2 Blitzes stayed on a corner raid while 2 Grunts killed 3 extractors + 3 solars. Running raids are now recalled when meeting a threat saves more ([ANV-CMD] recall raid; fired in swe25: "gains 14, meeting the Incisor saves 52"). The minelayer bypass ahead of the plant's value comparison removed.
  - swe25: plant 67 s, constructor vehicle first at 100 s (winners 91-106), army ahead at 2:00 (141 vs 120); stopped 2:00 on buildings (565 vs 690): the commander built extractor, solar, extractor, plant; winners extractor x3, solar x2, plant. The pre-lab producer choice (Leontief share of the lab's draw) ranks energy before the lab draws any. Next: the opener as one design (CLAUDE.md), not another single term.
  - swing.py polls each second (the game runs ~15x real time; the 5 s poll let swe22 run to 7:18).
- **swe26-32 (Comet Catcher, one game each, spectator + swing stop):**
  - swing.py: buildings alone no longer stop a game (a split, not a loss, when total value is level: swe26 680 vs 686 with army 220 vs 86); damage/kill share need the same tenth margin as the rest (swe27 stopped at 5:00 on 0.40 vs 0.43 while ahead 691 vs 460 army, 1800 vs 1700 buildings - the best game of the series).
  - Opener: energy plants join the build-before-the-lab test (swe30: extractor, solar, extractor, solar, plant 74 s; buildings 410 vs 550 at 1:00 against 255 before). A plant's pre-lab output counted only as far as free storage holds it (didn't fire: the bank wasn't full).
  - Commander's comparative advantage counts constructors still in production (core).
  - Constructor value over producers' survival so far, exposure/(losses+1), floored by the threat horizon (swe31: constructors at 106/154/180 s vs winners 91/167/249; but then almost only constructors, army 141 vs 386 at 3:00). Early (72 s) the exposure is still below the threat horizon (~200 s) and the Rover won again (swe32: constructor at 125 s).
  - Threat of a raider = what it can destroy before our answer, nearest first (one Rascal read 5297-11500 and the army chased scouts, swe30-31).
  - **Where it stands:** the early-game valuations rest on two horizons that disagree - the threat horizon (V / their income + crossing, ~200 s early) for investments, and stake x win-chance for fighters. Single-term fixes move the plant between all-Rovers and all-constructors (swe30 vs swe31) and the opener between one and two solars. Winners on this map do one constructor, then Rovers, then the next constructor (~76 s apart), army 155-265 at 2:00 (replays.db ea25036b, 18a2046b). Next: one life model for every producer and constructor - the time until the enemy's raids (opener's raid model: arrival, rate, kill time vs our response) take it - replacing the threat horizon in both, designed as one (CLAUDE.md).
- **swe33-34:**
  - Commander risk out of sight computed from the unseen raiders the opener's model gives them (square law vs the commander, their damage over job + escape) instead of "the whole game" (risk 4166 at danger 0.0 blocked every base solar 48-184 s, energy flat at 50 E/s, swe32): CommRedirect 20 -> 0, solars back among its jobs (swe34).
  - SpotLife: an extractor's life from the raid model (first raid, round trips, share of sites one raid clears before our answer, kill time vs answer), floored by the threat horizon; the constructor value counts each spot over its own life (life 963-1854 s, swe34).
  - Opener sites by the commander's path time: worse (23 failed orders, first extractor 16 s), reverted.
  - **Open, blocking the opening every game:** build orders refused by the engine right after they are given ([ANV-REORDER] "cmds after 0", every game; [ANV-BUILDFAIL] every 2 s with the commander moving, out of range, canPlace=1). swe33: the vehicle plant at 118 s after 6+ refusals; swe34: one solar refused 13 times (45 -> 75 s). Checked and not the cause: BAR gadgets Prevent Strange Orders (only CMD.INSERT builds), Build Blocking API (blocked defs only), Builder Priority (rejects its own command, keeps the queue). Next: log the unit's command queue the frame after the order and the engine's own command rejection, and read Unit Orders Debug.
- **swe35, refused orders:** moving into range first doesn't help - the move is refused too (7 of 8, at 222, 106-108 inside build range, and 27-63 on the footprint; one order held at 80 with "cmds after 1"). Range is not the cause. Each refusal counts as a build failure: the order is re-issued, after two the builder leaves the job, after TASK_RETRIES the job is aborted and the site blocked (BuilderTask.cpp OnUnitIdle; BARb's own comment: "engine's ability randomly disregard orders"). Cost: the first solar 10 -> 31 s (winners 16 s), the plant's starts, the third extractor never. Open hypotheses: (1) orders reach the engine some frames later at 60x speed and an idle from the previous order is counted against the new one; (2) a gadget's AllowCommand refusing every command for the commander at times (not Prevent Strange Orders, Build Blocking API or Builder Priority; Unit Orders Debug, Share Unit Command unread). Next probe: log the queue on the next frames after an order (latency), and the engine's command events, before changing more decisions.
- **swe36-37, the refused orders were BARb's watchdog (#118, owner: "barb decision making residue"):** `CBuilderManager::Watchdog` (every 30 frames) called a builder lost when its queue read empty while our order was still on its way (60x headless), nudged it 256 away (`OnUnitMoveFailed`), the nudge replaced the build order and expired -> a failure every 1-2 s, retries, the builder off its job, sites blocked. Now lost only if empty at two passes with no order between: failed builds 10-23 -> 5-7 by 2:00 (swe36-37); buildings level at 2:00 (640 vs 640, swe36).
  - Commander's unseen-raider risk counts only raiders built early enough to walk to the site: CommRedirect 0 (swe37; it read risk 3700-4341 at danger 0.0-0.4 in swe36).
  - Harness: `build_m` (mobile builders and factories - factory defs have canMove and were counted nowhere); swing.py's total value includes it.
  - swe37 stopped 3:00 on army (31 vs 240), income 8.9 vs 13.5: the vehicle plant made one Rover and two constructors in ~110 s with energy short on both sides. Next: why the plant under-produces (energy plan vs the plant's draw, and the plant's queue).
- **swe38-41:**
  - Joining a build valued by the build power our resources can feed (the commander assisted an energy-starved constructor ~60 s at 0/1150 E, swe37): swe38 assist ~9 s, energy 70/80/110.
  - Start value's expansion term counts claims only while they pay (was -1072..-1497 everywhere): start moved to (832,2392), next to the players' (936,2562) (swe39).
  - Builders step off their own site before building.
  - **Script blindness, the game's build blocks:** BAR's Build Blocking API blocks wind turbines on low-wind maps (and water/geothermal units where there is none) via team rules params `unitdef_blocked_<id>`; the AI couldn't see them and the commander ordered a wind turbine 21 times over 64 s (swe39-40, plant at 122-124 s). The core reads them every 10 s and makes blocked defs unavailable ([ANV-BLOCKED]); the opener skips unavailable plants. (SCRIPT_SIGHT.md: exposed.)
  - swe41: failed builds 8; at 3:00 total value 2426 vs 2038, buildings 1290 vs 950, energy 160 vs 151, income level - the best 3:00 of the series; stopped on army alone (141 vs 258; winners 186-527).
- **swe42-43, strength on one scale:** the plant's square law mixed the core's threat damage (ours) with sustained dps (theirs): ours 19 vs 143. Both now sqrt(dps x health); the army only (commanders out both sides, they stay home in 1v1); unseen floor = max(our surface army, the raiders the opener's model gives them) - sSurf + sAir had counted a both-domain unit twice (E 1665 vs 832). swe43 reached 4:00 (army ahead at 2:00, 181 vs 146; stopped on income 13.5 vs 18.1, army 212 vs 626). SurfPower's per-type power was still in threat damage (19 vs 1227 per type): now dps too (swe44).
  - **The flaw left:** a fighter is valued by how much it raises a global win share S/(S+E); behind (E 869 -> 1714 vs our 198) one more fighter barely moves it and the plant builds constructors - the gap grows. Players build army when behind. Next: value a fighter by the losses it prevents in the fights that come (their raid groups against our home defence - army + commander + towers), not a global share.
- **swe44:** SurfPower in dps too. The plant now matches the Comet Catcher winners: constructor at 83 s, then a Rover every ~9 s (winners: constructor 91 s, Rovers every 4-8 s). At 3:00 army 248 vs 129, total value 2178 vs 2109; income 8.9 vs 13.5. Stopped on damage share (0.07): two lone Rovers (62 metal) died to Grunts while scouting (113 s, 180 s), our first raid group (6 Rovers) still on the way to their corner. Next: lone scouts into Grunts (Rover vs Grunt facts: who outranges whom), and the income gap (3 extractors at 3:00).
- **swe45, best of the series:** EffThreat's plain strength moved to dps too (with SurfPower in dps and plain in threat damage every unit read many times stronger: lone Rovers attacked Grunts, swe44). Plant: constructor, Blitzes and constructors. At 4:00 army 660 vs 441, buildings 1350 vs 1190, total 3005 vs 2581, kill share 1.00; stopped on metal income alone (11.2 vs 18.1): BARb out-expands; our raids go to unseen spots at their far corners ("target gone", 40-90 s each, 43 metal killed).
- **Job share (core, untested in a game):** `AnarvaJobTime` divided a job's value by 1 + its assignees, the builder itself included - its own job read at half value against any other: constructors switched extractor <-> radar every second for 14 s (swe45, 206-219 s), extractors 4 vs BARb's 7 at 4:00. Now the others only. swe46 was stopped at once: the owner opened BAR (installed build = this one).
- **Metal income (owner: "you should have addressed the metal income issue"; "barb is not even that efficient in metal production and we are just using it as a starting point"):** swe45 had 4 extractors at 3:00 and 4:00 against BARb's 5 and 7 (constructors 2/4 vs 4/5); the first constructor took 54 s for its first extractor (walk + job switching). Changes (untested, BAR open): job share excludes the builder itself (core); the constructor's value adds its build power's spending of unspent metal (income + bank over a producer's life - pull, up to build power x extractor metal per build-second), over the claims' horizon - the unspent-share discount alone made constructors worth less exactly when metal floated. BARb is a gate; the yardstick is the winners' curves (Comet Catcher: 8.9 M/s at 2:00, 13.5-15.8 at 4:00; BARb reached 18.1).
- **swe46 (after the owner's BAR closed):** constructors 1/3/5 at 2/3/4 min - level with BARb's 2/4/5 (the spend term works) - but extractors 3/4/4 vs 3/5/5, income 11.2 vs 13.5 at 4:00 (stopped there; army 550 vs 484, total 2995 vs 2904). The swe45 "switching" was a misread: [ANV-PICK] lines carry no unit id - several constructors, 1 real [ANV-SWITCH]. The real cause: metal at 0-2/1300 while jobs were ranked by walk + build time as if metal were free - 2 solars, a nano and 2 extractors from 5 constructors. Change (core, untested - the owner is playing): a job is no sooner than its metal arrives (cost beyond the bank / this builder's share of income), so in a stall the cheap paying jobs (extractors) come first. Not installed yet.
- **swe47-48:** metal-arrival job time (swe47: no stall - 380 banked - constructors took base solars 139 vs extractors 178, 3 extractors 2:00-4:00, 2 lost to Grunts, the army 1.5-3x BARb's dealt 0 damage). Two-way comparative advantage (constructors leave base work the commander does sooner): swe48 reached 5:00, the series' best - total 4030 vs 3406, buildings 1970 vs 1660, kill share 0.67; stopped on income 13.5 vs 18.1 (extractors 5 vs 7 with constructors 6 vs 5).
- **Metal-stall priority (core, untested; installed at 1:18 as the owner started BAR):** in a stall, builders on jobs that make no metal are passive, extractor builds get the metal first (swe48: 106 extractor picks at 0-1 metal, 5 extractors vs 7 at 5:00). swe49 cancelled at start (owner playing).
- **Busy builders (core, untested):** the comparative-advantage tests treated the other builder as free: a constructor left an extractor to the commander (factor 10-500) while the commander built solars - extractors scored 8584-48527 for the first constructors at 133-149 s, ~80 s of nano/assist/towers (swe48, spectator). Now the other builder's time includes finishing its current job. Open: one Grunt valued at ~6000 in recalls (swe48).
- **CPU (owner, 2026-11-27: "i ran a game of my friend vs anarva and cpu is at 100%"):** nothing of ours was running; BAR's spring.exe ~1.35 cores at minute 26. Its infolog shows the engine's hang detector at load naming the skirmish AI (the start planning: ~29 candidates x an opener plan each). Added [ANV-CPU] (AI time per update, mean/max per minute, units). Next: a long headless game to find the loops that grow with the unit count (SpotLife per free spot x our units, OursThreatened's kill walk per enemy, comparative advantage over all builders) and cut them.
- **Owner's friend game (2026-11-27 01:42, Supreme Isthmus, Anarva vs [AoW]Vritrasura + biong; replay analysed with the new FACT/SHAPE lines):**
  - Economy fine to minute 12 (31.9 M/s at 14:00); from 13:45 to 25:00 both factories sat with EMPTY queues (FACT q0) while "executing", both banks full (1850/1850 M, 2265/2265 E): production 990 -> 305/141/52/0 metal/min, army 346 units flat from 16:00, power 59 -> 4, labs dead 22:52-23:46. Cause: a factory order was issued once and trusted (`buildIssued`); orders lost on the way (delayed under the 100% CPU, or the finish-time dequeue of the same type) left the factory idle until the task timed out (~70 s per unit). Fix (core): re-issue when the queue holds no build a check after the order. Not a skill gap - a production bug.
  - Squad shape (SHAPE): the players' biggest squads aspect 5.3, ~520 long (lines); ours 2.0, 110-170 (clumps) - matches the owner's screenshot (#119); facing ~50 deg, not conclusively perpendicular (one game).
- **T2 lab (owner: "you cancelled t2 lab 5 times"):** friend game - armalab job failed to start 42 times (constructor 592 away, still, empty queue: lost orders), lab stood at 17:09 vs the opponent's 10:41. BARb's watchdog answered a lost order with a nudge away (counted as a failure, job aborted after the retries, site blocked). Now it re-sends the same order ([ANV-REISSUE]). Untested (owner's BAR open).
- **Expansion first (owner: "change the way you think then", after the Vritrasura replay view):** the constructor value no longer scales spots by our army's map control (the raid model SpotLife already prices raid risk - counted twice, far spots read worthless early) and no longer zeroes when one constructor is idle or assisting (the marginal gain over all constructors already counts it; the gate read 0 most of the friend game: 2 constructors by 5:40 vs Vritrasura's ~15). Untested (owner's BAR open).
- **CPU (#121):** [ANV-PROF] found Scout::Update at ~90% of the script (1373 ms per game minute, 34 ms at once by minute 4): its greedy pick loop rescanned every cell x asset x earlier pick at every pick. Now each cell's fixed value is computed once and the direction term updated per pick: 158 ms/min, max 3 ms; the AI's mean update 1.14 -> 0.42 ms (swe51). The worst update (29-30 ms) is now in the core (builder job picks next). swe51: 6 constructors but 3 extractors at 4:00 (BARb 4 and 8).
- **swe52:** a new pick counts as a fresh order (the re-send had put an old solar back over a just-picked extractor, spectator swe50): income level with BARb at 4:00 (15.8 vs 15.8), extractors 6 vs 6, total value 3065 vs 3024; stopped on army (220 vs 344). Constructors still spend long on GUARD (assisting the plant). CPU: per-frame cache of the production facts the job valuation looped all units for, per candidate.
- **swe54-56:** DefenceGain (fighters valued by raid losses prevented); factory re-send only after two empty checks (early re-sends duplicated builds); the core's value horizon at least the raid model's life of our extractors (swe55: constructors picked nano turrets 35 vs extractors 16 - extractor 546 vs nano 151; swe56: extractor 135 picks, nano 2, median extractor 52 vs nano 1969). swe56 still 4 extractors vs 8 at 4:00: metal at 0 from 3:00 (the plant drew the bank against extractor builds), far spots first (683-1035 while a 246 spot waited). Now: the factory is passive in a metal stall while an extractor is being built.
- **swe58-59:** extractor metal discounted for energy only while energy binds (swe58: 4th extractor at 143 s vs 202); defence value just in time (swe59: at 4:00 army 330 vs 129, buildings 1700 vs 1390, total 3160 vs 2709, kills ours; stopped on income 11.2 vs 18.1 - extractors 4 vs 7: a constructor took 76 s to cover ~800 elmos to its extractor, cause unknown; [ANV-PICK] now logs unit id, position and speed).
- **swe60-61 (unit ids in [ANV-PICK]):** a constructor assisted the plant's next constructors for 90 s at speed 0 - the assist was valued as an undiscounted extractor while the real extractor job carried the energy-binding and kept-share discounts: now priced alike. swe61: income ahead at 3:00 (12.9 vs 8.9), army 93 vs 360 (BARb army-heavy); stopped on army. Constructors still flip jobs (#1252: extractor -> nano -> llt within 70 frames): they re-pick every ~15 frames and the nano's build-power value rides an "overflow" that jumps whenever the plant is between builds, over the raid-model horizon (2331 s). Next: build power valued on sustained overflow only; the army/expansion balance (army 93-330 vs BARb 129-581 across swe57-61 while income swings with it).
- **swe62-63, why constructors don't claim:** build power on sustained spare metal (swe62: fewer flips, still 3 extractors at 3:00). [ANV-MEXVAL] (swe63): the extractor job's window is the value horizon H, 275-340 s (once 34653), because the raid model's life of our extractors is short (army away -> each raid clears every exposed site -> life = time to the first raid, floored by the threat horizon). So V = yield x ~300 - cost = 260-450 and assisting the plant's next constructor (90-213 builder-ms/metal) beats claiming (107-250). The model is wrong twice: a raided spot is rebuilt and keeps producing (its value over the horizon is yield x H - raids x RaidLoss, not yield until the first raid - RaidLoss already counts cost + yield until rebuilt), and H swings 275 -> 34653 between calls. Next: value an extractor over a stable horizon net of expected raid losses (raids = H / life x RaidLoss), the same in the script's constructor value and the core's job value.
- **swe64:** assisting a unit in a factory valued as joining it (factory power as B) - constructors now pick extractors (76 vs 8 nano, 1 assist), 5 extractors built by 208 s, but 2 lost to raids (3 standing at 4:00 vs BARb 6); army 110 vs 626, kills 0 vs 1; stopped on income 8.9 vs 15.8. The economy side now claims; the open side is the army: too little (the plant's fighter value) and not defending the claimed spots.
- **swe65 and the pattern (CLAUDE.md: "patching one part of a system whose parts depend on each other"):** unfloored DefenceGain read ~10000 (a spot with no army near "lives" seconds after the first raid, so any defender looked huge); the plant's first unit was a Whistler (strength alone doesn't say it can fight raiders); army 480 vs 360 but extractors 3 vs 8, income 8.9 vs 20.4. Since swe53 the plant has swung between constructors only (army 31-110) and army first (extractors 3) as the constructor value and the fighter value were each patched on their own model (SpotLife floors, horizons, discounts). **Next, as one design:** one ledger for the plant's choice - the metal per second each option adds to what we keep over the same horizon: a constructor's claims (yield x time held, raided spots rebuilt: yield x H - raids x RaidLoss), a fighter's protection (the raid losses it removes on spots we hold, from the same raid model, only against what it can fight: surface dps vs surface raiders), both on the same horizon and the same raid model; no separate floors.
- **swe66, one ledger (SpotRaids for constructors and fighters):** the plant alternates Blitz x2 / constructor x2 like the winners; at 3:00 extractors 5 vs 5, income 12.3 vs 13.5, army 330 vs 386 - the balance holds; defence values 1750-2300 (sane); CPU max 32 ms at 4:00. From 3:00 the fights were lost (kill share 0.14 vs 0.75), 2 extractors died, energy ran short: income 6.6 vs 20.4 at 4:00. Next: the army's fights (Command) - where it engages and whether it defends the claimed spots.
- **swe67, the most even game:** factory re-send after the measured start delay (0 re-sends, 0 phantom losses). At 4:00 kill share 1.00 vs 0.00, damage 0.63, total 2960 vs 2955, buildings 1525 vs 1470, army 440 vs 480, extractors 6 vs 7, income 13.5 vs 18.1; stopped on energy short.
- **swe68:** energy binding measured at the build power on energy jobs (none: full discount). Energy still: 3 solars by 113 s and none after; from 2:20 the energy job offered was an advanced solar (120-376 vs extractor 72-2669 builder-ms/metal) with 750 banked (not binding then), none finished; short at 4:00 (110 vs 180 E/s), army 220 vs 580, income 7.7 vs 18.1. Next: energy built ahead of the draw it will meet (the plan's forecast, as the plant and constructors grow), in plants that come online in time (a solar now vs an advanced solar later).
- **swe69:** energy binds ahead when nobody is on energy: no energy shortage at 4:00 (120 vs 111 E/s); army 440 vs 215, total 2585 vs 2165; income 13.5 vs 18.1 (extractors 5 vs 7): the plant built fighters first (army 330, 1 constructor at 2:00) - the defence value prepares for the earliest possible raid (~102 s, Opening::raidArrive) while BARb's first raids come ~3:00. Next: the raid timing measured or bounded by what BARb must first build (its raiders' count by then).
- **swe70:** the commander counts as a raid answerer near it (1v1 commander at home): constructor first again; at 3:00 income 11.2 vs 11.2, total 2395 vs 2386, buildings 1205 vs 1140, army 330 vs 386 (14% behind - the stop); energy short at 3:00. The closest 3:00 of the series.
- **swe71:** marginal metal while energy binds = 0: energy kept up (150 vs 158 E/s, no shortage); army 660 vs 301, total 2920 vs 2491; income 13.5 vs 18.1 - extractors 5 vs 7, constructors 3 vs 5 (no extractor 96-209 s; the plant leaned to army). Next: constructor count - the constructor's value against the army when we already lead in army (the defence value's diminishing return as the home answer is already fast).
- **swe72:** Command's stay-home on DefenceGain (460 stay-home decisions): at 4:00 kill share 0.60 vs 0.27, army 440 vs 355, buildings 1357 vs 1150, total 2657 vs 2455; income 11.2 vs 13.5 (extractors 4 vs 5, constructors 3 vs 4; the plant 8 Blitz : 2 constructors, the first three Blitzes before any constructor). The closest 4:00 of the series.
- **swe73:** constructor value recomputed at the plant's choice - the first unit was still a Blitz; 4 constructors but 3 extractors at 4:00 vs BARb's 7 constructors and 8 extractors; kills 0.17 vs 0.67, income 8.9 vs 20.4. Large game-to-game variation (BARb's own mix varies: 4-7 constructors by 4:00 across swe70-73).
- **swe74:** first-raid term retired; the first unit is still a Blitz at 2752: it is the global share term - S 0 vs an unseen floor E 747 (the raid model's raiders if BARb spent all income on them since its lab), the first fighter lifts the win share 0 -> 0.29 of the whole stake. Next: the unseen floor counts the raiders that could have arrived by now (built early enough to walk here), and no enemy at all means no fight value.
- **swe75:** unseen floor counts arrivable raiders; no enemy -> no share value: constructor first; at 3:00 income 13.5 vs 13.5, army 186 vs 172, buildings 1365 vs 1000, extractors 5 vs 5 - the most even 3:00, lasted to 5:00 (total 3865 vs 3793). Then BARb's raids won (kills 0 vs 1.00), extractors 4 vs 9 at 5:00; the plant made 6 Rovers in a row (Rovers lose to Grunts). Next: which fighter against the raiders seen (unit facts vs Grunts), and holding the claimed spots after 3:00.
- **swe76:** square-law fight value (SquareShare) in production, commander out of the plant's strength: no Rover run (one Rover as scout), constructor first; at 3:00 income 13.5 vs 13.5, buildings 1390 vs 1150, total 2526 vs 2195, constructors 4 vs 3 - stopped on army 141 vs 215 before any fight (kills 0/0). The first Blitz at 2:49.
- **swe77:** raid floor at the ready time had no effect: stakeSurf = stake x eSurf/eAll is 0 with nothing fielded (Blitz 1.87 vs constructor 4.47 at 2:20, first Blitz 175 s, army 141 vs 301 at 3:00; buildings 1310 vs 1000). Fixed: nothing fielded -> the stake is all surface (the raid model's threat).
- **swe78:** nothing fielded -> surface stake: first Blitz at 2:20 (before the 164 s raid), 4 Blitzes then a constructor; at 4:00 income 18.1 vs 18.1, extractors 7 vs 7, constructors 4 vs 4, army 550 vs 395, total 3250 vs 3110, kills 0.50 vs 0.25 - the best 4:00 of the series; stopped on damage share 0.44 vs 0.56.
- **swe79:** detach by value (0 detachments); Blitz first then 4 Rovers: the raid model took Armada's Pawn (every faction's labs) and the unseen mix was our own factory's units (Rover 'taken 0.19') while the enemy is Cortex; at 4:00 income 11.2 vs 18.1, buildings 1050 vs 1720. Fixed: the enemy's side from the setup (AiEnemyCommanders) for both.
- **swe80:** enemy side from the setup (raid model: Grunt from corlab at 117 s; mix: Cortex units): lasted to 5:00, total 4281 vs 3741, buildings 2075 vs 1930; stopped on income 15.8 vs 20.4 and damage (0 dealt by 4:00): the Blitzes went one each to unseen far spots, 8 raids 'target gone' killing 0. Fix: their expected extractors fill the unseen spots nearest their base first (they claim as we do).
- **swe81-82:** no game (script: shadowed variable, then a rename that hit two other functions - fixed).
- **swe83:** raid spots filled nearest their base; stopped at 2:00 on total 1191 vs 1446 (buildings 460 vs 650): with Cortex's raid model (Grunt 121 -> 203 s) the opener took a third extractor before the lab (lab 98 s vs 72 s in swe78), then the plant's first unit was a Rover as scout (31.2 per metal vs constructor 17.2) and the second a Blitz (19.9 vs 6.7: E = our own Rover's 60 through the 'unseen at least as strong as we are' floor, against the whole stake). Next: the scout value at the first pick, and the unseen floor counting our scouts.
- **swe84:** warning scout just in time: three constructors first (as winners); stopped at 2:00 on total 1185 vs 1546 - the start (640,944) with three commander extractors and the lab at 98 s; replay view ea25036b: both winners took two extractors 120-167 out at 9.5/16 s, lab 56-69 s. Cause: the opener's tail (constructor claims) at hold ~0.4 over the whole horizon read 0 at almost every start while commander extractors counted in full. Fix: a claim yields in full until a raid can arrive.
- **swe85:** tail fix alone left the start unchanged (tail still 0; inputs now logged). Found: a constructor 'died' at 1% at our plant (attacker -1) - a delayed factory order and its re-issued copy both arrived and the finish's cancel destroyed the started copy (also swe83's Rover). Fix: re-issue removes any copy before building.
- **swe86:** remove-first re-issue destroyed the delayed original (first order 34+ frames, re-sent at 1 s): two constructors lost, lab's first unit 4 s late. Reverted; before a measured delay the re-issue waits one build time. Tail inputs: each claim charged a whole constructor (162) against a ~265 s horizon -> tail 0; now charged its working-life share (ProducerLife).
- **swe87:** re-issue fix holds (0 re-issues, 0 cancelled builds). Start still the corner (640,944): ProducerLife at frame 0 is its 126 s prior (no change from the life share), and the tail's hold (kill time / answer time, a probability, 0.37-0.69 even 200 out; the commander at home ignored) discounts constructor-claimed spots while the commander's own extractors count in full. Next (one design, not one more term): the opener's start/lab/claims valued on one raid model - the EcoPos ledger (SpotRaids with the commander answering) for every producer, commander-built or claimed, over the same horizon.
- **swe88:** tail on Value's raid window: hold 0 at every spot (the window's raid grows at their full income in raiders forever; Grunts 3.35 strength/metal vs our answer Blitz 2.33, so it never closes), tail 0, start unchanged and a worse opening (income 4.3 at 2:00) - reverted. Finding: the opener's raid model has the enemy spend all income on raiders; the start choice is then decided by commander-built income alone. Next: the enemy's army share of income in the opener's model measured (seen army metal / their income) or bounded like ours.
- **swe89:** opener on one account of the lab's output (army 6.3 -> 4.2 M/s as constructors are added) and one raid window: the window still spans the whole horizon (151-164 s) at every start - with equal army metal, Grunts (3.35 strength/metal) outgrow our answer Blitz (2.33) forever, so every claim nets -114 and the start stays the corner (2:00: 1185 vs 1580). Remaining over-assumption: their whole army raids our spots continuously; it also holds their own, as ours does. Next: their raiding share = the share of their army that our spots draw (symmetric with our ops: raids vs holding), and the per-metal comparison the live production uses (it picks the unit by value against what is seen, not one answer unit).
- **swe90:** tail kills limited by raid damage (as Value): claims now net ~+16..-18 each, still below a constructor's 162 -> tail 0, start still the corner. Found: (a) the start moved to the corner at swe80, when the raid model began reading Cortex's Grunt (raid 121 -> 203 s, not Armada's Pawn 108 -> 164 s): a later raid makes the commander's extra extractors before the lab safe; through swe78 the start was (832,2392), lab 72 s. (b) The opener valued the bot lab above the vehicle plant all opening (73559 vs 27701 over 1476 s ... 6890 vs 5961 over 574 s) and the vehicle plant edged ahead only at 464-482 s (6456 vs 6240) - built at 80 s. Unit facts: Pawn 3.38 strength/metal = Grunt 3.35, Blitz 2.33. The lab values swing x10 with the horizon (a term that blows up at long horizons). Next: that term, and the horizon at the start (owned metal / their income + crossing) for a choice that lasts the game.
- **swe91:** horizon counts the commander before it spawns (start H 1623, was the crossing time ~265): the start moved to (1408,2800) and the opener chose the bot lab (Pawn = Grunt per metal), lab 82 s, 4 extractors at 2:00 vs 2. Stopped at 2:00 on total 1090 vs 1551: energy short (57 vs 90 E/s; one solar before the lab), and the lab's second unit an anti-air Jethro with no air seen.
- **swe92:** no Jethro (ground power needs a ground weapon); three constructors first; stopped at 2:00 on total 1075 vs 1501: an energy stall - 793 metal banked with 1/1200 energy at 2:00 (BARb 263 metal, 383 energy). The opener built one solar before the lab and judged the gap carried by the bank; after the lab the commander assisted the lab (1:30, E 625) and the constructor kept picking extractors with E 0-6 while the builder's energy price stayed at the converter rate (pE 0.0688) and no plant appeared among its options. Next: the builder's energy price when energy binds = the metal it unblocks (the shadow price), not the exchange rate; and why the constructor's options held no energy plant.
  Fix: the energy planner's 'plant needed' test priced a plant at all our build power (lab included: ~6.5 s) - now at the build power on energy jobs + one builder (as AnarvaEnergyBinds).
- **swe93:** energy need at the building build power: no stall (2:00 E 364, 77 E/s; solars at 100/126 s after the lab); total 1335 vs 1625 (gap 18%, was 25-30%), buildings 615 vs 790; 621 metal unspent vs BARb 229. The gap opens before the lab: at 1:00 static 305 vs 550 with the commander the only spender (extractors at 43/62 s ~19 s each with the walk, lab 81 s; winners 56-69 s). Next: the commander's spending rate before the lab - its walk to the third/fourth spots against starting the lab sooner.
- **swe94:** extractor-before-lab judged by the two plans' values: **lab at 45 s** (winners 56-69 s, was 81-100), lasted to 3:00 (first since swe78): total 2180 vs 2186, buildings 1240 vs 940, income 10.0 vs 8.9; stopped on army 0 vs 386 - four constructors and a Flea, the first Pawn at 3:05; an Incisor (their vehicle plant) killed our home extractor at 178 s. The raid model expected 136 s; a Pawn's defence value read 458 at ~105 s and 2 at ~150 s (raid overdue, none seen), while the commander was 470-750 from base from 1:00 (turret ~890 out at 2:20; 1v1 winners median 276 at 3-6 min). Next: (a) why the defence value collapses once the raid is overdue with nothing seen (it should hold - unseen is not absent); (b) the commander's home defence as a cost in its job choice.
- **swe95:** raid answer only from units that beat a raider: first Pawn at 152 s (was 3:05), but army 54 vs 386 at 3:00 (income 11.2 each, bank 6, buildings 1195 vs 940): Pawns 18-27 s apart - in a metal stall the factory went passive while any extractor was built (a fixed priority, swe56). Fix: passive only while the lab builds a constructor (a fighter was chosen over more extractors).
- **swe96:** factory passive only for constructors: Pawns at 152/182/191/201 s (first gap still 29 s); at 3:00 army 54 vs 386, metal 0 but **energy bank full (1422 vs BARb's 360)**: energy now overbuilt (solars 155 metal each) - the plan's need test at the building build power fires while the bank is still refilling. An Incisor killed the home extractor at 187 s (two Pawns pulled back: 'enemy 11148 ... pulled back' twice). Next: the energy need test against the bank's trend (a filling bank needs no plant), and the Pawns' fight against one Incisor (2 Pawns 364 strength vs 277: should win).
  Correction: energy was not overbuilt - the plan's draw was 184 E/s against 131 income; the bank filled because every build stalled on metal. Metal is what binds: 3 constructors (71/104/139 s) made one extractor by 3:00 (picked 76 s, built 148 s; next picked 107 s, built 181 s) - the bot lab's constructor moves 36 (vehicle 54) and the free spots were 843+ out (travel 40 s + build 22 s), and the first pick read 'yield -0.21 ... V -521' (an extractor valued below zero: its energy upkeep priced above its metal in the stall?). Next: that negative extractor yield's inputs; constructor speed in the lab choice (the tail has it - check its claim times against these).
  Fix: AnarvaEnergyBindTime returned 'forever' with no builder on energy (my swe69 change), so extractors read worthless (spendable 0, yield -upkeep); now the bind lasts what the energy builders plus one more need (as AnarvaEnergyBinds).
- **swe97:** energy bind time with one more builder: extractor values positive again (yield 1.5-2.1, V 1476-2467); at 3:00 total 2102 vs 2336 (gap 10%, closest of the lab-45 s games), buildings 1110 vs 1090, income 11.2 vs 13.5; stopped on army 162 vs 386 (Pawns 152/168/177 s + a Hammer). BARb: 2 constructors, 5 extractors; ours: 4 and 4 (claims at 146/169 s; solars, a nano and a radar between). Next: constructors' output per constructor against BARb's (what each built, 70-180 s), and the plant's army-vs-constructor split at 2:00-3:00.
- **swe98:** raid spots on their side count their unseen army (no effect before 2:00: no army yet). Stopped at 2:00 on income 6.6 vs 8.9 - extractors 2 vs 3 (BARb took 3 this game; 2 in swe94-97). The opener: extractor, solar, lab at 45 s; winners 3 extractors + 2 solars, lab 56-69 s. The lab-now plan's tail expects constructors to claim the nearest spots (~68 s for the first), but the commander takes those after the lab (67 s) and the first constructor's claim was 843 out, built at 148 s: the commander's post-lab work is missing from the plan, so the tail double-counts the near spots. Next: the plan continues the commander after the lab (it claims the nearest free spots at its own speed, the constructors the next ones).
- **swe99:** tail claims include their plants' build time: opener unchanged (lab started 25 s); stopped at 2:00 on income 6.6 vs 8.9 (total ahead 1780 vs 1469). The three constructors built three solars (79/94/118 s) and no extractor by 2:00: energy 124 vs 97 E/s with extractors 2 vs 3. The energy plan's extraE (energy to spend the metal bank, 449 at 1:00) queues plants ahead of the extractors that grow income. Next: the bank's extra energy only as far as the bank will really be spent at that rate (the spending needs build power that is on these plants), and the constructors' extractor-vs-plant pick in that state.
  The constructor's first pick (74 s): a nano at 375 builder-ms per metal over an extractor at 74921, while [ANV-MEXVAL] valued the extractors 45-83. No extractor cap (mexMax unlimited); the 74921 looks like joining the one extractor task the commander held - a fresh task for the next free spot is made only when a builder asks for metal work (UpdateMetalTasks), after the pick (#118 residue). Next: log the extractor candidates per constructor pick (task owner, join vs new) and make a new spot task available to every constructor pick.
  Fix: MakeEconomyTasks' once-a-second-per-cluster throttle (BARb) removed - every builder pick asks for its own extractor task.
- **swe100:** no metal-task throttle: **income 15.8 vs 11.2 at 3:00**, extractors 6 vs 4, buildings 1210 vs 1140, CPU max 17.8 ms; stopped on army 0 vs 240: two Flea warning scouts at 79 and 59 per metal (~2000 each for 21 metal) beat Pawns (18.7, 14.9) with no army to answer a warning. Fix: a warning (scout or radar) is worth min(warning, the answer's delay), nothing with no answer (EcoPos::AnswerDelay).
- **swe101:** warning value by answer delay: no Flea; stopped at 2:00 on income 6.6 vs 8.9 (extractors 2 vs 3; total 1780 vs 1396): the first constructor (74 s) was offered no extractor task at all (nano 173, assist) - UpdateMetalTasks ran before the pick and made none. Logging the spot predicate's rejections ([ANV-MEXNONE]).
- **swe102:** (ANV-MEXNONE never fired: the first constructor got its extractor - swe101's empty pick was task order, not the spot test.) **At 3:00 income 18.1 vs 11.2, extractors 7 vs 4, buildings 1465 vs 890, total 2569 vs 2136** - the economy now leads clearly. Stopped on energy short at 3:00 (income grew to 7 extractors faster than plants: 138 E/s) and army 54 vs 386 (five constructors, one Pawn). Next: production to spend the income - one lab's build power can spend ~5 M/s of Pawns against 18 M/s income (players add a second lab or assist it); energy ahead of the extractor growth.
  Why army 54: after the first Pawn the unseen floor read E 610 then 1123 against our 182 (BARb's real army 386) and a Pawn fell to 0.94-0.54 per metal (far below parity the square law gives one more unit almost nothing). RaidFloor grows at min(raidRate, OUR income / raider cost): with our income 18.1 against their 11.2 the better our economy, the bigger the enemy we imagine - self-defeating; and no armed enemy was seen by 3:00 (no scout: the Flea's warning value is now 0 with no answer). Next: (a) the floor's income is theirs (their extractors seen / the spots they can hold by now: EcoPos::theirs), not ours; (b) a scout's information value when the enemy army is unseen (what it saves us mis-building), separate from the raid warning; (c) a fighter valued over the climb to parity, not one unit's marginal far below it.
- **swe103:** FighterShare (a fighter's share of the climb to parity): Pawns from the 3rd unit (105 s); at 3:00 total 2607 vs 2186, buildings 1615 vs 940, income 11.2 each; stopped on army 162 vs 386. The lab's units 16/23/33 s apart with metal 0-13: in a stall the engine shares metal by build power - commander + four constructors (~620) against the lab's 100 - and the builders' jobs are compared only with each other, never with the lab's current unit. Next: in a metal stall a builder's job gets metal only if its value per metal beats the lab's current unit's (Production's value per metal, passed to the core; same units: metal-eq per metal), else passive - a value comparison in place of the 'makes no metal' rule.
  Fix: in a metal stall the lab's fighter and the extractor jobs are compared by value per metal (script's pick value per metal -> core SetArmyVpm; extractor job V / cost stored when valued): the lower one goes passive.
- **swe104:** stall split by value per metal: no effect - the plant chose constructors (five by 3:00, one Pawn): army 54 vs 386, income 13.5 each, buildings 1470 vs 1140. The fighter's value still rests on the unseen floor (no armed enemy seen by 3:00). Next as recorded: the scout's information value, then the floor from what scouting shows.
- **swe105:** scout information value: a Flea at 151 s (info value 2890, 68 per metal) died at 165 s 845 out to one Incisor - it saw only that one. Army 54 vs 386 at 3:00 (three Pawns from 158 s), energy 0 banked at 2:00 (a stall again), buildings 1290 vs 790. The plant's fighter values rose once E was seen/floored (Pawn 29.9 per metal) but came too late: BARb's army is built from ~80 s while ours starts after the constructors. Next: compare with the winners' replay timing (first armed unit ~78 s; lab makes 2-3 constructors then a unit every ~3 s) - the plant's fighter value before any enemy is seen.
- **Replay view (107 1v1 winner team-games):** first armed unit median 95 s (q1 76), 1 constructor before it, 3 constructors and 341 army metal by 3:00 - interleaved. Ours: 3 constructors first, first armed 150-196 s, army 54-162. Our just-in-time defence gate opens ~103 s, but at that pick the Pawn read just under a constructor (10.1 vs 12.0, swe102) and constructors kept winning by small margins after. Next: the constructor value's terms at picks 3-6 against the Pawn's (what keeps the 4th-5th constructor ahead while the army is 0).
- **swe106:** DefenceGain over the ledger's claims: lasted to 4:00 (first since swe94); the first Pawn 3rd (105 s); stopped on army 75 vs 515 at 4:00. Constructors won the later picks by narrowing margins (5.21 vs 5.11 ... 3.23 vs 1.48) - 6 constructors vs BARb's 4 but **4 extractors vs 8** (income 11.2 vs 20.4, dmg in 376): constructors are not turning into extractors under BARb's army. Next: why six constructors hold four extractors at 4:00 (their jobs and deaths 3:00-4:00), and the constructor ledger's claims against the raids actually seen (lossPos) once raids come.
  The plan vs its execution: the chosen start's tail expected claims at 104/132/154 s with the raid window 0 (it assumed 3.7 M/s of the lab's output on army - Pawns hold), while the live plant spent ~0.5 M/s on army and kept building constructors: claims came at 156/169 s and then none by 4:00 under BARb's 515 army. Next (one design): the plant and the opener share the constructor/army split - the opener's tailArmyMps (the split that maximises its plan) is what the plant follows, or the plant's choices feed the opener's model; the claim times modelled from spot to spot at the constructor's speed, not from home.
- **swe107:** the plant follows the plan's split (0.48 army): judged before the choice, the first unit was a 270-metal Warrior at 47 s, no constructor until 108 s - income 6.6 vs 8.9 at 2:00. Fixed: judged on the mix after each choice (a constructor first).
- **swe108:** plan split judged on the mix after each choice: a constructor first, then a Rocketeer and Pawns from 105 s (winners' first armed ~95 s). **At 4:00 army 336 vs 258, damage share 0.64 vs 0.30, buildings 1735 vs 1240, total 2901 vs 2448** - the best 4:00 of the series. Stopped on income 11.2 vs 13.5 (extractors 4 vs 5, constructors 3 vs 5; metal 0 banked vs BARb's 754). Next: the claims' pace - bot constructors (speed 36) on far spots; the plan's claim times from spot to spot.
- **swe109:** claims timed at the constructor rate the split leaves: the plan's split rose to 0.59 army (slower claims pay less, so more army) - the opposite of the intent; a Hammer second, income 11.2 vs 15.8, army 292 vs 626 at 4:00. Reverted to swe108. The claims' pay is what is too low (each claim's yield over the horizon net of raids and constructors), not their timing alone.
- **Constructor view (swe108):** the commander built 3 of our 4 extractors by 4:00 (13/67/103 s); the first constructor (72 s) picked a nano (205.7 vs an extractor's 225.4 builder-ms per metal) and built it 75-177 s; the first constructor extractor was claimed at 164 s, done 226 s. The nano's value counted the start bank (450) as a rate over the whole horizon. Fix: build power's value takes the income surplus over the horizon and the bank once.
- **swe110:** build power's value with the bank once: no nano before 4:00; constructor claims at 131/171/215 s; extractors 5 vs 5 at 3:00; **army 498 vs 562 at 4:00** (the closest); income 13.5 vs 18.1. Stopped on damage share 0.12 vs 0.88 (taken 1080, dealt 151): our Pawns chased - three ops 'target gone', 0 killed - while BARb's raiders hit our extractors (one lost 838 out at 230 s). Next: the fight - catching raiders (Pawn 87 vs Grunt 81, Incisor 85: equal speed, a chase never closes; Command's catch-time test) and holding the spots they raid (defend where they strike rather than chase).
- **swe111:** a moving raider a target only if caught before it reaches its side: no chase ops; the army held home (stay home x5, hold at the base). Stopped at 3:00 on army 238 vs 386 (swe110 with the same plant: 336 at 3:00) - within the game-to-game spread; damage at 3:00 small both ways (58 / 13). The mechanism did what it was meant to; its effect on trades needs games past 4:00 to read.
  Spread (swe110 vs swe111, same code, split 0.48, same start): the lab's 2nd unit was a Rocketeer then Pawns (swe110) vs a Hammer (artillery, speed 46) then a constructor 42 s under a metal stall (swe111). The fighter type tips on near-equal values; against raiders a slow artillery unit answers nothing. Next: the fighter's value against what it must answer - raiders that move (its catch, as Command now judges it) - in the plant's SurfPower (gapDmg/reach treat range, not the chase).
- **swe112:** faster enemies reached in the share our speed covers: the 2nd unit a Rocketeer (no Hammer); **army 498 vs 398 at 4:00**; stopped on income 12.3 vs 18.1 and damage 0 dealt vs 1429 taken: the army never fought - three ops 'target gone' after 7-11 s (raiders out of sight before we arrived) - while Grunts killed our far extractors (1352-1810 out, 177/227 s) and a constructor; the army held by the base (hold point: mean distance to the extractors and the base). Next (tactics, one design): where the army stands - the spots the raids will hit (SpotRaids per spot: the expected loss), not the mean of all; and an op on a raider that keeps sight (the last seen position and heading) instead of ending when it leaves view.
- **swe113:** hold point weighted by the raids expected per extractor: it moved out to (1184,1776) by 3:00; the army **dealt 590 damage** (0 in swe112), damage share 0.40 vs 0.60; income 18.1 vs 20.4, extractors 7 vs 8, buildings level at 4:00; stopped on army 465 vs 746. One raider (enemy 16523) drew four ops in a row on our side, each 'target gone' in 2-6 s: it stays on our side (the escape test keeps it) and leaves sight each time. Next: an op on a raider that has left sight goes to where it can be (its last position and heading, its speed x the time since) rather than ending, and the same raider is not re-targeted while that holds.
- **swe114:** a raider lost while moving is a target again only when it stands: no repeated chases (2 ops). At 4:00 army 444 vs 538, damage share 0.17 vs 0.83, income 11.2 vs 15.8 (extractors 4 vs 6); an extractor and a radar 838-895 out lost at 210-214 s to a Grunt the army didn't meet. Within the spread of swe110-113; the fights against raiders at our far spots are still lost - the army is not where they strike when they strike.
- **swe115:** SpotRaids at least the raids measured near the spot: the first losses came after 4:00 (260 s), so it had nothing to act on before the stop. At 4:00 army 594 vs 735, buildings 1990 vs 1870, damage 54/147; stopped on income 13.5 vs 19.2 (extractors 5 vs 7, constructors 3 vs 4). The lasting gap at 4:00 across swe108-115: BARb's 7-8 extractors to our 4-7 - its vehicle constructors against our bot constructors (36 vs Cortex's 54ish) on far spots.
  Constructors (unit facts): Armada bot armck speed 36 / build power 80; Cortex vehicle corcv 51 / 95 - BARb's expansion runs 40% faster on foot. Armada 1v1 winners against Cortex (replays.db, side labels noisy): first lab armlab 7, armvp 5 - the bot lab is common among winners, so the gap is how they expand with it (the commander's extractors, claim order), not the lab. Next: a replay view of Armada bot-lab winners vs Cortex, extractors and who built them to 4:00, against ours.
- **Replay view (60 bot-lab 1v1 winners, 4:00):** extractors median 8 (commander 3), constructors 5, army ~341 at 3:00 - two streams from the lab at a total the income carries. Ours: 3-4 constructors, 4-7 extractors, the lab stalled on metal - the same army share, less volume. Next: why our lab output is lower at the same income (the metal stall split among builders; the extractor-vs-lab stall rule; the commander's non-producing jobs - radar, turret, nano).
  Static spend by 4:00 (60 bot-lab winners, median): extractors 400, energy 738, lab 470, radar 60, other 83, nano 0 (q3 230). Ours (swe115): extractors 250, solars 930, nano ~210, radar, a turret, lab. Energy is alike (low-wind map: solars); the gap is extractors (half) and an early nano the winners don't buy. Next: the nano's value before 4:00 against a constructor's (both build power: the nano stands at the lab and assists, a constructor claims) - on the plant's ledger, not the core's overflow rule.
- **swe116:** plan split both ways (4 to fighter, 2 to constructor): lasted to **5:00** (first since swe80). **At 4:00 income 18.1 vs 13.5, extractors 7 vs 5**, constructors 5 vs 6, buildings 1800 vs 1240, army 432 vs 570. At 5:00 income level 18.1, army 507 vs 906 - BARb pushed into our base (nano 249 out and a solar 136 out lost), damage taken 4136 vs dealt 640; stopped on army. Next: the defence of the base against a push (the army's fight when the enemy comes to us: the commander, the hold point, the towers), and the plant's response to BARb's army growing past ours (E seen 906).
  Fix: the formation step kited every unit in contact to its own range from the nearest enemy - also when outranged (inside their range anyway, and the move every tick stopped the shooting: kited 6 / fired 3); now only when we outrange it.
- **swe117:** kite only when outranging: no kiting (kited 0); contacts now 'noReply outranged' - Pawns (180) hit by Incisors (230) with no reply. Stopped at 4:00 on army 390 vs 484, income 8.9 vs 15.8: five constructors but three extractors (two far ones lost at 228/251 s). Within the spread of swe110-116. Next: an outranged unit in contact closes on its attacker (the squad's fight order toward it) or leaves - standing still under fire it does neither; and the plant's choice against Incisors (Rocketeer 475 / Hammer outrange them).
- **swe118:** an outranged unit under fire closes on its attacker: no noReply/outranged in contact; **damage share 0.58 vs 0.42 at 4:00** (993 dealt / 729 taken), an Incisor killed. Stopped on income 8.9 vs 18.1 (extractors 3 vs 7; the home extractor lost at 180 s, claims behind this game).
  swe118 home extractor lost at 180 s: the army (3 units, 228 metal) stood ~230 from it and did not stop it; the commander was 559 out building a turret and extractors (974 by 4:00 vs bot-lab winners' farthest median 322, q3 1392). Next: the army's response to a raider on a home producer inside its reach (the op launch while holding), and the commander's distance in its job value (its home defence as a cost).
  The raider at home: Command skipped it with two Pawns (strength 1.4 vs the Incisor's 2.2: gain -59 by the square law) and took it once a third came (2.6 > 2.2: killed, 120 metal) - after the extractor died. The commander (559 out, building) would have tipped it. Next (core job valuation): the commander's home defence as a cost of a far job - its strength missing from the fights at home for the job's walk and build (SpotRaids with and without it, the ledger's raid model).
- **swe119:** home's raid losses as a cost of the commander's far jobs: 32 redirects; the commander 199-330 from base after 3:00 (was 559-974). At 4:00 buildings 1810 vs 1380, total 3238 vs 2985 (ahead); army 378 vs 600, income 8.9 vs 15.8 - far extractors (838-1074 out) and a Pawn lost at 162-199 s to Incisors and Rovers. Stopped on army.
- **swe120:** tower value on the shared ledger: no tower before 2:00, so no effect yet; stopped at 2:00 on income 6.6 vs 8.9 (extractors 2 vs 3 - BARb took three early this game; total ahead 1755 vs 1546). The 2:00 extractor count is the opening's spread (2-3 across swe94-120): the commander's third extractor before or after the first constructor's.
- **swe121:** their unseen extractors capped: the core horizon still swung (803 -> 2905 -> 731 -> 3585 -> 744 s): it was max(ProducerLife, mean SpotLife), and SpotLife moves with where our units stand. Stopped at 4:00 on damage share 0.07 vs 0.93 (far extractors 838-1761 out and a constructor lost); army 378 vs 344, income 13.5 vs 18.1. Fix: the core's value horizon is the script's Horizon() (one horizon for both).
- **swe122:** one value horizon (script's Horizon): the core H now steady (919 -> 512 s, smooth). **At 3:00 income 15.8 vs 11.2, extractors 6 vs 4.** At 4:00 total 2985 vs 3374, army 390 vs 764 (BARb 215 -> 764 in a minute), 0 damage dealt, and **405 metal unspent**: the lab can't spend the income we built. Next: production capacity once income passes one lab's draw (a second lab or the lab assisted - the build-power value with the bank counted once, overflow from income).
  Correction: the 405 unspent metal at 4:00 was energy-bound, not production-bound - energy pull 235 E/s vs income 158 (the plan asked 297); the nano's overflow read 0.8 (income less pull). Next: energy ahead of the extractor growth from 3:00 (income 8.9 -> 15.8 in a minute) - the plan's need test against the forecast pull, at the build power that builds the plants.
  Correction 2: both banks rose 3:00-4:00 (metal 223 -> 405, energy 146 -> 654): build power was the limit; the spare read 0.8 (income less a pull that counts stalled demand). Fix: spare metal includes the bank's measured growth, counted as sustained in build power's value.
- **swe123:** spare metal from the bank's growth: metal no longer floats (0 at 4:00). Total level 2736 vs 2735 at 4:00; stopped on army 291 vs 605 - the far extractors (838-1459 out) again lost at 179-241 s with a radar and a constructor: extractors 4 vs 8. The recurring loss across swe110-123: the claims 800-1500 out fall to Grunts at 3:00-4:00 before our army there is enough (228 vs 312 at 3:00).
- **swe124:** loiter cycle in SpotRaids: **the closest 4:00** - total 2995 vs 3005, kills 0.33 vs 0.33, buildings 1555 vs 1520, extractors 5 vs 6, income 13.5 vs 15.8; stopped on army 390 vs 480. But the worst update rose to 64.7 ms (AiGetEnemies per SpotRaids call): cached once per frame (RaidersOnOurSide).
- **swe125:** RaidersOnOurSide cached: worst update still 77.9 ms - Command::Update 60 ms in one update (1108 ms/min at 4:00): every SpotRaids/SpotLife call looped all our units for the answer. Cached per frame (AnswerUnits). At 4:00 income 18.1 vs 15.8, extractors 7 vs 6 (ahead), army 324 vs 398, damage 0.02 (10 dealt / 461 taken).
- **swe126:** answer units cached per frame: CPU to 2:00 max 13.9 ms (the 127 ms at minute 1 is the one-off start choice); 4:00 not reached. Stopped at 2:00 on income 6.6 vs 8.9 (extractors 2 vs 3; total ahead 1755 vs 1503) - the opening's spread: our commander takes extractor, solar, lab (45 s), extractor (68 s); winners three extractors, two solars, lab ~60 s; when BARb's third lands before 2:00 the swing stops on income (swe98, 101, 120, 126).
  Why lab at 45 s over a 2nd/3rd extractor: the lab-now plan's tail (~79000 at the chosen start, claims over 1623 s) makes every second of lab delay costly, while the claims it counts don't happen - 5-7 extractors at 4:00 against the many it assumes; its raid window is the opener's own, not the live SpotRaids (measured raids, raiders staying on our side). Next: the opener's tail on the shared raid model (SpotRaids per claimed spot, as the plant's ledger), so the plan's claims are the ones that survive.
- **swe127:** opener tail on SpotRaids: before the game SpotRaids sees no answer but the commander, every claim read 6.7-21.8 raids, the plan chose the hover plant at another start, and the start choice took 1169 ms in one update - reverted. The shared model fits the live game (units to answer), not the pre-game plan; the tail's optimism needs the opener's own model corrected (raiders staying on our side), not replaced.
- **swe128:** opener margin logged: at 25 s the lab won by 921 over the best alternative (a solar; every extractor-first plan lower) - not a near-tie; the 2:00 spread is BARb's (whether it takes three early). **At 4:00 the most even game: army 390 vs 387, extractors 7 vs 7, income 18.1 vs 19.2, buildings 1705 vs 1430, total 3035 vs 2767.** Stopped on damage share 0.04 vs 0.96 (890 taken / 40 dealt): raiders hit our buildings and the army didn't trade back. CPU max 37.1 ms at 4:00 (slightly over the 33.3 budget).
- **swe129:** pickets on the shared ledger: 6 pickets by 2:00 (a Rocketeer at the far extractors: 'losses there ... > its value in the army'). Stopped at 2:00 on income 7.7 vs 8.9 (extractors 3 vs 3; energy short both sides; total ahead 1784 vs 1469) - before any raid, so the pickets' effect is unread.
- **swe130 (same version):** 3 pickets by 2:00; stopped at 2:00 on income 6.6 vs 8.9 (extractors 2 vs 3) - the third 2:00 stop running (swe126/129/130). The 2:00 stop is now the main one. Cause: the opener's lab-first margin (921) is mostly its tail's compounding (~49 metal-eq per second of lab delay over 1623 s), and the tail counts claims that don't stand. Three single-game fixes of the tail's raid side failed (swe88, swe109, swe127). Next: one redesign of the opener's claim model, checked against the winners' order (three extractors, two solars, lab ~60 s; replays.db) over several games - a design decision for the owner on testing.
- **swe131 (batch 1/5, lab's income share):** the opener unchanged - extractor, solar, lab at 44 s ('best first: arms...'); stopped at 4:00 on army 195 vs 637 (income 11.2 vs 18.1). The mechanism didn't act, so the batch was stopped after one game (swe132 killed at load) - reworking the opener first.
- **Opener diagnostics (diag1-4, 1-2 minute runs, not test games):** (1) the lab's income share moved the start to a one-spot corner (656,5392) - kept out. (2) An extractor alone before the lab added nothing (energy binding: plan rate 3.0 with and without) - the extractor-first option now includes the energy plant that lets its metal be spent (winners' MMMEEL). (3) Still lab-first: the pair puts the plan's lab at ~98-103 s against 52 and loses ~10000-16000 - the tail loses ~310 per second of lab delay. The plan's timeline is slower than winners' (3 extractors + 3 plants + lab by ~64 s from the same 1000 metal) and its tail counts claims that don't survive. Next: the plan's timeline against the winners' (walks, waits), and the tail's claims against what stands.
  Why the pair plan is slow from our start: an extractor costs 500 energy and the lab 950 against a 1000 start bank - two extractors empty it and the lab waits for energy; and from (1408,2800) the next spots are ~400-500 out (11-13 s walks at 37.5). The Comet Catcher winners (replays.db ea25036b) started at (1431,3555) and (7257,3614), each with two spots 120-167 out - the three-extractor opener is cheap there. Next (one design): the start choice valued by the opener it allows (the same plan search, extractor+energy pairs before the lab), so the start and the order are chosen together, as a player chooses them; then 5 games.
- **diag5 (tail counts our side only):** still lab-first (-1435). The lever found: the pair plan's tail is ~0 and lab-now's ~16000 because the opener's raid window is a cliff - with the lab at 100 s our first unit comes after the modelled raid (106 s), and with equal strength per metal on both sides (Pawn = Grunt) a head start never closes, so the window spans the horizon and every far claim is lost; lab-now beats the raid by seconds and keeps them all. Next: the window without the cliff - BARb's army splits raiding and holding as ours does (its raiding share), and the commander answers near home - then the start/order search, then 5 games.
- **diag6 (raid window by square-law fights, step by step):** the opener changed: extractor, solar, extractor ('the lab loses 0'), lab (vehicle plant) at 59 s; the third extractor first lost by only 22. Winners: 3 extractors, lab ~64 s. Next: 5 games (swe136-140) with the spectator.
- **Batch swe136-140 (square-law raid window):** opener 2 extractors + 1 solar, vehicle plant at 59-63 s in all five (was 1 + 1, lab 45 s); stops 3:00, 4:00, 3:00, 5:00, 3:00 (median 3:00; no 2:00 stops) - income x3, damage 0.47 x1, energy x1. Army now ahead at 3:00 in all five (median 476 vs 215) but income behind (11.2 vs 13.5; at 4:00 11.2 vs 20.4); the plan's split rose to 0.79 army (winners ~0.45): one constructor by 3:00 against BARb's 3-4. Spectator: the 3:00 stops followed energy stalls (commander's post-lab job an extractor, not a solar); the army stays home ('stay home ... worth 193 <= home 77'). Cause of the 0.79: their raid grows at OUR army spend (circular). Tried their spend fixed at the last plan's split (diag7): a bad fixed point (no claims pay -> all army -> their raid -> no claims pay), the commander walked 4335 out for an extractor - reverted (uncommitted). Next: their raid spend independent of our choice and not self-confirming.
- **Change for batch swe141-145:** the energy need test counts the bank net of the energy the builders' jobs will still draw (an extractor costs 500 E; read free, no plant was queued at 60 s with 309 banked and the stall followed - swe136/138/140).
- **Batch swe141-145 (energy need net of committed job energy):** no energy stall (banks 1310-1342 at 3:00, full). Stops 4:00, 3:00, 4:00, 3:00, 3:00 - income x4 (8.9 vs 11.2-13.5 at 3:00), damage x1. Army ~2x BARb's at 3:00 again (the plan's 0.79 split). Change for swe146-150: the split forces fighters only while their army is the stronger (sSurf < eSurf).
- **Batch swe146-150 (split toward army only while theirs is stronger):** constructors 3 at 3:00 (was 2) vs BARb 3-4; army and income both near BARb's (army 251/282, 276/386, 225/215, 276/172, 166/215; income 8.9-13.5 vs 11.2-13.5). Stops army x2, income x2, damage x1 (4:00). Kept. Change for swe151-155: build-power job with V <= 0 has no value (a turret at V -275 won the first constructor's pick, swe145), and a turret site within its build distance of the factory (#122: 6 turrets, 1 in reach; the rest reclaimed again and again).
- **Batch swe151-155 (turret fixes #122):** turrets 0-1 per game, no reclaims (was 6 built, 1 in reach, reclaimed again and again). Stops 5:00, 5:00, 3:00, 3:00, 3:00 (two games to 5:00). vs_winners top gaps: 1:00 e_inc 50 vs 78, 4:00 m_inc 11.2 vs 19.1, 4:00 extractors 4 vs 9, 2:00 metal bank 19 vs 245. **diag8:** pair plan with energy up to the lab's draw -> the plan put the lab first again (46 s, one extractor) - reverted.
- **Change for batch swe156-160:** (a) spare metal = the bank's signed growth below full storage (a falling bank has none: the first constructor built a turret in 4 of 5 games on '3.2-3.6 spare' while metal fell 190 -> 0, swe151-155); (b) the enemy army before contact = the raiders their lab has made by now (RaidExists: their lab + one raider's build, at the lab's rate capped by income) - the sight-gap check showed E 0/0 at 2:00 against BARb's 43-266 (a player infers it); (c) enemyArmyKnown without the commander. diag9: a fighter by 100 s, army 251 vs 146 at 2:00; E 1361 by 2:45 against BARb's 386 metal of Grunts (~1300 strength) - right.
- **Batch swe156-160 (RaidExists for fights and scouting; spare metal by the bank's growth):** stops 4:00, 4:00, 3:00, 3:00, 3:00 (damage x2, income x2, energy x1). vs_winners: 2:00 builders 1 vs 3, 3:00 2 vs 5, 2:00 army 251 vs 86, 4:00 m_inc 8.9 vs 19.1 - the army estimate overshot into fighters. Change for swe161-165: the fights answer what can arrive by the unit's ready time (RaidFloor), the scout what exists (RaidExists).
- **Batch swe161-165 (fights by arrivals, scout by existence):** stops 3:00 x4 (army x2, income, energy), 4:00 (income). Builders at 2:00 2 (was 1), 3:00 3 vs winners' 5; scout ordered at 60-95 s in all five (was 143-176 s, #123); army at 2:00 only the scout (31) - first fighter too late now. Top gap: 1:00 e_inc 50 vs 78 (energy before the lab 1 vs 3).

## 2026-11-27: swe166-170 (joint attack in AttackTask, opener energy-time charge)

Stops: swe166 6:00 metal income 18.1 vs 22.7 (army led 1582 vs 1210 and stayed home); swe167 3:00 income 8.9 vs 11.2;
swe168 3:00 army 282 vs 386; swe169 3:00 income 8.9 vs 15.8; swe170 3:00 army 220 vs 386. Spectator notes:
docs/spectator/swe166..170.md, swe166-170-summary.md.

- Joint attack (#124, AttackTask::FindTarget): 0 `[ANV-JOIN]` lines - our army runs in the script's Command, not in core
  attack tasks, so the change can't act on Anarva's units (it acts on BARb's, the Isthmus case).
- Opener energy charge: no change in the build (1 solar before the lab; 1:00 e_inc 50 vs winners 78). The charge lowers
  lab-now and extractor-first alike; no plan with 2-3 plants before the lab is compared.
- Found: Command's stay-home value summed DefenceGain per unit as if each were the only defender ("home 11731, 24
  fighters"). Fixed in 083cd6d: marginal of the group (free units with vs without the picked ones); the plant's fighter
  defence term likewise marginal to the fighters we have. Testing in swe171-175.

## 2026-11-27: swe171-180 and the opener fixes (8ffb5e2)

- **swe171-175 (083cd6d, group defence value):** stops 3:00 x4, 4:00. The marginal home value acted (0-1483), but raids
  never went: the unseen enemy army was floored at our own power and put whole on every enemy spot.
- **swe176-180 (ac05afb, opener walks to the build radius):** stops 2:00-3:00. Lab 83-96 s (winners 56-72 s). Two causes
  found by the spectator and diag14-18:
  - the pathfinder returns ~237 elmos for a zero trip, which inflated every simulated walk;
  - the simulated bank was capped before the build's cost came out (vehicle plant 1550 E against an 1100 store read
    -450 E), so `carried` failed on a 2 E/s gap.
- **Fixes (8ffb5e2):**
  - The overhead is measured live and taken off.
  - The bank is capped only during the walk.
  - Before the lab, producers are valued by what they bank by its start.
  - The tail's constructor walks follow a route.
  - The unseen army is capped by their labs' output since the lab stood.
  - In the core, every energy plant is priced at one output price while energy is short, and a build short of energy
    lasts as long as income takes to gather it.
- **diag19 result:**
  - Lab at 57 s.
  - No energy stall at minutes 2-3.
  - Stop at 3:00 on army, 220 vs 258.
- **Still open:**
  - The start is (1307,3328), not the winners' spot pair.
  - Army at 2:00 is 31 vs the winners' 108.
- **Next:** batch swe181-185.

## 2026-11-27: swe186-200 and the commander's far extractor (core BuilderManager)

- swe186-190 (768acdc, raid-spot fixes): 5/5 stopped early (3:00 army 186/386, metal 8.9/13.5, metal 10.0/11.2, 4:00 damage 0.25, 3:00 army 124/386).
- Commander extractor value: what the commander adds is the yield for the time it is up sooner than the nearest
  constructor (standing, in production, or one a plant can still make) would finish it, at no cost of its own
  (`[ANV-COMMEX]`). diag21: the commander walked 992 to spot 54 at 78 s; winners' commanders build within ~450
  (Hellontoast/Artur91, Comet Catcher 1v1, replays.db cbuild).
- swe191-195 (first version, counted only started constructors): did not act - at 60 s no constructor existed and
  the window stayed 573 s; spot 54 at 650-875 in all five. 5/5 stopped 3:00-4:00.
- swe196-200 (counts the one a plant can make): acts - far-spot windows 0-16 s; the commander switches to solar within
  frames (swe197/198 `13->4 left 789/979`). A far pick remains only when no other job is listed, or when solar is
  priced at 2899 (pE 0.069, swe196). 5/5 stopped at 3:00 (army 220/386, metal 8.9/13.5, kill 0.00, metal 11.2/13.5).
- vs_winners unchanged at the top: energy income at 1:00 50 vs 78, extractors/energy before the lab 2/1 vs 3/3.
  The loss is set before the lab; next: the opener as one design (start, commander, energy, lab timing), and the
  solar price pE that sinks energy jobs.

## 2026-11-27: swe206-230 (opener energy, plan energy, Blitz vs Grunt)

- swe206-210 (52dd08a, TailGrowth energy pacing + committed energy skips started jobs): 5/5 stopped 3:00-4:00
  (metal 8.9/13.5, damage 0.25, army 330/386, army 141/360, kill 0.00).
- swe211-215 (c35e4f4, army share capped by energy; e2548365 pLose as delayed income): 5:00 metal 15.8/24.9,
  6:00 damage 0.45/0.54, then 3:00 x3. The best stops of the day, not repeated.
- swe216-225 (ae4a3903/80568452, BPVAL capped at spare energy; the `fills` rule at a full bank): stops at 2:00-4:00,
  four at 2:00 on army+buildings ~1266 vs ~1500. No nano on a short bank any more (mechanism acts).
- swe226-230 (bbf2da3, lab energy rises after the lab in TailGrowth): start (1189,2859) in all five; lab done
  66-70 s (winners 70-82 s); 3:00-4:00 stops. At the pair starts (832,2392)/(1024,2528) the plan is unchanged
  (5 solars, lab 95 s), so the new term never acts there. 3rd extractor at 118-137 s vs the winners' 48-52 s.
- swe230 detail: one Grunt (215 range, 81 speed, 280 hp) killed 3 extractors 838-1569 out in 39 s while two Blitzes
  (180, 101, 730 hp) on an op against it held at their own range and strafed: `[ANV-MICRO] outranged=1 noReply=1` in
  nearly every sample, op "target gone" after 53 s, 43 metal killed. Fix a0ae121: outranged, a unit closes on the
  enemy's lead position instead of strafing. Testing in swe231-235.

## 2026-11-27: swe231-251 (close on the lead, plan store, energy price while dry, lab draw)

- **a0ae121, outranged units close on the enemy's lead (swe231-235).**
  - Stops: 3:00, 6:00, 5:00, 5:00, 5:00.
  - Op contacts fired 54% -> 83%; noReply 42% -> 8%.
  - 10 raiders killed in a median 12 s (swe230's Grunt lived 53 s).
  - Remaining: the bigger army never attacks (swe235: 1021 vs 344, attack=0).
- **31e875b, the start plans simulate the stores (swe236-240).**
  - Stops: 3:00 x4, 4:00.
  - The plan bank is now capped (E 1020-1200, was up to 4355), but no decision changed: same start, same opener.
  - On the same in-game play, stops ranged 3:00-6:00 across the two batches. The stop time is noisy.
- **[ANV-START] why lines (swe241).**
  - The pair starts stack solars on "yields 5, the lab loses 0", and the chosen start's solar loses by 29.
  - Opener choices are decided by +-30 on plan values of ~60k.
- **core 20260c83, energy priced at the pull ratio while the bank runs dry (swe242-246).**
  - Stops: 3:00, 5:00, 4:00, 4:00, 3:00.
  - It acts (pE 0.354 at 70 s, a solar over a far extractor), but too late. The dip came from the lab being ordered with one solar.
- **4de94d9, the lab's draw from all it builds and the energy gap closed plant by plant (swe247-251).**
  - Stops: 2:00, 2:00, 3:00, 5:00, 5:00.
  - The opener is now 2 extractors and 2 solars, with the plant done at 81 s (winners 69-81 s).
  - The energy-before-lab gap is gone from vs_winners. The bank's low is ~180, was 1-10. The 3rd extractor comes at 99 s, was 119-153 s.
  - Over-wait: at 1:00 the banks were E 1067/1100 and M 865 (winners 557) while the lab waited (lab_s 80 vs 63.6).
- **Next target: the commander's walk.** Extractors come at 13/32 s against the winners' 9/16 s; the winners' first two are adjacent. The pair starts that would allow this lose on their plans' solar stacking (Value counts surplus energy over the whole horizon). Then: the 3rd extractor before the lab, and an army lead that never attacks.
- **77f9ccc + 40ff1a1 + 7459c47, the lab's dry spell and post-lab commander time priced in the plan; the first extractor chosen by plan difference (swe252-256).**
  - Stops: 3:00, 4:00, 4:00, 3:00, 3:00 (swe252x, 77f9ccc alone: 5:00 after a 786 first walk, fixed by 7459c47).
  - Stable: the same start (1408,2800) and choices in all five games; extractors 13/33 s, a solar at 34 s, lab standing 70-72 s
    (winners 56-72 s). The ~1100 E full bank before the lab is gone; dry in 2 of 5 (bank 22 and 8 at ~90 s).
  - 3rd extractor at 134-141 s (winners 31-52 s): the pre-lab choice while the lab wasn't affordable capped an extractor at
    the lab's metal gap (6.6 of 6.8 M/s -> worth ~0), and the core values the commander's post-lab extractor over only the
    time until a constructor could build it (`[ANV-MEXVAL] window 36 (H 664)`, pick cost 1189 vs a solar's 2-16), so 4 solars
    came first. Army 0-31 at 2:00 (winners 86). Notes: docs/spectator/swe252*.md.
- **f2169a0 + 0ac2d1f, the plans decide before the lab whether it is affordable or not (swe257-261):** stops 4:00, 4:00,
  3:00, 4:00, 4:00. The vs_winners gaps are unchanged (1:00 e_inc 50 vs 78; mex_before_lab 2 vs 3; energy_before_lab 1 vs 3).
- **Core 25ce955e/35f0bbf4/44197924, the commander's extractor window is bounded by when another crew could build the spot:**
  - The crews are workers, units in production and each plant's constructor stream.
  - Results:
    - swe262x stopped at 4:00 (the window stayed 38: the mechanism didn't act);
    - swe263-265 stopped at 3:00 x3 (the commander walked 1603 out);
    - swe268-272 stopped at 3:00, 4:00, 3:00, 4:00, 3:00.
  - Windows are bounded now (largest 70-170 s, was 900-1240), but the near spots go to the constructor that is due. So the
    far spot keeps the larger window: swe270 MEXEXEC spot=67 dist=1843, commander 1213-1492 from base at 150-180 s.
  - The plan drifts from the live game. The first extractor came at 13 s against the plan's 6 s ([ANV-STEPOFF] f=136: the start
    stood inside the spot's footprint), and the 3rd extractor before the lab is lost live.
- **Start beside the footprint + the commander's walk back charged (script and core; swe273-277):** stops 5:00, 3:00, 5:00,
  3:00, 3:00. STEPOFF gone (first extractor 9 s, winners 9-10 s); 16.9 M/s at 3:00 in swe273 (winners 12.6).
  - Start candidates are moved out of extractor footprints, to the edge toward the nearest spot.
  - AnarvaJobTime adds the commander's distance from base over its speed to a job's busy time.
  - Notes: docs/spectator/swe263*-swe277*.md.
- **#126, the owner's 55-minute Comet game (2026-11-27), worked point by point (script + core; swe278-282):**
  - Lag: SpotRaids split into a per-spot context and the answer time; DefenceGainOf cached per frame on the ledger version;
    the stay-home test checks the raid's own gain first; pickets re-ordered only when their post changed or they stand
    still. Command update 40-128 ms per game minute (swe273: 1639; owner's game: 183 s of 193 s at min 34).
  - Idle builders: the core no longer reads the queue right after an order (AI commands apply later: "refused" x7241,
    "kept" x0); a builder whose re-sent order is dropped again with no progress counts a refusal (job time x n+1) and
    leaves the job through the task (RemoveAssignee - AssignTask(worker) crashed in ITravelAction::SetPath, load126).
  - Waste: a bank is "full" when it fills within one job window at the surplus (2450/2450 failed `cur >= store`, nano
    and lab gains read 0 all game with 63-145 M/s overflow); a resurrected wreck is valued as a unit (fighter value per
    metal), not as storage metal; recruit delay measured to the order's arrival (was its start: 7.6 min re-send waits).
  - T2: extractor upgrades (MohoConTask) by the saving per metal against the fighter's; the advanced lab's constructor
    half only while ours is the stronger; a second lab of a type only if none stood idle within its build time.
  - Placement: one energy plant at a time (a builder joins an unfinished plant when that finishes sooner); towers and
    fortify at NORMAL with their value (was NOW: no comparison, no safety check - 13 builders died at 30-36 min).
  - Army: raid targets by value net of the square-law loss (defence/strength)^2; tower choice weighted by the share of the
    seen armed enemy metal it reaches; radar valued on inferred hidden strength (their income x our strength per income)
    with the army's front unit as a site.
  - swe278-282 (with the above): stops 3:00, 5:00, 3:00, 3:00, 3:00; no crash. Three of the 3:00 stops are on damage
    share with 98-231 damage in total while income and army were even or ours (swe282: 18.1 vs 11.2 M/s, army 440 vs
    172) - the scout Rover's death trips it. The late-game changes can't show under stops at 3-5 min.
  - Next (built, not yet installed): build sites ranked by tower cover then build time; the random site offset (`shake`,
    AUDIT task.as:67/102) removed from BuilderTask and NanoTask.
  - Next gap: single-Flash pickets against Incisor pairs (swe279: posts at win share 0.48, the four extractors lost at
    picket sites while the army of 10 arrived one unit at a time); the third extractor at 120-136 s (winners 31-52 s).
  - Notes: docs/spectator/swe278*.md - swe282.md, swe278-282-summary.md.

## 2026-11-28/29: swe283-303 (square-law pickets, the long CPU game) and the converter/commander/CPU fixes

- **swe283-287, picket raider strengths summed per site; plant sites by tower cover (core 0742430c):** stops 4:00, 6:00,
  3:00, 3:00, 3:00; extractors 5/11/5/4/6 vs 5/9/5/5/5. Three extractors were lost to single Grunts at picket sites (swe283).
  Notes: docs/spectator/swe283-287-summary.md.
- **swe288-292, picket posts by the square law (`PicketHolds`, `PicketCost`, `seenT`):** stops 3:00 x4, 5:00. Three of the
  3:00 stops came on tiny totals (118 and 138 damage; one kill each) while level or ahead. swe292 had a 2.3x army it
  never used. Notes: docs/spectator/swe288-292-summary.md.
- **swe293-297, ledger raid = max(model, RaidExists(t), seen):** stops 3:00, 5:00, 3:00, 4:00, 5:00; extractors 5/6/6/7/8
  vs 4/7/3/6/9. Notes: docs/spectator/swe293-297-summary.md.
- **swe298-302, op targets on their half count their unseen army; stay-home raiders due >= RaidExists:** stops 3:00,
  3:00, 4:00, 4:00, 3:00. Stay-home now acts. The raiders-due count reads 3-10x too high, because the model's lab makes
  raiders at full rate from ~66 s while BARb builds constructors first. Next: correct it with scout sightings. Notes:
  docs/spectator/swe298-302-summary.md.
- **swe303, one long game with no swing stop (owner: "run one long game with swing off, spectator on"):** lost at 26:09,
  when the commander died.
  - CPU: no freeze. The slowest game minute took 21.5 s of real time. `Command::Update` peaked at 3.9 s per game minute
    (single calls >100 ms). `Radar::Update` reached 4868 ms per minute, with 316-321 ms single calls at 19-20 min.
  - Loss causes:
    1. No energy converter was ever built. The bank sat at its cap (6378/6600 E, 2411 E/s income), and `armmakr` read
       7568 builder-ms per metal against an extractor's 384. BARb had 11 converters by 11:00 and twice our metal from
       20:00.
    2. The commander reclaimed the 19-min battlefield 1221 from base with a Morty 538 away (ANV-DEAD f=47082, pick
       `16:-` = RECLAIM).
    3. The army lead was not used, and enemyArmyKnown read 43 against a true 583.
  - Notes: docs/spectator/swe303.md.
- **Fixes after swe303 (core + script; batch swe304-308):**
  - Converter yield in the core job value (BuilderManager): a converter draws only the surplus energy. That energy is
    free when the bank would overflow within a job window, else priced at pE (>= the converter's own rate). Before this,
    converters had no yield and were paid back by income alone. New log line: `[ANV-CONV]`.
  - The commander's risk test values a reclaim job at the wreck metal of its area, and times it as walk + reclaim. A new
    bridge, `AiReclaimJob`, carries the core's rule (AnarvaReclaimTime/Metal). Before, a reclaim job was valued as the
    commander's whole income share over the horizon and beat any risk.
  - CPU (installed after swe304-308): `Radar::Update` computes the site-independent parts once per update (unit
    cover/stakes, the producers' unwatched approach samples). `OursThreatened` reads our buildings' stakes from a
    per-frame cache instead of recomputing them per enemy.
- **swe304-308 (converter yield + commander reclaim valuation): 0/5.** Stops: army 3:00 (265 vs 386, 330 vs 386),
  damage share 4:00 (0.42 with army 660 vs 344), damage share 3:00 (0.02 and 0.06).
  - vs_winners (runs/vs_winners_304-308.txt): 3:00 army 330 against the winners' median 364 (q1 234). Top gaps:
    the opener (extractors/energy before the lab 2/1 vs 3/3, 1:00 energy 50 vs 78), 2:00 army 0 vs 86 and
    4:00 extractors 5 vs 9.
  - The army stops are not, on their own, "outplayed". In replays.db, 50 of the 107 1v1 winners trail their opponent's
    army by more than a tenth at 3:00, and 41 still do at 4:00.
  - The swe307/308 stops came from scout attrition: the first scout Rover's death plus a lone Rover against a Grunt,
    104-492 hp in total. At the stop we led in army 440 vs 258 and 330 vs 215, and in income and buildings.
  - The replay view against [MADO]Artur91 (Comet Catcher, 18a2046b, team 1) and [APM]Hellontoast (ea25036b, team 0),
    both Armada vehicle-plant winners: their plant made Rovers from 84-96 s, with one constructor in between. Ours made a
    scout Rover, then 2 constructors, because every fighter valued 0.00 (no enemy seen, raid due at 149 s).
- **Raid estimate from sighting their lab (batch swe309-313):** `Production::ObserveRaidLab` runs every second. When
  their lab is in LOS, it counts the armed non-builders we know of (in raider strength units, k) over the time since
  their lab (T). The rate is then taken as (k+1)/T, the upper end: the next unit may be in progress.
  - `RaidCount(t)` = k + rate × (t − tSeen) from that sighting, and every raider count uses it: RaidExists, RaidFloor,
    stay-home "raiders due", the commander's risk, Command's unseen-army cap, and Command's pre-contact site losses.
  - A lab seen standing before the model's lab time moves the lab time and the raid earlier.
  - Before this, the model put every metal into raiders from the lab's first second: "10.4 raiders due" at 2:24 in swe307,
    against BARb's 129-258 army metal.
  - Smoke smk41: their plant was seen at 132 s with 1.9 raider units in 76 s, so 0.04/s against the model's 0.12/s. BARb
    then had 146 metal at 2:00 (≈2 units) and 386 at 3:00. The forecast gives ≈3.8 units at 3:00 (true ≈5.5); the model
    gave ≈14. New log line: `[ANV-RAIDOBS]`.
- **swe304-308 spectator verdict:** neither change got a chance to act. There were 0 `[ANV-CONV]` lines and no reclaim
  order. BARb's `UpdateMetalTasks` returns from every extractor branch, and it reaches the converter only when no spot
  is open, energy is already full and there are fewer guards than workers. The bank sat at its cap with metal at 0
  (swe307/308).
  - **Fix (core, built, installed after swe309-313):** a converter job is queued beside the extractor jobs, one per
    constructor. The builders' job value decides: it values only the surplus energy, free while that would overflow the
    bank, and gives no value without a surplus. The old gates are removed.
  - `tools/vs_winners.py`: where half of the winners or more share one value, the gap uses the winners' whole range.
    The quartile spread is 0 there, and dividing by it ranked "1:00 army" at 31000000 from our scout Rover.
  - Side findings, still open:
    - The commander's redirect loop on far extractors: 13 `CommRedirect` lines in 8 s (swe307 f=5060-5320).
    - CommDefend chases the scout's killer 4500-6000 away, for 1-2 s at a time.
  - Jammers: never built (#129). 1v1 winners build them in 11 of 107 games, all after ~15 min.
- **swe309-313 (raid sighting): 0/5.** Two stops were measurement errors.
  - The harness's `killed_m`/`lost_m` were unit counts. swe310 read kill share 0.33 from 2 kills against 4 losses,
    while we had killed 240 metal and lost 181.
  - `army_m` counted units still in the lab: swe309 read 186 vs 266, while the finished armed units were 155 vs 146.
  - The first sighting saw k=0 in 4 of 5 games, because their raiders were out. That gave 2-10x too few raiders.
- **swe314-318 (converters offered beside extractors, harness in metal): 0/5.**
  - Real stops: swe315, swe316 and swe317 (6 far extractors lost to single Incisors).
  - Small-total stops: swe314 (209 hp) and swe318.
  - One converter was built. The converter's surplus read the energy builders request; during a metal stall that stays
    high, so the surplus read 0 (swe314 f=4144: pull 160 against 120 income, bank 1239/1350).
- **Fixes (batch swe319-323):**
  - The raid sighting counts every armed unit ever seen, once, alive or dead (`AiGetEnemyIds`). When more have been seen
    than the forecast says exist, the forecast is re-based (smk43: 4.2 at 225 s).
  - The converter's surplus uses the energy actually spent (`GetEnergyUsed`, the engine's usage) instead of the pull.
  - The harness logs damage in metal (`dmgm_out`/`dmgm_in`: hp taken × metal per hp). Widgets get no attacker, so the
    damage is credited to the opposing team.
  - swing.py judges damage share in metal. It judges a damage or kill share only once the metal exchanged reaches a
    tenth of what the smaller side owns, the same tenth it uses for every stat; on hp alone, one scout's death stopped
    swe312 and swe314.

### swe319-323 spectator verdict (2026-11-29) and the changes for swe324-328

Stops:
- swe319: 6:00 on damage share 0.33.
- swe320: 4:00 on army+buildings 2720/3515.
- swe321: 3:00 on army 330/386, while we led on income (18.1 vs 11.2).
- swe322: 5:00 on metal income 14.6/24.9 (BARb went bot lab and raided with Grunts).
- swe323: 5:00 on damage share 0.29, while we led on income, army and kills.

Games ran longer than swe314-318, most of which stopped at 3:00 (docs/spectator/swe319-323-summary.md). Findings:
- **Converter:** picked 20-27 times on the walk and never built in swe319-322; built at 115 s in swe323.
- **Raid forecast:** the sighting re-base fixed the Incisor undercount (0.8-0.9x of the truth). It was 1.9x high against Grunts (9.7 due vs 5 alive) because kills were never subtracted.
- **Far extractors:** 14 lost to single raiders.
- **swing.py:** the army stat has no floor, and hp on buildings that survive counts as metal lost.

Changes for swe324-328:
- **Raid forecast, alive count:** `Production::RaidAlive` is the count made less the seen raiders that died. An id that leaves the enemy list died (`raidDeadIds`). It is used at every site that used `RaidCount`.
- **Opener, symmetric raid:**
  - Each plan's raid arrival moves by its own lab time until their lab is seen. This is the rule Update already applied once our lab stood, so plans were judged by a model the AI dropped the moment its lab stood.
  - smk48, t=35 s: the spot-first plan's arrival 192 vs 147 for lab-now.
  - Raid losses counting the tail's claims: 3103 vs 3772. Values: V 6810 vs 6916.
  - What still decides it is the economy. The third spot is 232 elmos out, and taking it first costs the lab 46 s (30 s of that is the walk). Winner 18a2046b's third spot was 167 elmos out, so "3 extractors before the lab" depends on where the start puts the spots.
- **Opener log:** the opener now logs each plan's raid charge and the tail's (`raid -N (tail -N arr .. lab .. prod .. far ..)`).

### swe324-328 (0/5) and the changes for swe329-333

Stops:

| game | stop | stat |
|---|---|---|
| swe324 | 4:00 | army+buildings |
| swe325 | 4:00 | army+buildings |
| swe326 | 7:00 | army; doubtful, we were +39% overall |
| swe327 | 6:00 | metal income 13.5/21.5 |
| swe328 | 6:00 | metal income 15.8/18.1 |

- **Opener:** the plan shift acted (arrival = lab + 92 s) and the opener was unchanged.
- **Raid forecast:**
  - With their lab never seen, nothing was subtracted: 14.4 due against 4 Grunts.
  - Where the lab was seen, it fell to 2-3 against 15-23, because `AiGetEnemyIds` skips hidden enemies (`InitScript.cpp`, `IsHidden`). A raider that walked out of sight counted as dead.
- **Far extractors:** 18 lost to single raiders (docs/spectator/swe324-328-summary.md).

Changes for swe329-333:
- **New bridge `AiGetKnownEnemyIds`:** every enemy the core holds, hidden included. The core drops one only on its death, a transfer or an out-of-map id; the age-out is off in `EnemyManager.cpp`. The death test uses it.
- **`RaidAlive`:** subtracts the seen raiders that died whether or not their lab was seen.
- **`RaidRateNow` times `ArmyShare()`:** our own labs' cumulative army metal over army + constructor metal. Their lab faces our economy and our trade-off. Before this the model sent every metal to raiders: 15.5 due at 3:07 against 172 army metal (smk49). smk50: 2.0-3.1 due against 172-387.

### swe329-333 (0/5) and the changes for swe334-338

Stops:

| game | stop | stat | note |
|---|---|---|---|
| swe329 | 6:00 | metal income | |
| swe330 | 5:00 | metal income | |
| swe331 | 5:00 | metal income | |
| swe332 | 3:00 | army | false stop: we led income 15.8 vs 8.9 |
| swe333 | 5:00 | metal income | borderline |

- **Hidden raiders:** they now stay counted (swe330: the number due rose 4.4 -> 6.0 after the re-base).
- **Builders:** 3 at 4:00 against the winners' 6, with our army above the winners' upper quartile (docs/spectator/swe329-333-summary.md).

Cause (swe331 `[ANV-PROD]` f=6309-7609): the lab valued Flashes against 1000-1480 metal of Incisors "theirs" while BARb's whole army was 560 against our 1241. `brain.as` floored the unseen enemy at our own surface strength ("they earn as we do"), so every Flash raised the enemy it was valued against.

Changes for swe334-338:
- **Floor removed:** `eSurf = max(seen, RaidFloor)`.
- **`ArmyShare()`:** the start plan's computed share (`Opening::planArmyShare`), not our realized lab split, which echoed our own Flashes. smk51 used the realized split: E 1553-3575 against 172-734.
- **`RaidFloor`:** subtracts the seen raiders that died.

smk52 result: E about 1.1-2x the truth in like units, and 4 constructors by 4:00 instead of 3.

### swe334-338 (1/5: swe335 won at 7:19) and the changes for swe339-343

Results:

| game | result | note |
|---|---|---|
| swe334 | stopped at 3:00 on army, 186 vs 266 | false stop: we led income 15.8 vs 11.2 |
| swe335 | won at 7:19 | their commander was killed in our attack |
| swe336 | stopped at 7:00 on energy | stalled with 1900 metal banked |
| swe337 | stopped at 5:00 on damage share | borderline |
| swe338 | stopped at 7:00 on damage share | mostly false: 13-18 units sat home, 1628 metal floated on one lab |

Mechanisms (docs/spectator/swe334-338-summary.md):
- **E no longer follows S.** Without a sighting E is 0.8-2.7x the truth. After a sighting it reads low.
- **planArmyShare is inert.** It reads 0.99 because the plan's 2-3 constructors are averaged over a 27-minute horizon.
- **The dead-raider subtraction acts.**

Builders were 4/4-5 at 4:00/5:00 against the winners' 6/7.

Changes for swe339-343:
- **The raid forecast** (`RaidCount`) subtracts the enemy lab's first constructors: the chosen plan's own schedule (`planCons` every `planConEvery` from their lab, their metal in raiders' worth).
- **`ArmyShare`** is gone.
- **`swing.py`'s army stat** counts only a gap of at least a tenth of the smaller side's army+buildings, as the shares already did.

smk53: the lab built constructor, Stout, constructor, constructor, constructor by f=5533, then Flashes.

| time | metal income, ours vs BARb | army, ours vs BARb |
|---|---|---|
| 4:00 | 13.5 vs 19.2 | |
| 6:00 | 31.8 vs 24.9 | 1435 vs 1205 |

### swe339-343 (0/5) and the change for swe344-348

Stops:

| game | stop | stat | note |
|---|---|---|---|
| swe339 | 5:00 | damage share | borderline; we led income 31.6 vs 22.7 |
| swe340 | 8:00 | kill share | 19 Flashes went into Levelers with an estimated loss of -152 |
| swe341 | 3:00 | income | premature |
| swe342 | 4:00 | income | real: a single Incisor raid |
| swe343 | 5:00 | income | real: a single Incisor raid |

- **Constructors subtracted from the forecast:** this acts. The lab now makes 3 constructors first, and builders reach the winners' median by 5:00.
- **The forecast against a raiders-first BARb:** it is now too low against one, because their lab was never sighted (no `ANV-RAIDOBS` in any game). The first scout left at 226-255 s.
- **The scout's info value:** it spanned seen..forecast, which is about 0 with the low forecast.

Change for swe344-348: while their lab is unseen, the top of the span is the raiders-first forecast (`RaidExistsRush`). The two openings BARb can play bound what exists, and the scout pays when they call for different builds.

smk55:
- A Rover went out at f=1701 and saw their lab at 99-104 s, with 2.3 raiders out. The lab then made Flashes from f=3689.
- At 4:00: income 15.8 vs 14.6, army 806 vs 480.
- At 6:00 our income had fallen to 13.5 against 24.9, with 3205 metal in buildings. Under investigation.

### swe344-348 (0/5) and the change for swe349-353

Stops:

| game | stop | stat |
|---|---|---|
| swe344 | 5:00 | income |
| swe345 | 5:00 | income |
| swe346 | 3:00 | income |
| swe347 | 5:00 | damage share |
| swe348 | 5:00 | income |

- **The scout pick acts:** it was the 1st or 2nd pick in every game.
- **It reached their lab in one game only** (swe348, rate 0.04/s, true).

The income drop recurs, from three causes:
- builders chose towers, nano turrets and converters over open extractors;
- the commander built towers 1100-1500 out;
- an energy stall when the converter and six Rovers drew 309 E/s against 164 income.

Cause of the commander's towers (`BuilderManager.cpp` extractor value): a builder that a constructor would beat to the spot was credited only with its head start (`tOther - busy`). For a far spot that read as 43 s (swe345 f=4513: tower 8.2 against extractor 568-764 builder-ms per metal).

Change for swe349-353: the window is now this builder's yield to the horizon less the constructors' whole-schedule loss. That loss is a greedy crew schedule over every open spot, with the spot against without it, each spot's income to the horizon. The constructor that skips this spot claims every later one sooner.

smk56:
- The commander picks extractors and solars near base.
- MEXVAL windows read 100-700 s for far spots instead of 20-45 s.
- 3 far extractors were still lost to single Incisors at 200-248 s.

### swe349-353 (0/5) and the change for swe354-358

Stops:

| game | stop | stat |
|---|---|---|
| swe349 | 5:00 | income |
| swe350 | 3:00 | income |
| swe351 | 7:00 | damage share 0.09 |
| swe352 | 6:00 | damage share 0.19 |
| swe353 | 6:00 | damage share 0.39 |

- **Cascade window:** it acts and is not overstated (near spots get the head start; far spots 347 s, swe352 f=4641). Towers and radars still beat extractors per metal: 0.86-21 against 23-500.
- **Lone raiders:** 15 extractors were lost to lone Grunts.
- **Enemy estimate:** we counted 43-86 enemy army against a true 594-1391 at 5-6 min, because units out of view were forgotten.

Change for swe354-358: the lab's enemy estimate is now `max(in sight, Remembered(), RaidFloor)`. `Remembered()` is every armed enemy seen and not seen to die, from the same id ledger as the raid forecast, which uses `AiGetKnownEnemyIds`.

smk57: E 143-431 against BARb's army of 129-648 metal.

| time | metal income, ours vs BARb | army, ours vs BARb |
|---|---|---|
| 4:00 | 18.1 vs 15.8 | 555 vs 129 |
| 6:00 | 24.9 vs 22.7 | 1308 vs 648 |

Open problems:
- towers, radars and advanced solars outrank extractors per metal;
- single-unit guards churn and do not kill raiders.
- **swe354-358 (remembered enemy army in the lab's estimate): 0/5**, all stopped at 5:00 (damage share 0.46/0.36, metal
  income 11.2/22.7, 15.8/22.7, 15.8/18.1). Army level with the winners (806 vs 826 at 5:00), but extractors were 5/5/6
  at 3/4/5:00 against the winners' 6/9/12. Builders chose radars and towers over extractors: a 69-metal radar was valued
  at 6573-10581 (`[ANV] Radar`) and a 94-metal light laser at 2729. CPU: the heaviest module took 175 ms per game minute
  and no call took over 4 ms (swe357 `[ANV-PROF]`). Late game is not re-measured since the Radar::Update fix.
  Notes: docs/spectator/swe354-358-summary.md.
- **Fixes (batch swe359-363):**
  - Radar: a covered unit counts as its stake x warning (R / enemy speed) / horizon, not its whole stake.
  - Tower: raiders are counted as killed once, not on every round trip. Each producer's raid loss is weighted by
    min(1, answer x raid dps / health): the lab at the whole game value had read 19477.
- **swe359-363: 0/5.** Stops: damage share 6:00 (0.44, 0.32), metal income 5:00/4:00/3:00.
  - Radar values fell to 85-486, and one radar was built in five games.
  - Extractors at 3/4/5:00 rose to 5/6.5/8 and 4:00 income to 17.0 (from 11.2; winners 19.1).
  - The tower value still spiked to 13667-29111 within 30 frames of an extractor loss.
  - Lone raiders took 10 extractors, and 8 of 15 ops against them killed nothing.
  - Notes: docs/spectator/swe359-363-summary.md.
- **Fixes (batch swe364-368):**
  - The spike: `SpotRaids` timed the measured loss rate from the first loss. At that moment it read 1 loss per second x
    the horizon. It is now timed from the first possible raid arrival. The tower's measured term uses exposure /
    (losses + 1) for both lives; before, the covered life fell back to the horizon floor.
  - An op whose target outruns it now goes to the producer of ours the raider reaches first, among those the squad
    reaches before it. Before, the op ended "target gone".
  - `[ANV] MexPorc` lines now log the value's terms.

## 2026-11-29 swe364-368 (raider intercept, tower measBase from raidArrive, measured term) - docs/spectator/swe364-368-summary.md
- Stops 7:00/3:00/5:00/5:00/5:00 (damage x3, income x2). Extractors 3/4/5:00 5/6/8.5 (winners 6/9/12); builders 3/3.5/3.5 (5/6/7).
- Tower spikes 921-2048 (were 13667-29111). Intercept acted twice, killed nothing; ops still end "target gone" when the raider leaves sight (12 of 13 lone-raider ops 0 kills).
- Top problem: Rovers chosen vs unseen Incisors (enemyArmyKnown 0-120, truth 600+), 27 lost; converters at 2:0x with 6-15 metal; energy 50 vs 78 at 1:00.
- After: no BARb fallback for labs/army/lab choice; Brain::Crew names the constructor (AiUnitFreeIn): smk64 9 named orders, 6 built (were 9 of 52). Builders' DefaultMakeTask (core extractor/energy jobs) still to replace.

## 2026-11-29 swe376-380 and the commands-only rework (no task layer, no MexPorc) - docs/spectator/swe376-380-summary.md
- Owner: "direct commands are more deterministic than some random task system ... no more fuzzy abstract shared queues ...
  mexpork ... wipe it out". Done: every building is an engine command to one named builder (`Brain::Orders`); no
  waiting queue (an order no builder gains by is not given); the core's own tasks are aborted unread (`core tasks
  aborted N`); MexPorc deleted (its loss helpers live on as `namespace Loss`); second lab, nano and our half-built frames
  are the builders' own jobs (Work kinds 5, 6, 4). smk311: metal income 18 vs 20 at 4:00 (was 8.9 vs 18.1).
- **swe376-380: 0/5.** Stops 3:00 energy x2, 4:00 army+buildings, 5:00 damage x2. Top gaps (vs_winners): metal bank 643 vs
  245 at 2:00, energy income 50/60/100 vs 78/164/190 at 1-3 min.
- **Fixes after it (smk312-318):**
  - Energy price forward: while energy income is short of what the labs need for the metal we spend (labs' energy per
    metal x (income + bank/horizon)), energy is priced at that ratio's inverse (replays Hellontoast 57d1df6a, Artur91
    18a2046b: 2-3 extractors, 2 solars, then the lab).
  - Extractor value subtracts the generator cost of the energy its metal needs; lab and nano value are bound by the metal
    and energy left unspent (`[ANV-PROD]`).
  - Generators valued at two sites, beside the base or within the builder's reach (`[ANV-EVAL]`): the base filled up at
    4:32 and the commander saw no generator site; minutes 5-7 gave 22 extractors and no energy (smk314/315). smk316: energy
    300 vs the winners' 257 at 5:00 (was 197).
  - A lab no longer values a fighter's fight while two slots from now still come before the earliest raid (" early N"):
    second constructor at 115 s (was 218 s), 4 constructors at 3:00 (winners 4.5; was 2), smk318.
  - Crash: a core task removed before the poll aborted it reached `IRepairTask::Cancel` on a dead task (smk316 6:37);
    `AiTaskRemoved` now drops it. `Bridge_DefCanReach` clamps points onto the map (off-map crash, smk310).

## 2026-11-29 swe381-390, smk319-327: job time, the lab assist - docs/spectator/swe386-390-summary.md
- **swe386-390: 0/5.** Stops: 5:00 metal income; 6:00 damage share 0.18 and 0.25; 5:00 damage share 0.25 and 0.13.
  Killed 817 and lost 2262 over the batch. Gaps are in runs/vs_winners_386-390.txt. Army at 4:00 was 361 against the
  winners' 602.
- **Replay view** (winner [MADO]epienriz 6241036b against ours, swe387):
  - Theirs: vehicle plant done at 1:03. The commander built winds until 1:55, then guarded and repaired the plant past
    4:00. A Rover came every 3-4 s, about 25 units by 3:52.
  - Ours: 8 units by 3:53, a Blitz taking 18 s and a constructor 28 s. The commander kept building solars and extractors
    and first assisted at 3:32.
- **Changes:**
  - `Work::JobTime`: a job's time includes when its metal and energy can be paid. The builder's share of the income
    comes from its share of the build power. Extractors at 3:00 averaged 7.0.
  - Lab and nano value use the spending left after the build power already ordered (`Orders::OrderedBuildPower`). An
    Eye is valued at its heat, and the rez lab at its wreck metal.
  - SurfPower's live efficiency enters as a sqrt, weighted by the number of fights seen.
  - Work kind 8, "assist the lab": a GUARD on the lab. It is worth the metal the lab can spend that nothing else spends,
    times Production's value per metal, over the unit's build time. `OwnWorth` judges an assist by what it adds.
  - One converter helper, `ConverterDraw`, counting finished converters only; it feeds `RealPull`.
- **smk326:** 28 assist orders; the commander's first came at 6:23. Army 440 at 3:00 and 612 at 4:00 (was 361; winners
  602). The bank filled again from 6:00 (1630/1650), with energy waste and no converter. Batch swe391-395 is next.

## 2026-11-29 swe391-400, smk328-330: lab-death crash, the enemy army we never saw - docs/spectator/swe391-395-summary.md
- **swe391-395: 0/5.** Swings at 6:00 (3 games) and 5:00; swe395 crashed at 4:53. Killed 1020, lost 1668. Gaps are in
  runs/vs_winners_391-395.txt. Army at 4:00 was 440 against the winners' 602. Kind 8 (assist the lab) acted 3-23 times
  a game: a Blitz took 7.6 s guarded against 14.4 s alone.
- **Crash (swe395 4:53, Access violation):** a Grunt killed our vehicle plant. BARb's lab fallback in
  `CFactoryManager::DisableFactory` (`checkBuilderFactory`) then queued a replacement plant itself, through core tasks
  our orders had already aborted. Removed: the builders decide labs (Work kind 5). smk328 ran 8 min clean.
  `tools/swing.py` now prints `CRASH at m:ss (frame N) in ...` instead of "no swing" for a crashed game.
- **Enemy army:** the lab built constructors at a Director ratio of 6-15 while BARb's army was larger. The core does not
  forget enemies; the army had never been seen (12-23% of the map per minute, no radar; known 26 against a true 506,
  swe394). Changes:
  - The new bridge `AiGetLostEnemies` adds the enemies we lost track of (SCRIPT_SIGHT.md).
  - `Economist::InferredEnemyThreat` bounds the estimate below by what the enemy's estimated income buys at our own
    strength per income. Unscouted, the ratio now reads 1.0 (smk330), the guess a player makes before scouting.
  - Seen in `[ANV-CHECK]`: "lost track N", "inferred threat X vs seen Y".
- **smk330:** army 1021-1272 at 5:00-8:00, BARb's 1220 at 8:00. Lost track read 120-355 metal.
- **swe396-400: 0/5.** Swings at 5:00 (3 games), 6:00 and 7:00, all on damage share (ours 0.18-0.36). Army at 4:00 was
  361 against the winners' 602. In swe396 one Incisor killed 9 Rovers near our base, and the op against it killed
  nothing. Gaps are in runs/vs_winners_396-400.txt.

## 2026-11-29 smk331-336: hit chance with blast and lead, their income from spots, the enemy army bound

- **HitChance** (brain.as): a weapon's chance to hit now counts its blast radius (engine DoExplosionDamage: damage falls
  linearly to the edge; the radius is damageAreaOfEffect/2) and its predictBoost (engine GetLeadVec: lead error uniform in
  ±(1-predictBoost)). predictboost is a new fact (`tools/gen_facts.py`, Facts::PredictBoost). The old model equalled the
  engine for predictBoost 0 but scored every splash weapon as a point shot (Rover choice against Grunts, swe396 4:44-5:07).
- **EcoPos claim rate**: unseen spots count as theirs at the rate we found spots taken among the spots we looked at, faded by
  the time since we looked (age / cross time). smk333, their income estimate against BARb's real one: 6.6/6.6 at 2:00,
  17.3/20.4 at 4:00, 32.3/31.8 at 7:00 (the old estimate read our own income, 78.8 at 7:00).
- **Enemy army inference**: the old one (our strength per income × their income) read r 2.4 against a true 0.94 at 3:00
  (smk333: BARb's lab made 386 of army while ours made 7 constructors). A lab ceiling (their labs' fighter rate, no faster
  than their income) alone read 1836 of army at 5:00 against BARb's true 258 (smk335: its metal went into 3730 of statics
  by 6:00), r 0.3 while 2.4x ahead. Both are ceilings; the lower holds: smk336 inferred stays under what we see, r follows
  the true ratio times the trade (5:00: true 2.27, trade ~0.45, r 1.0). The gap there is fight quality: damage in metal
  1776 dealt vs 1756 taken at 8:00 with 2.3x the army.
- Batch swe401-405 on this.
- **swe401-405: 0/5**, every swing on damage share at 5:00-6:00 (0.16-0.41); killed 861 against 1946 lost. r no longer
  pinned (1.0 in 1 of 20 minutes, was 16 of 20). Spectator: raiders drew one unit at a time; no attack while ahead; the
  lab built constructors while behind.
- **Pickets answer raids**: a posted unit joins an op on a raider on our side if it arrives within the fight time plus
  the raider's kill time on our building nearest it (hp / its dps). Fight time alone: ops of 1 unit (swe401, two Grunts
  killed 5 extractors and a solar). smk337: ops of 3-9 units.
- **The first fighter in time**: a fighter passed over comes only after what the lab makes instead (the longest build
  time of its unarmed options); the just-in-time test used two of the fighter's own build times. smk337-338: first Blitz
  at 141 s, army 31 vs 146 at 2:00; smk339: first Blitz at 97 s, army 141 vs 26 at 2:00, killed 146 against 100 lost at 4:00.
- Batch swe406-410 on these two.

## 2026-11-30: swe431-435, site occupancy, reclaim share (installed, untested)

**swe431-435** (aim churn fixed, wreck reclaim priced by the delay): 1 win (swe431, BARb's commander at 6:41), 4 swing
stops on damage share (0.29, 0.35, 0.24, 0.21; swe432/434/435 at 5:00 while ahead on army 2.5-9.3x). Ground aim acted on
7.5% of shots in contact (11 hits of 16 judged). Wreck orders 44 (were 0-1), but up to 7 constructors went to one field.
Opener gap unchanged (energy before the lab 1 vs the winners' 3; energy income at 1:00 50 vs 78). Notes:
`docs/spectator/swe431-435-summary.md`. swe436-440 stopped at swe438 for the owner's own test game.

**Changes since, installed 2026-11-30, not yet played:**
- *Site checks read the occupancy map* (owner: "we merged the map for you, you know all the occupied positions").
  `Bridge_CanBeBuiltAt` asked only the terrain sector and the engine; it now also runs the site search's footprint test
  (`FindBuildSite` at radius 0) against our blocking map: our buildings, the sites given to other builders, lab exit lanes
  (`block_map.json` yards). Before: two constructors to one solar 5 frames apart (smk358 f=13920/13925); a solar in the
  lab's exit (owner's game, 2026-11-30).
- *Exact sites are reserved* (`Orders::Issue`): only searched sites were blocked; now every new site is, except a frame we
  resume or an upgrade over our own extractor. A re-issued order drops its own reservation before it is checked again.
- *Reclaim by share*: a field's value for a builder is what is left after the builders already there reclaim while it
  walks, shared by reclaim speed (swe431 f=11850: 7 constructors to one field; swe433: all 7 on reclaim at 6:00).
- *Display*: an `&out` dictionary read is written back even when the key is missing ("ordered -47763603 s ago").
- `core/circuitai.patch` regenerated against f4a6ca3 (applies cleanly).

**Open:** risk at wrecks a raider just made reads ~0 (RiskPDeath sees only enemies in sight; the killer out of sight is
forgotten - needs its last-known state at our loss); one-unit answers to lone raiders (all five games); enemy extractors
seen and then out of sight don't mark a spot taken.

### 2026-11-30 (later): owner's test game
- The site check broke every extractor order: 203 of 203 failed with "no site or target", and the commander stood idle on
  its spot. BARb reserves all metal spots in the blocking map against every building, extractors included. Fix
  (installed): an extractor is placeable when the metal manager reads the spot open and the engine check passes
  (`Bridge_CanBeBuiltAt`).
- With nothing drawing energy, the commander built a solar and three winds in the first 37 s while the store stood full at
  1052/1052. Cause: a builder valued a generator's whole output, wasted or not. Fix (written, not installed, no game yet):
  only the part of its output that is used counts. The rest is income above the real draw, less the converters' spare room,
  whenever the store is full by the time the generator stands. `[ANV-EVAL]` logs `used`.
- Constructors were sent to metal spots held by enemy extractors. The spots' open flag counts our and allied extractors
  only. New `EcoPos::TheirSpot` (written, not installed, no game yet): an enemy extractor we know of, in sight or seen before,
  marks its spot taken for the builder's extractor pick and the expansion order. The core keeps a building's record until
  we look at its place and find it gone.
- The site check also refused every site before the first frame, so the opener saw `0 energy options ... labs:` and
  planned extractors only: 6 extractors, no lab, energy stalled at 1:00 (owner's game). Fix (built, installs when BAR
  closes): before frame 1 the terrain and engine checks decide.
- The opener had no exit with no lab to plan: it held the commander on extractors alone, so the builders' valuation never
  ran and never saw the energy stall. Now it hands over at once when no lab can be placed (installed, no game yet).

### 2026-11-30, check games smk359-361 (Comet Catcher, Armada vs Cortex, swing stop)
- smk359: no lab by 2:17. `Bridge_CanBeBuiltAt` called FindBuildSite with radius 0, which probes `endr*endr*4 = 0`
  offsets, so every non-extractor site was refused once the game began. Now one cell of search (4 nearest offsets).
  The opener also fell back to the pre-game site when no site beside the commander was free; it is now checked
  live (else near home, else not an option): the refused solar site had been ordered twice.
- smk360: lab 54 s, 3 failed orders in 6 min, update max 8.8 ms (was 100). vs winners: inside their q1-q3 from 3:00
  (m_inc 15.8 vs 12.6, 5:00 24.9 vs 24.8, army 990 vs 826); opener gap stays (1 energy before lab vs 3, 2 mex vs 3).
  Solar and nano ordered in the vehicle plant's exit: a finished order released its block, so every finished
  building left the blocking map with its yard. Now the block stays with the building (the core frees it on death).
- smk361: lab 55 s, yard clear, 3 failed orders. Swing at 5:00 on damage share 0.21 vs 0.79: raids still go out
  one unit at a time ("route for 1 units" x16); the open combat item, next.

### 2026-11-30, extractor range (owner: "metal extractors have a range they dont need to be built directly on"; "use the game's own tests")
- An exact extractor order whose centre is refused looks for the nearest site the game itself allows: BAR's spot finder and
  mex denier ported into the bridge (AiMexValidAt, AiMexSpotHeld). A first copy that judged only squares within one radius
  accepted a site the game refused (smk363 spot 43).
- Our own unfinished frame on the spot is resumed where it stands (smk366 spot 74: the commander's frame, left for a Grunt
  raid, read "centre refused (engine)" and an extractor was sought around it).
- Cameras: set back half their sight and searched within the other half; a cell is ordered again only after more losses
  there (smk367: 17 "failed build armeyes ... no site" in 17 s).
- smk367: 0 extractor failures, 13 extractors / 35.8 M at 6:00. smk368: 0 failed orders, lab 54 s, 6 extractors at 3:00.
  Still open: fights (swing on damage share 0.24-0.33 in smk365-368), constructors at 4:00 (2 vs winners 4-7, smk368).

### 2026-11-30, tooling and raids (smk370-375)
- Tooling (owner: "keep the tooling up to date and use it"): swing.py stops a game through `LuaUI/STOP`, so the demo is
  written (smk368/369 had been taskkilled to 0 bytes); run_replay.py sets `ReplayEndFrame` from the demo's last keyframe;
  `tools/game_view.py capture|blind|timeline` gives our games the winners' deep capture.
- Heard hits: a contact is dropped only against an enemy in radar or sight now. Before this, a Wolverine remembered at
  their base cancelled the contact of an unseen one that killed a Flash (smk370 f=10740).
- Ops: new targets are chosen first, then leftover units reinforce. A candidates line once a minute shows each spot's
  defence, loss, walk time and score (zero scores had been dropped silently).
- Raid defence: their placed commander's reach is counted only for the time their side has to react, which is our walk
  inside the target's sight or their radar (`ViewTime`), plus the fight. Before this, every spot read 6.5 (smk372). The
  running op now uses the same measure, which removed the 256 launch/recall flips of smk373.
- smk374, swing at 3:00 on metal income (11.2 vs 13.5, extractors 4 vs 5). Two causes:
  - Two solar frames cancelled at progress 0 counted as producers lost to raids. Producer life read 143 s, every free
    spot was worth 0, the plant's constructor value was 0.00 and its first constructor came 1:12 late. Fixed: the core
    exposes the killer (`AiDeathAttacker()`, SCRIPT_SIGHT.md), and only a death with an attacker is a loss.
  - Raids launched and were recalled the next update. The home value of the units being judged counted those same
    units as the existing answer: about 0 at home and full once they had walked. Fixed: those units are left out of
    the answer (`DefenceGainGroup(..., excl)`), at launch and on the recall alike.
- `[ANV-TRADE]` / `[ANV-DMG]` counted raw damage; the commander's D-Gun read as Flashes taking 146048. They now count at
  most the hp a hit took, as the harness does.
- Owner's tactic (#131): fight from among their buildings (cover, their own fire on their economy, death splash).
  It is open; a replay view of winners' raids comes first.

### smk376-377 (2026-11-30): producer losses, home value over the absence, recall as a marginal

- **smk375 is no result:** `out` is reserved in AngelScript, so the script did not compile and the AI dismantled at f=81.
  `tools/swing.py` now prints `NO SCRIPT: <first ERR line>` instead of "every stat even or ours".
- **Producer losses count only kills** (`AiDeathAttacker() >= 0`). smk376: Lm reads "-" until the first real kill. The
  plant's first choice was a constructor at f=1740 (smk374: f=4108 with cancelled solar frames read as losses).
  Extractors 6/4 at 3:00 and 9/7 at 5:00.
- **The home value excludes the judged units** (smk374's launch/recall flapping is gone). That alone overshot. With
  every judged unit left out the baseline is "no answer anywhere", and RaidEval counts raids over the whole economic
  horizon, so home read 2000-25000 against raid gains of about 100: 110 "stay home" and 1 raid in 5 minutes (smk376).
  **Fix:** `DefenceGainOf(..., win)` counts only the raids within the raiders' absence. Both raid terms are linear in
  the horizon, so the window is the same evaluation over min(Hr, win). At launch the absence is Home → target → Home;
  for a running raid it is the squad → target → Home. smk377: 14 launches. Home still reads 300-5000 with 0 raiders
  due; the remaining cause is the `(sU/R)^2` odds against an empty "stay" group (open).
- **smk377 flapping, new cause:** a Flash was recalled for a Grunt another op already fought, then relaunched in the
  same frame (10 recalls and 12 launches in 1:20, f=4830-6600). **Fix:** the recall values what the raid's units ADD
  to the op on that enemy (fight with both minus fight without them), the launch's own join test. Judged in smk378.
- **Open (smk377 spectator):**
  - 7 of 14 raids went to spots BARb never held: (7584,5200) and (7488,3728).
  - Their income reads 17.6/25.3 against a true 13.5/18.1.
  - Both come from the dark-spot claim model. "open from -": no scout ever saw an open spot on their side, so every
    dark spot within a crossing counts as taken. The cap at our own extractor count is the parity prior; it is not
    the bug (smk376: theirs == ours). The gap is the scout look at their extractor field, and then claim order from
    their start.
  - At 4:00-4:30 all 5 Flashes were on 5 one-unit raids, and the army went from 2x BARb's to behind it.
- **Open:** one enemy op takes every free unit ("a defended objective takes every free unit"), so a second Grunt finds
  "free 0" (smk376 3:34-3:45, three extractors lost). That needs a unit-by-unit allocation across the live threats,
  the detach loop's marginal test applied to free units.

### smk378-379 (2026-11-30): where BARb claims, and from which base
- **smk378** (recall as a marginal): no launch/recall flapping (stay home 191 -> 11, none free 8 -> 0); swung at 7:00 on
  damage share 0.28. 9 of 10 raids went to spots BARb never held, no building killed. BARb's true claims from (6899,684)
  ran west along the ground; two spots 645/1080 away in a straight line came last (6:27, 6:52). Our order was straight-line.
- **smk379** (claim order by their commander's ground walk, `TheirWalk`, also in "their income"): swung at 5:00 on damage
  share 0.34 (income 27.2 vs 15.8, extractors 11 vs 6). 5-7 of 28 raids now reached real extractors (smk378: 1 of 10),
  each with an LLT beside it: no building killed. But the order was ranked from (7372,3072), the box centre: the enemy
  base estimate never left it (blind input, now logged as "from base" in [ANV-CHECK]). BARb started at (6899,684) in 70 of
  70 Comet Catcher games.
- **Fix (smk380)**: core `GetEnemyBasePos` takes the best evidence first - a seen lab, else their buildings in their start
  box, else all buildings, else the box (`CSetupManager::InEnemyBox`); [ANV-CLAIMORDER] logs again whenever it moves.
- Open: a prior before anything is seen (our own start valuation of their box costs 49 s pregame: too slow as it is);
  price the LLT at each target before launching; the 2-second launch/recall churn at (7568,1536); scouts lost 5 of 6.

## 2026-11-30: the Rust core (core-rs) plays its first openings - rs006-rs017

The brain is now Rust modules in `core-rs/src/brain/` (no AngelScript, no CircuitAI). The first games found these, each
fixed as a computed decision (5-minute games vs BARb hard, Armada vs Cortex, Comet Catcher Remake 1.8):

- **What a lab is** (rs007/008: no lab ever built). BAR's labs carry `canMove`, so `isAbleToMove` is no test. `mobile` is
  now what the engine's `UnitDef::IsImmobileUnit` means (a move type or flight); a factory is an immobile builder with a
  mobile option. MoveData getters are read only when `UnitDef_isMoveDataAvailable` (they dereference unchecked).
- **Path queries for flyers** (rs009: crash in the pathfinder for the Construction Aircraft, path type -1): flyers take
  the straight line, `path_length` refuses path type < 0. `tools/symbolize.py` maps the engine's crash frames in
  SkirmishAI.dll to Rust source lines through the PDB.
- **The factory order** (rs010/011: orders built nothing): a build order from a lab carries the lab's own position and
  `UNIT_COMMAND_BUILD_NO_FACING`.
- **Stall pace** (rs012: no extractor all game, every pick t=6e8 s): short of metal the engine shares income among all
  consumers, so a job runs at (income + stock over the job) / (demand + its own draw), not at income less demand.
- **Lab value** (rs013/014: a Flea worth 76 per metal with no enemy seen; then no lab at all): a lab is worth the force
  the metal it turns into units makes against the enemy putting the same metal into theirs (square law), on stakes of
  both economies' income over the horizon; the enemy's budget is projected to the meeting time.
- **One balance for free metal** (rs016: a second Bot Lab at 3:39 while the first drained the stock): stock over the
  time left joins income before what is spent comes off.
- **Raids that stop at the first spot** (rs015: `moving=1/13`): spots remember when we last had eyes on them; a raid goes
  to the enemy-side spot with the most unseen time per second of travel.
- **Solars past the shortage** (rs016: four solars, energy WASTE 56/s at 2:00, one extractor until 2:06): energy is worth
  the metal it lets run only for the part of the shortage still open (income, producers being built and stock count);
  beyond, only a converter's rate.

rs016 (8 min, before the last two fixes): army 432 vs 1815, buildings 1275 vs 3435, 9 extractors at 8:00. rs017 is the
first core-rs game under the full protocol (swing stop, spectator note).

### rs017-rs021: prices from what a resource unblocks (2026-11-30)

| run | stop | m_inc ours/BARb | army ours/BARb | opening | fault found |
|---|---|---|---|---|---|
| rs017 | 4:00 | 7.7 / 18.1 | 216 / 626 | 1 extractor until 3:31, 2nd lab 175 s | enemy army counted the commander |
| rs018 | 5:00 | 10.0 / 20.4 | 162 / 600 | 2nd lab 94 s, no constructor | lab draw from the mean of all options; Flea 267/metal |
| rs019 | 5:00 | 3.1 / 18.1 | 108 / 842 | 2 solars only, energy stalled 1:00-5:00, metal banked 1025 | energy priced at metal face value |
| rs020 | 4:00 | 4.3 / 18.1 | 0 / 484 | 3 extractors, then Aircraft Plant 77 s, first solar 213 s | pE=0.034 while a lab waited on energy; pM=92 from the first fighter against nothing |
| rs021 | 6:00 | 13.5 / 15.8 | 612 / 1650 | 2 extractors, Aircraft Plant 56 s, solars from 73 s, damage share 0.75 | bombers valued against a mix that cannot shoot air |

Changes (all in core-rs/src/brain):
- **Start metal** is read at the first update (the store is handed out after init: rs019 read 0); `[ANV-INIT] startMetal=1000`.
- **What a metal of our spending turns into**: each job records its value over its cost (`Own.vpm`, the lab's pick in
  `fac_order`); their draw-weighted mean prices metal while spending waits on metal (`pM`) and energy while spending
  waits on energy (`pE = dem_m/dem_e x that`). rs021: the Solar ranked first at 1:18 (`pE=0.826 ... armsolar v=13177`),
  against rs020's `pE=0.034 ... armsolar v=286`.
- **A lab's units take metal and energy**: as many are made as the scarcer of the two pays for; no converter turns free
  metal into energy.
- **A fighter is valued against the enemy's answer**: the lab's pick and the lab's value count the enemy putting the same
  metal into its army, and (from rs022) into the tier-1 fighter that does most against our army with the new units in
  it, compared with its answer to our army without them. rs021: a Construction Aircraft won a lab pick at 2:30
  (`armca=10.986 armthund=9.194`), where rs019's Construction Bot lost to Pawns until 3:40.

### rs022-rs037: the commander's opener, prices at face, splash, towers (2026-11-30)

Swing stops (metal income ours vs BARb at the stop; notes in `docs/spectator/<run>.md`):

| run | stop | m_inc ours/BARb | fault found |
|---|---|---|---|
| rs022-rs033 | 4:00-8:00 (rs028 to the end, even) | 6.6-20.4 / 20.4-29.5 | commander idle with every option negative (rs030-032); prices pM=1 pE=0 in the opener; commander lost alone at far extractors (rs025, rs028); BARb's towers (up to 6260 metal) never in our logs |
| rs034 | 7:00 | 19.2 / 31.8 | a lab priced the next constructor at pE that its own order recorded: pM 1 -> 188563, constructors only |
| rs035 | lost 14:38 | - | 14 labs, 212 Pawns; lost 15189 vs killed 4378 to Levelers, Guardians, Gators, Raiders, Maws, all in sight |
| rs036 | 6:00 | 6.6 / 18.1 | 3 Pawns raided while the base lost 2435 |
| rs037 | 20:00 | 91.5 / 127.3 | economy ahead until ~18:00; 180 Construction Bots, 16 labs, 284 Pawns, 17-25 builders idle, ~4000 of 4300 metal banked from 13:00; lost 35214 vs killed 5087 |

Changes (core-rs/src/brain):
- **Constructors at face energy** (rs034): a lab's constructor values its energy jobs at `dem_m/dem_e` (the metal they let
  run), not at `pE`, which is built from what the labs' own orders recorded.
- **A lab's constructor branch is bounded by free metal** (rs035: 14 labs), as its fighters already were.
- **Splash** (`defs.rs splash`): a weapon hits the units inside its blast (pi aoe^2 over the target's footprint, at most the
  group), each at the mean of the engine's falloff with edge effectiveness over the disc.
- **The army leaves only when it outfights the whole enemy force** (rs036), the unseen part (the lab-bounded prior less what
  is seen) included; otherwise it holds at the front extractor.
- **Towers** (rs037): a builder job worth the buildings and extractor yield in a tower's reach times the share it adds to
  the towers already there against the whole enemy army, less its cost (`tower:... [worth have with en at]` in `[ANV-PICK]`).
- **Spare builders take the jobs first** (rs037): a new constructor is worth the job after the ones the idle and helping
  builders take.

### rs038-rs051: demand from the engine, constructor life, hunts, prices that feed themselves (2026-11-30)

| run | stop | m_inc ours/BARb | fault found |
|---|---|---|---|
| rs038-rs045 | 4:00-9:00 | - | builders lost at far extractors (rs038: 5 of 9 by 5:00); the unseen enemy never reduced by kills (rs039: 4714 vs 717 real); demand read only from our orders (rs040: pE=0 with energy empty 3:00-6:00); one Grunt in sight killed 2 extractors, the lab and 4 Ticks (rs041); a pull above income read as no free energy (rs042); a 20 s job priced over the 450 s horizon (rs043); a store that runs dry before the jobs end (rs044); 22 Pawns lost at two towers (rs045) |
| rs046 | 11:00 | 20.4 / 52.6 | few constructors; Grunts took 27 extractors |
| rs047 | lost 18:22 | led 6:00-13:00 | 151 Construction Bots built, 131 lost; 10-12 Bot Labs; army 1134 vs 2395 at 11:00; energy stalled 9:00-15:00 with metal 3120/3300 (pM 4.84, pE 0.51); resurrected units killed 55 of ours |
| rs048 | 4:00 | 15.8 / 20.4 | army 0: a lab order recorded at pM fed pM (1 -> 18 -> 86), armck=569 vs armpw=33 |
| rs049 | 4:00 | 8.9 / 20.4 | the same loop; our army projected at lab capacity |
| rs050 | 5:00 | 15.8 / 24.9 | pM fixed (max 14); a fighter valued against the fighters our labs were assumed to make, so they made constructors |
| rs051 | lost 15:55 | led 4:00-12:00 (59.4 vs 44.0 at 11:00) | army behind all game (960 vs 4123 at the end); the army held at our own extractors at ratio 1.43 (7:50-9:10); 8 Bot Labs + 5 Aircraft Plants; no T2; Termites killed the commander |

Changes (core-rs/src/brain):
- **Constructors live as long as ours do** (rs047): mean life = (ages of the living + lives of the dead) / deaths; a job is
  worth its value times the chance the constructor lives to finish it, less the rest of that chance of its cost.
- **Builders free before a new constructor is out count as spare** (rs047), and constructors in production count too.
- **Hunters** (`[ANV-HUNT]`): fast members chase a raider seen on our side when they beat what can join it in the chase
  time (square law) and the raider's value plus what it kills meanwhile beats their losses; a chase longer than the
  raider's run to the line halfway between the bases is dropped (rs050: t=689 s, the Flea and a Pawn died far out).
- **Metal binds only for the draw energy lets run** (rs047).
- **Lab orders at face** (rs048-rs051): the lab records and compares a constructor at metal 1. Recorded at pM it fed pM; compared
  at pM it won exactly while metal was short, which is when a raid is on. Scarce metal raises a job's output and its cost
  alike, so the price cancels from its return.
- **Our army at the meeting** (rs048-rs050): what stands plus the fighter metal our labs have actually been making, projected
  to when the armies meet (not the labs' capacity: valued against fighters it assumed, the lab made constructors).
- **A lab order worth less than its cost is not made** (rs051: armpw v=-0.37 executed).
- **An intercept is rated over the raider's time to kill the building**, not our travel: a building the army stands at had
  near-zero travel and outrated every attack (rs051).

### rs052-rs063: extractor upkeep, the raid stake, metal over the horizon as force, sized detachments (2026-11-30)

| run | stop | m_inc ours/BARb | army ours/BARb | fault found |
|---|---|---|---|---|
| rs052 | 6:00 | 6.6 / 24.9 | 0 / 1440 | energy shortage read as 0 with the store empty: demand was paced by metal, and metal had collapsed because the stalled extractors stopped (an extractor draws 3 E/s, paid before it yields); 2 Incisors took 8 extractors and 7 solars |
| rs053 | 5:00 | 18.1 / 20.4 | 0 / 344 | upkeep summed to -62 (a producer's output is negative upkeep); raiders in base staked at their buildings' cost only, armck 15.8-17.3 over armpw 9.8; 11 extractors built, 3 standing at 4:00 |
| rs054 | 12:00 | 50.2 / 62.8 | 1134 / 2730 | longest game since rs051; even to 4:00 (15.8 / 15.8); the lab made only Construction Bots 5:13-9:45 (22 by 10:00, winners 7) with armck rising 17 -> 38; the intercept target flipped across the base every 1-4 s (f=6690-6810: (2112,4336) <-> (912,2304)); two Grunts killed ~40 of ours in sight; 4 Bot Labs, no T2 |
| rs055 | lost 13:52 | 50.2 / 64.0 (13:00) | 4320 / 4680 | the meeting split acted (meet=38 s; 122 Pawns, 28 Construction Bots, 5 by 10:00); army even all game, buildings half of BARb's from 7:00; metal banked 1875/1900 at 9:00 with energy short and read as not (the demand counted builders still walking: dem=44 against 32 drawn); 183 intercepts, no attack; Levelers never seen killed 21 Pawns in 16 s, then the commander at base |
| rs056 | 17:00 | 38.7 / 89.2 | 3402 / 6395 | site demand acted (dem tracks spend 6-10 min; 7 constructors by 8:00, rs055 3); the bank still filled 10-13 min with energy short (eInc 379 against 465 drawn); n_att=0 all game - an intercept at v=0.0 on a Rover long unseen held the army home, so it never looked at their side (162 of 283 target changes); intercept flips at near ties (v=14.2 / second=13.8); Wolverines and Levelers never seen killed 95 Pawns in 13:xx |
| rs057 | 13:00 | 31.8 / 45.6 | 4482 / 6535 | radar valued from unseen losses: right to wait (46 of 47 losses to killers in sight), first positive at 10:34; no Construction Bot 3:00-8:00 with the bank full (an extractor's metal capped by our spending without the new constructor); 204 intercepts, 6 raids (a raid was worth 0.0), n_att=0 |
| rs058 | 14:00 | 41.0 / 59.7 | 1296 / 6395 | raid valued on inferred extractors: 1 raid in 116 lines (worth=24, one extractor x share, over the trip); income ahead 9-11 min (17 extractors vs 14), 2 radars; unseen Wolverines took the army 60 -> 27 Pawns in 7 s at 10:24, here=330, no retreat; Levelers took the second army at 13:08 |
| rs059 | lost 15:38 | - | - | the new constructor's draw acted: 4 Construction Bots 3:00-8:00 (rs057 0), then 32 at 9-12 min; 24 extractors against BARb's 20 at 15:00; 168 of 170 army decisions intercepts with the whole army (n=105) while Incisors took 56 extractors and 28 Construction Bots; no defences; commander killed by a Leveler at 15:28 |
| rs060 | 12:00 | 15.8 / 50.6 | 1404 / 2755 | unseen damage as force: hit= up to 702, never enough to retreat (no Wolverines this game); 44 Pawns chased single Grunts at the solars while 16 extractors fell 8:05-10:15 (10 -> 3); no tower built - every tower valued against their whole army (en=5435) |
| rs061 | lost 14:31 | 45.6 / 43.3 (11:00) | 6210 / 5135 (14:00) | sized detachments acted: 108 posts of 1-10 Pawns killed all 6 raiders for 1 Pawn; ~18 extractors lost (rs059 56), 4 Construction Bots (rs059 28); the body still went whole at raiders out of sight (125 of 140 intercepts seen=false, n=97-99 switching every 2-4 s); 124 Pawns lost the base to Levelers in 23 s, commander killed at 14:20 |
| rs062 | 10:00 | 18.1 / 38.7 | 1512 / 2514 | towers valued against the raid: positive from 1:49, 2 Dragon's Claws built - at the start, 250 out where the army stood; all 21 extractors lost stood 400-1700 from them; Grunt packs of 4-6 against posts of 2-3 Pawns; no scout (86 of their army known 4-6 min while it was 1218) |
| rs063 | lost 16:16 | 59.4 / 50.3 (13:00) | 3996 / 5240 (13:00) | an intercept no detachment pays for is dropped: 905 skips, intercepts 81 (rs061 140), 36 defend, 2 retreat; income ahead 11-13 min for the first time in the series; BARb's income to 118 at 15:00 |
| rs064 | 14:00 | 33.0 / 68.6 | - | towers moved to the front (base sites scored negative once the army counted as cover); Pawns lost to Pounders and Brutes (BARb vehicles); enemy estimate ~3x the truth |
| rs065 | lost 13:06 | - | - | 501 posts, 42 skips, 2 attacks; every intercept save at the cap (all our buildings, 5057-5842): posts took 57-77% of the army and killed little; a Grunt killed the commander, standing 18 s on a lab |
| rs066 | 17:00 | 5.4 / 91.5 | 1458 / 6833 | damage scaled by the share of its life a unit can fire (range gap): Pawn/Hammer ratio 1.34-1.37 (rs064 1.48), 129 Pawns, 0 other fighters; BARb Bot Lab (Grunts, Thugs, then a Can at 16:00 that killed 22 Pawns); 50 extractors lost to Grunts (7-8 held vs 24); 24 Construction Bots lost |
| rs067 | 10:00 | 23.8 / 27.2 | 2592 / 4965 | a raider slower than the army is hunted where it is, a faster one met at its building: 81 posts, 34 skips; kill share 0.62 (725 killed, 5 lost at 10:00); but 51 whole-army intercepts of one unseen Gator (w=0.02-0.04, no member within t_kill, loss=inf fell through to the body), a new building every 2-4 s, attack=0; energy stall from 8:00 (eInc 117-137 vs 210-280 at 6-7 min); metal banked full 6:00-9:00 with one Construction Bot (2/2/3/6 builders at 3/5/8/10 min vs BARb 3/4/7/7 + nano turrets) - the constructor was valued by its extractors alone, not the build power it adds; Instigators classed slower than our army were hunted at the cap save; BARb Cortex vehicles; no enemy building seen all game |
| rs068 | 13:00 | 31.8 / 72.7 | 432 / 5925 | builder safety ([ANV-SAFE] 260: 258 Construction Bot leaves, 2 commander leaves, t_kill=inf against one attacker - its foe unnamed, now logged); extractor hold per spot; unreachable intercepts skipped (678 skips with loss=inf, whole-army chases gone); metal no longer banked (600-940 from 5:00), builders 3/8/20 at 8/9/11 min; but the army fell 2646 -> 432 from 10:00 to 13:00, the body at times 2 units with the rest in posts (`defend n=2 ours=340` at 9:00); check_game: army idle while stronger 1-8 min, behind the winners on extractors, energy and constructors every minute |
| rs069 | 12:00 | 18.3 / 49.0 | 1620 / 3940 | tower reach kept extractors and the defend point out of BARb's towers; but extractors stuck at 6 from 7:00 and metal STALL 3:00-12:00 with energy WASTE 38-62/s: an extractor's hold was capped by our army share against their whole army, so near spots read v=-290 under solars (v=2733) and Dragon's Claws (v=956); no converter was ever a job. Fixed for rs070: hold is the local fight's share alone, a converter job values unspent energy, the extractor pick logs its hold inputs |
| rs070 | 13:00 | 22.4 / 49.3 | 0 / 4495 | local spot hold: extractors 11 by 9:00 (rs069: 6), income 27.5 at 10:00 (15.8), no metal stall until 11:00; but no extractor after 8:19 - empty near spots read held=0.00 (`mex:armmex@904,2296 v=8 [kept=8/555]`), as if a raid kept a spot for good; converter read over=0.0 against the jobs' full energy demand with WASTE 109-119/s; the whole army chased one unseen Instigator 9:00-11:10 then lost 2743 vs 705 to Levelers. Fixed for rs071: a raided spot is retaken (back=, won=), the converter reads the engine's draw, dead enemies are forgotten when all their reach is in our sight (rs069: 17 of 43 skip targets were dead) |
| rs071 | LOSS 15:37 (no swing) | 49.3 / ~70 at 12:00 | 3996 / 6473 at 15:00 | best economy yet: retaken spots gave 21 extractors at 11:00 (rs070: 11), no energy WASTE minute, dead enemies forgotten (36 of 3042 targets dead, all within 2 s); but Pyros from an unseen T2 lab burnt the base 13:20-14:30 (4806 vs 43) - a raider faster than us was saved at one building (`save=226 loss=376`); 3 of 4 converters built in energy stalls; the commander fought an Aggravator on t_kill=1.9 to hp 214, then died to 4 at 15:31; con 2/2/2/3 at 3-6 min. Fixed for rs072: a fast raider is valued for the buildings around where it is met, converter surplus counts the pull, the builder fight estimate adds the walk into range |
| rs072 | SWING 19:00 | 30.3 / 125.9 | 1880 / 4175 | longest game yet; the save for a faster raider counts every building in its reach (save 7558-8637 vs 226), the army came home (75 intercepts, 654 POSTs), converters only outside stalls (10, none in a STALL minute); but metal banked 1000-1776 from 5:00 to 14:00 with Pawns only (`[ANV-FAC] over=0.0`), 3078/3270 SKIPs `loss=inf` on gs~6100 against a real army of 949, BARb's T2 lab (11:33) never seen (docs/spectator/rs072.md) |
| rs073 | LOSS 17:21 (no swing) | 64.7 / 61.7 at 17:00 | 4366 / 6220 | first economy parity: a constructor's build power is valued against the banked store spread over its working time, builders 4 -> 20 by 13:00, income 45.6 at 10:00 (rs072: 29.5); lost when the commander fought one Brute on t_kill=6.5 and 5-7 joined within a second (`[ANV-SAFE] f=30975 armcom ... t_die=0.2 foes=7`) |
| rs074 | LOSS 13:20 (no swing) | 79.2 / ~32 at 12:00 | 3486 / 3962 at 12:00 | best economy yet, the army attacked (`attack (5236,801) n=23 ours=4172 enemy=1716` at 9:20); a builder's fight counts the foes that join it, the unseen army counts only what is fast enough to arrive; lost when the commander went 2200 out for an extractor on `held=0.00 ... risk=0` priced at its own cost -> rs075 prices it at the game |
| rs075 | LOSS 14:45 (no swing) | 67.5 / 61.3 | 3078 / 5210 | the commander's extractors priced at the game kept it off contested spots (`risk=` now counts the nearest known foe), but the spot read `held=1.00` against the raid mix and its radar and forward-lab picks carried no risk: killed 2100 out by 4 Lashers (cormist) and a Brute -> rs076 prices every commander job at the whole army's share, and a leaving builder goes only where no seen enemy can shoot (rs074: 108 s under fire 'leaving' to a Pawn) |
| rs076 | SWING 15:00 | 45.6 / 104.7 | 990 / 4510 | the commander survived for the first time in four games (forward jobs priced out: `mex:armmex@4184,2744 v=-220 risk=6546`, stayed 130-510 from base 6:00-11:00); but long-remembered enemies' grown discs gave every commander job the same `com_risk=23379` from 10:55 so it built nothing after; the army attacked into BARb's tower belt (14 Pawns for nothing, 10:55-11:09) and fell 2034 -> 678; 25 Thunders traded nothing; energy stalled 8 of 15 minutes; BARb's T2 lab (13:43) never seen (docs/spectator/rs076.md) |
| rs077 | SWING 26:00 | 57.1 / 162.6 | 10584 / 16191 | longest game yet; commander alive all game; ahead to ~17:00 (income 41.0 vs 31.8 at 10:00, army 5520 vs 2943 at 17:00), then our economy stopped (static ~10k 16-26 min) while BARb went T2 (lab 13:39, 12 Mohos by 26:00): we had no extractor-upgrade job, so `lab:armalab@1672,2776 v=-618`; 47 constructors died, 45 within 60 s of a leave begun at t_die 0.2-6 (`armck #5691 leave ... t_die=0.7`, a Grunt); commander jobs priced out from 14:00 (`[com_risk=4821]` 460 from home) (docs/spectator/rs077.md) |
| rs078 | SWING 15:00 | 35.9 / 66.3 | 1728 / 4700 | early leave works: 3 constructors lost (rs077: 47), leaves at t_die 6-10 s, constructors 11/15/20/26 at 8/10/12/15 (winners' curve); commander base-job risk 0-1976 (rs077 6-31k); no extractor upgrade (no advanced constructor): `lab:armalab ... left=11` priced at one builder's pace with 1.6-2.3k metal banked at 11-13; army sent to defend the extractor nearest BARb against a stronger enemy, `defend (5520,3904) n=41 ours=6859 enemy=11230`, 2826 lost for 220; Pawns only (137), Levelers killed 59; one Incisor killed 13 units over 8 min (docs/spectator/rs078.md) |
| rs079 | SWING 4:00 | 10.6 / 20.4 | 270 / 600 | the opening: one extractor until 2:12 (winners 2.8 at 1:00); the commander's extractor orders went missing 15 frames after each was given and the builder's own claim hid the spot from it, so it took the next spot each time ((1176,3336), (1256,3704), (1992,3288), then (904,2296) 1100 out); 117 constructor leaves from a Rover (corfav, `t_die=23.9`) the commander was fighting, and leave targets 4800 out toward BARb (`to (5978,4141)`) while home was 300 away; lab before the near extractors, converter at 54 s (docs/spectator/rs079.md) |
| rs080 | SWING 15:00 | 25.0 / 58.7 | 1782 / 4238 | extractors 2/2/4/3/6 at 1-5 min (rs079 1/1/2/1; winners 2.8/3.4/6.3/9.2/12.2); home as a leave target took 959 of 1883 leaves, the longest leave 2587 (rs079 4800); the new `[ANV-DROP]` line showed the 'dropped' orders were in flight: an AI's order reaches the unit through the net 15-62 frames after it is given, and the check at 15 frames switched the builder off it (35 of 36 in the first 6 min arrived later); no advanced lab: `lab:armalab ... free=0.0 made=-0` with all income spent, v=-2859 in every pick; the army split, `defend n=1 ours=175 enemy=4293`; the enemy estimate `unseen=0` from 9:40 (budget = what they earn as we do, less what we killed) saw 0.3x of BARb's army (docs/spectator/rs080.md) |
| rs081 | SWING 8:00 | 22.2 / 24.9 | 996 / 2031 | orders counted in flight until held: 106 false drops (rs080) down to 5 lines, two of them still false (a guarding builder's guard read as the order held; now the queue must hold that build, command id = -def); converter `over=0.0` from 3:00 as `asked` rose 37-190; the Pawn's `r=` rose 0.55-0.93 with the splash priced against the bigger clump, still the top pick in 13 of 15; a new lab taking metal from current spending was valued as if our Bot Lab made nothing of it: 3 Bot Labs and a Hovercraft Plant on 11-13 metal/s, army 216 at 5:00 against the winners' 861 (now `kept=` subtracts what our labs make of it); a Rascal lived in our base 3:32-8:18, chased 269 times (docs/spectator/rs081.md) |
| rs082 | SWING 6:00 | 3.9 / 21.5 | 162 / 626 | three Construction Bots 1:52-2:22, then no fighter until 3:20 (a fighter valued as one unit against their whole force: Pawn 0.27-0.64 against armck 1.9-4.7); a Rascal and an Instigator in our base from 3:12 killed every extractor by 4:18 (2/3/3/1/0); builders fleeing cut `spend` 15.0 -> 4.8, so 11 lab frames went up as 'free' metal (8 Aircraft Plants, one finished; now the metal owed to unfinished frames is spoken for); `never held` still false (orders to different units arrive out of order: now lost only past the longest delay seen); the enemy income floor took our income with reclaim, 3.7x BARb's (now our extractors' peak yield) (docs/spectator/rs082.md) |
| rs083 | SWING 4:00 | 9.9 / 20.4 | 108 / 626 | a fighter at the lab valued as the batch it makes before a raid crosses: armpw 2.2-12.4 (4x), but armck rose to 8.3-33 - each extractor kept for certain, `won=1.00` with no fighter of ours, as the retake share was 1 before any raider was seen (now our home share against their force, as `held`); 5 Construction Bots before the first Pawn at 3:34; 7 Aircraft Plant frames and a Vehicle Plant frame put up 3:11-3:45 beside Instigator #20370, each killed (non-extractor frames carried no risk; now charged at the raid share they lose, output included); the commander left two Instigators 9 times of 12 on `t_die=29.5 t_kill=39.4` (every attacker counted alive to the last; now the damage taken killing them in turn) |
| rs084 | SWING 6:00 | 8.9 / 20.4 | 300 / 1550 | Aircraft Plant first (`lab:armap v=1871` over armlab 1527), first fighter a Thunderbird at 2:28; the enemy estimate went below zero: `earned=-646` at 3:14 against BARb's real 266 (our economy priced with its energy, their earnings in metal), the budget sat on its floor, `en=0` from 3:21 and every fighter negative (`armck=6.077 armwar=-3.112`) - now all in metal; the Bot Lab made 5 Construction Bots; an Instigator lived in our base 3:17-5:22 (a Solar, 2 extractors); our Thunderbird killed our Construction Aircraft (3:55); extractors 2/3/3/3/4 |
| rs085 | SWING 23:00 | 13.9 / 123.6 | 8208 / 11793 | longest yet (rs082-084: 4:00-6:00); our army 1.3-2.2x BARb's 6:00-21:00 but on `defend` all game but 11:45-12:00, while raids cut extractors 17 -> 3: the enemy estimate in metal still ran low early (our own second Bot Lab charged to them, `earned=-255` at 3:32 against a real 172) and 2-3x high later (their economy taken as our share of it: budget 1844/5518 at 7:00/12:00 against a real 605/1845; BARb's buildings 34915 against our 5955) - now their labs and economy at least what we saw of them; `owed=` kept constructors off lab frames in the raid but the commander started a second Bot Lab at 3:15 (frame risk now); 4 Construction Bots before the first Pawn at 3:54; extractors 3/3/3 at 3-5 min; the income floor stuck at our peak 41.0 from 11:00 while BARb's rose 42 -> 124 |
| rs086 | SWING 20:00 | 16.5 / 121.3 | 5920 / 13107 | army 1.05-1.48x BARb's 9:00-16:00, 0 attacks: the enemy budget 1.8-4.1x BARb's real army (`inc=57.1 earned=7234 budget=7062` at 9:47 vs a real 1737) - their income was taken as our peak (57.1, 23 extractors) while BARb earned 41, and their towers stayed in the budget. Fixed for rs087: their income no more than the spots we don't hold yield; every building seen comes off the budget. Also seen: a solar started beside a Grunt (`frame_risk=6422` but energy-short value 7451 left it first); Thunderbird hunting with `loss=0` bombed our extractor at 12:01; Rezzers raised 21 of our wrecks, `cornecro` never in our logs; extractors 23 -> 5. check_game: NEXT JOB factories at minute 1; metal stall 9 minutes; army idle while stronger 9-16. pM fix not yet in. |
| rs087 | LOSS 14:45 | 55.1 / 29.5 | 528 / 6550 | enemy estimate now close (`inc=34.1 ... budget=4372` at 9:58 vs BARb's real 4200; rs086 2-4x), 26 attack postures (rs086: 0); pM peak 7.48 (rs085 10.56). But our income 2x BARb's and the labs made 36 Construction Bots to 9 fighters: each fighter was valued on one crossing's batch, which the square law gives next to nothing against a 9x army (armwar=-17 vs armck=1.9). Commander killed at its start by a Wolverine never seen or on radar (no radar built). No swing stop: economy ahead all game. blind: our losses were Instigators/Incisors in sight 100%. |
| rs088 | SWING 8:00 | 15.8 / 31.8 | 108 / 1402 | fighters valued on the best batch up to the horizon: they now read positive (armwar=0.736 at f=8580, -17 in rs087) but constructors still first (armck=4.416); lost 1534 of army by 6:00 killing 0. Fixed for rs089: the enemy force fires on our army or our base, whichever it hurts more (rs087: an all-Thunderbird army read Cortex's army as 0, `enemy=0 ... budget=4229`); a started lab frame is resumed and priced at what is left of it (rs087: 53 Bot Lab frames left at 0-7%); the budget note shows eco/seen/lab. |
| rs089 | SWING 6:00 | 11.2 / 22.7 | 108 / 1230 | all four rs089 changes acted: 9 fighter vs 3 constructor executes; `enemy=` no longer 0 for an all-air army (`f=4740 ours=243 enemy=922`, but 9-24x the real army); a lab frame resumed (`frame=0.41`), 0 lab frames died unfinished (rs087: 78). First lab an Aircraft Plant at 1:31 where the Comet Catcher Armada winners (18a2046b t1, ea25036b t0) build a Vehicle Plant at 1:09-1:17 and a Rover every ~5 s: the pick at 0:23 read `en=1303` against BARb's real army 0, budget 382 at 1:31 against 0 - metal in their store counted as army (BARb banked 727 at 1:00). Army kept home at 3-4 min (`ours=248 enemy=4128`), Crashers killed the air army unseen (no radar). Fixed for rs090: their store (ours, scaled by their income) is subtracted from the budget (`bank=`); a frame a foe reaches before it is done is lost whole when we would not win there (rs088: `lab:armlab v=2368 [frame_risk=4470 won=0.00]`); [ANV-FAC] logs the fighter batch `n=`. |
| rs090 | SWING 20:00 | 4.3 / 119.0 | 718 / 7824 | frame risk acted (`f=16740 lab:armhp v=-695 [frame_risk=381 won=0.02]`, 5 lab frames, all finished); `bank=` brought the first lab pick to `en=22` (rs089 1303) and a Vehicle Plant (1:35, winners 1:09-1:17); batches Pawn n=2-3, Rover n=5. Our army led BARb's 1.03-2.87x from 3:00 to 17:00 and attacked 0 times: `enemy=` read 3-6x their real army (`f=21600 ours=3567 enemy=13235`, real 3034 to our 4190 at 14:00) - each enemy unit was valued at the more of its dps on our army or on our packed buildings. Fighters before any constructor (first Construction Vehicle 3:40); Grunts made 44 kills unanswered; 9 Rezzers never targeted. Fixed for rs091: enemy dps on our army when it can hurt it, on the base only when it can't; a bomb has no standoff reach (rs089 `corcrash ... them=0`); hunts tell dead from gone; an unseen raider is met at the building, not hunted at its last spot; builders on our side are hunted. |
| rs091 | SWING 12:00 | 42 / 49 | 3674 / 5600 | best economy of the series: 19 extractors at 10:00 (winners 24.4), income 46.6 vs BARb 43.0, no metal stall. Enemy dps on our army when it can hurt it brought ours/enemy to 0.5-0.6 of the true ratio (rs090 0.25-0.3), still 0 attacks; hunts end `raider dead` only on a kill; posts at our buildings. 4 Levelers, in sight 100%, killed 27 of ours at (4710,2343) 9:29-10:01 (11964 damage to 3315, 2261 metal to 0) and the army logged no decision from f=16530 to f=17820; `seen=-0` all game (BARb's extractors and towers on our half never seen, no radar). Fixed for rs092: their army mix is mobile only (towers counted where they stand); every army decision logged (` kept`), with the enemy mix behind the force (`fs= fe= mix=`); [ANV-DEF] lists each armed unit's facts at start. |
| rs092 | SWING 7:00 | 23.8 / 29.5 | 860 / 1575 | budget now 1.0-1.2x BARb's real army (761/700 at 5:00, 1013/1105 at 6:00, 1934/1575 at 7:00; rs091 1.4-1.9x); 15 raids, 0 attacks; every army decision logged (25 changed, 289 kept). Kill share 0.65 (killed 266, lost 143), but the economy stalled 3:00-5:00: no extractor finished 2:53-4:35, three constructors took a Dragon's Claw (`t=130`) at 3:14 against an Incisor raid - up at 6:33, the commander had killed the Incisor at 3:50 - and Advanced Solars; 5 extractors at 5:00 (winners 12.2). The plant kept making Rovers into the Incisor (`armfav=19.97(n=5 ...)` against `armflash=16.38(n=3 ...)`; force per metal 1.41 against 1.97). The budget steps with our own economy (an Advanced Solar finished: eco 1938 -> 2474, fe 1372 -> 361 in 1 s). Fixed for rs093: every fighter kind weighed at the same metal; a tower counts the part of its build a raider can already be there (its guard and its frame); the unseen mix holds only kinds with a path between the boxes. |
| rs093 | SWING 4:00 | 8.9 / 20.4 | 110 / 600 | `[ANV-REACH]` acted (ships out of the unseen mix); the plant made 2 Blitz (`armflash=4.835(n=4 ...)`, 900 energy each on ~25 energy a second) before its first constructor at 2:57; the base stalled on energy 1:31-4:00 (pE=1.18), the commander's wind turbine stood unfinished 81 s, no extractor finished 1:08-4:07. Fixed for rs094: a fighter batch is bounded by the energy free for building too (equal energy when energy binds, equal metal when metal does). |
| rs094 | SWING 18:00 | 6.7 / 82.3 | 3782 / 8006 | Energy bound acted weakly (`armflash=6.036(n=3 ...)`, rs093 n=4); then 2 Whistlers, a converter and a Bot Lab before the first Construction Vehicle (3:32-4:11); energy stalled 3:00-4:00; extractors 3 from 1:09 to 3:48. Our army led 3:00-14:00 (1612 vs 973 at 7:00) yet stood on defend: `seen=-0` all game, so their economy was a guess (`eco=3513` vs BARb's buildings 5025) and the budget read 2279 against a real 973, spread as 53 Grunts (`fe=7396`, the only kind seen). Single Grunts took 46 extractors (#15756 alone 9, 5:57-10:20; posts sent 1 of 18). Fixed for rs095: scouting - a member goes to look at their base when the guessed part of their economy is worth more than the member risked (`[ANV-SCOUT]`); a lost build order is reported once older than the slowest measured order. |
| rs095 | SWING 5:00 | 14.8 / 16.9 | 220 / 916 | Scouting acted (`send armflash#4736 to (7373,3072) ... guessed=822`, 1:30) but looked from their box's centre outward while BARb stood at (6899,684): 12 looks, `seen=-0`, died at 4:37. The order watch misfired (90 of 91 `never held: 13 frames, the slowest order took 12`): the commander's extractor read as lost and it took the plant 15 frames on; one extractor until 2:12. The plant made 5 Construction Vehicles and no fighter 1:29-4:16 against an Incisor rush; posts skipped every raider on `loss=inf`. Fixed for rs096: a slow order is resent once, lost only if the resend isn't held; their start assumed by our own start evaluator on their box (`[ANV-THEIRSTART]`), the scout looks there first; a post weighs only the unseen part of their army that reaches it and not the body (rs094: one Grunt read as `gs=1417`). |
| rs096 | SWING 6:00 | 20.4 / 24.9 | 324 / 950 | Posts acted: 115 POST vs 35 SKIP (rs095 0/48), one Grunt now `gs=144` (was 1417), posted Pawns killed 2 raiders; extractors lost to single raiders 1 (rs095 7). Their start assumed (6626,2828), BARb's real (6899,684): first sighting at 3:44 after 5 looks (an LLT and a radar), base never seen, 4 of 15 scouts died. The order watch still misread: the slowest order was measured only on orders held before their resend, so it stayed 11 frames; 40 `never held`, 19 drops, the commander's Vehicle Plant became a Bot Lab (`f=2805 [ANV-DROP] ... armvp`). Fixed for rs097: the delay is measured from the first send on every order held, resent or not; lost at twice the slowest delay (the resend, sent at it, has as long again to arrive); a building standing at the site counts as held. |
| rs097 | SWING 12:00 | 30.3 / 47.4 | 2806 / 4401 | Longest since rs094: our army larger 2:00-8:00 and metal income higher at 8:00 (38.1 vs 24.9), then the 9:00-12:00 fights lost to Pounders and Brutes. Order watch: 29 resent / 23 never held / 6 drops (rs096 50/40/19); the commander's Vehicle Plant at 0:54, the kind picked. But 572 defends to 1 raid: one Pounder read dps=1037 (`f=16200 ... enemy=18416 ... corlevlrx10.0(dps=1037`, their army 2310), as the blast model packed our group footprint to footprint (63 Pawns under one shell). And the slowest order stayed 11 until f=7737 (then 32-47): an order read as lost at 22 frames was never measured if it came at 30, so the commander's Solar was dropped twice (`can_build=true`) and energy stood at 0/1300 at 5:00. Incisors and Twilights killed 14 extractors; no radar (`v=-57`). Fixed for rs098: a group's spacing measured live (median nearest-neighbour distance, both sides) sets the ground a blast covers; orders read as lost are watched until they arrive, and measured. |
| rs098 | SWING 9:00 | 22.7 / 30.8 | 420 / 1031 | Both rs097 fixes acted: a Pounder now reads dps=182 (was 1037, `f=3495 ... corlevlrx0.1(dps=182`), spacing logged 10-32; a lost order measured late (`f=607 ... armsolar ... arrived late: 52 frames`), 3 resent / 1 never held / 1 drop. Lost to our own base: the Vehicle Plant at (1440,3216) faced east onto a mound (heights 286-321 vs the plateau's 237) and the commander's Solar at (1528,3112) filled the one gap north of it, so the plant's Whistler waited 3:00-5:55, Construction Vehicle #21 stood inside the plant and #28 pushed on the Solar's corner at (1567,3165) - all three moved within 8 s of that Solar dying at 5:51 (deep capture: d_pos, d_terrain). Army 0 and bank 1249/1250 at 6:00; one Grunt took 9 buildings. Fixed for rs099 (brain/site.rs): a lab's facing is chosen by its door lane (slope squares its units can't climb + our buildings in it, then the door's path to their base), and no other building is placed in a lab's door lane. |
| rs099 | AI stopped 17:08 (hang) | 30.2 / 107.6 at 18:00 | 9640 / 5265 | The lab-door fix acted (`f=2085 lab:armvp@1424,3536 face=1 f0:0/5804 f1:0/5644 ...`; factory idle only at 15:00). Better to 9:00 (army 1194/1105, income 36.4/41.0) but the army never attacked (`attack=0` every minute, idle while stronger 3:00-18:00): the enemy budget read 3261 against a real 1105 at 9:00 - the scouts searched the box's middle (6626,2828) while BARb stood at (6899,684), and from f=11910 seven died in turn at (6556,2346), the centroid of outlying extractors taken as their base. From 10:00 the game slowed (real s per game minute: 44, 80, 270 ... 976) until the engine stopped our AI in `dps_vs` under the extractor spots' `worth`: the whole enemy force was rebuilt for every spot. Fixed for rs100: the enemy force's frame-invariant part and our met force taken once a frame; their base from their labs only; a dead scout's spot counts as looked; looks cleared only when a lab of theirs is first seen. check_game now flags lag (a game minute longer than a real one). |

Changes (core-rs/src/brain):
- **Extractor upkeep from the defs** (rs052-rs053): standing units' energy draw (`upkeep`, producers excluded) is kept apart
  from the builders'; the shortage paces the builders by the metal we would make with every upkeep paid (`mFull`), and the
  metal a stall stops (`mFull - mInc`) enters the energy price.
- **Raid value** (rs053): a fighter is also worth what it moves of the square-law share against the raiders seen on our
  side, staked at what our buildings are worth: their cost plus what they make over the horizon (`raid=` in `[ANV-FAC]`).
- **Metal counts as force only before the meeting** (rs054): a constructor's extractor yield, and a new lab's output, are
  valued as fighters only for the part that comes in before the armies meet (`meet=`, home distance over their fastest
  ground raider); the rest is metal at its price. Valued as force at the meeting, nine minutes of yield outweighed the
  fighters that decide it.
- **A builder draws once it is at its site** (rs055): the demand counts a build order only within build distance of the
  footprint's edge; walking builders draw nothing.
- **An intercept worth nothing is no target** (rs056): a raider whose disc has grown past every building no longer holds
  the army, so with no live raider it raids and sees their side.
- **Radar** (rs055-rs056): valued from the metal lost this game to shooters neither seen nor on radar within its reach (the
  rate so far over the time left), times the share our army takes back once they are seen, less its cost. Unseen hits are
  kept all game as metal (the one-minute window was a constant, and nothing read them).
- **A raid is valued** (rs057): an attack on the extractors they are inferred to hold on their side (as many as ours), on
  spots unseen for the time their constructor needs to take one.
- **A new Construction Bot spends** (rs057): its own draw while it builds counts in the metal its extractors can be spent on.
- **Unseen damage is a force at the army** (rs058): the dps taken from shooters out of sight since the last decision, as
  that many of their kind that outreaches our sight; it enters `here`, so an army shelled unseen pulls back. Logged as `hit=`.
- **An intercept takes only the members it needs** (rs060): nearest first, each one more while it cuts the expected loss
  there by more than it is worth in the main body over the hold (its fighter value over the horizon, per second, times the
  raider's kill time); posted if the save beats the loss and that worth (`[ANV-POST]`), and the rest decide again without
  that raider. When the smallest such detachment doesn't pay, the whole body pays more still: the raider is dropped
  (`[ANV-SKIP]`, rs061).
- **Towers are valued against the raid** (rs060): the armed enemies seen on our side, or before any came, their fastest ground
  fighter - not their whole army, which our army meets; our fighters that reach the extractor before the raid kills what
  stands there count as cover, so a tower pays where the army can't be in time (rs062).
- Logs: `[ANV-ARMY]` gives `away`, the best attack value whether taken or not (`att`) and the enemy buildings known
  (`n_att`); `[ANV-ARMY] intercept` gives the raider, whether it is seen, its value, travel, kill time and the runner-up;
  `[ANV-FAC] raid=` is the lab's best fighter whatever it picks; `[ANV-HUNT] end` says how a hunt ended.

### rs106-rs108: lag, the enemy budget, energy in a stall, constructors under raid (2026-11-30)

**rs106** (Armada vs BARb hard Cortex, Comet Catcher): no swing stop; stopped at 15:21 (43:42 real, lag).
- Income: ours ahead from 3:00 to 14:00 (50.2 vs 38.7 at 11:00). At 15:00 BARb reached 126.8 with 8 converters and an advanced lab.
- Army: 8521 vs 4560 at 15:00, but metal killed/lost was 2830/7900. The army never attacked: `enemy=` was 3-6x BARb's real army, through `unseen=`.
- The one big fight was on defend at (4320,1840), 12:17-13:01: n=39 down to 5, mostly to Pounders.
- Energy stalled 10 minutes with `short=0.0` on every wind and solar.
- Builders took 403 s of think time per game minute at 14:00.
- Note: docs/spectator/rs106.md.

**rs107**: swing stop at 5:00. Income 11.2 vs 20.4, army 270 vs 840.
- One Incisor raided from 2:40 and was later joined by others. The constructors fled 140 times, and the extractors stayed at 4 from 3:00 to 5:00.
- The lab still chose Construction Bots: `armck=5.86` against `armpw=4.31` at `held=0.81`, with three Incisors seen.
- The budget was `earned=-627`: our share of earnings, applied to BARb, guessed `eco=2841` against BARb's 2100 buildings in all. So the budget fell to our own army.
- Note: docs/spectator/rs107.md.

Changes, tested together from rs108:
- **Pathfinder queries cached per frame** (`path_cache`, `Brain::path_len`). rs107 asked 169480 paths in the minute to 5:00 (`path=5260 ms`). Each lab option valued a constructor's path to every spot, again for each builder.
- **Converters draw nothing while the energy store is dry.** BAR's converters switch off below their level, so their capacity no longer comes off the measured pull in a stall (the rs106 `short=0.0`).
- **The guessed spending fits inside BARb's earnings.** Their economy, labs, bank and builders, guessed as our shares, are scaled to fit what they earned less the army we see, so `kept` is never below the army shown.
- **A new constructor's spots are valued at their own hold** (`spot_held`: what of ours reaches the spot before the raid kills it), not at the whole army plus the commander at home.

### rs115-rs117 on Hooked: the attack's gain, build sites, the commander's chase (2026-11-30)

Goal: 10 straight wins against BARb hard on Hooked 1.1.1 (Armada vs Cortex). Wins so far: 0.

**rs115**: swing stop at 16:00. On `defend` from 7:40 to 9:10 with ours=4717 against enemy=2995 (`att=-46.1`). BARb's real army was 815 against our 2325: the attack counted the fight as a cost, never as a gain.
- Change: the attack value now adds `killed`, the share of their army that meets us there, and subtracts `home_lost`, what their remaining army destroys at home while ours is away.

**rs116**: no swing stop; ended at 20:00 ahead (army 3841 vs 0, killed 6707 vs lost 4615), but not a win.
- Attacks traded 2.7:1 from 7:38 to 9:24, and BARb's lab died.
- From 7:46 the converter, solar and wind showed up only in `nosite=`: the site search reached only as far as one build's walk.
- Changes:
  - Energy and converter sites are now searched as far as the builder can walk and still finish within the horizon.
  - Spacing counts only the factories we own.
  - A unit of ours that disappears without a death event is dropped (`[ANV-GONE]`). Before this, a dead extractor kept the defend point at (0,0) for 8 minutes.

**rs117**: swing stop at 14:00. Income 7.2 vs 17.2, army 162 vs 3338. Note: docs/spectator/rs117.md; blind view: runs/rs117/blind.txt.
- No Wind Turbine or Converter all game. `armwin@2888,168 v=-92 [frame_risk=3152 won=0.00]` was 100 elmos from our start. A Wind Turbine has 196 health and a Converter 167, so either dies before help arrives and counted as lost for good, everything it would make included. A Converter on `over=80.3 m=1.00` was valued -115.
- The commander chased lone Grunts on BARb's half from minute 2 to 9: `fight at (2781,1300) to (1212,845)`, then at (461,698). The Solar it rated v=10296 at home waited, energy stalled from minute 4 to 10, and labs were placed where it stood: (1680,848), (1152,832), (384,656).
- BARb's commander killed 8 of our units between 2:51 and 6:07 (blind view: all of them in sight). Pawns were sent 1-5 at a time on `killed=251 loss=159`. The guard filter `is_armed() && !builder` left out every commander.

Changes, tested together from rs118:
- **A frame killed by a raid is rebuilt once the place is retaken** (`retake`). Its cost is lost in full. What it would make is lost until it is retaken and rebuilt, and in full only for the share of that fight we don't win. Pick notes: `[frame_risk won back again]`.
- **The commander holds at its job against a foe it outranges**, because it fires while it builds (`[ANV-SAFE] hold`). It walks at a foe only when that foe outranges it and can be caught, and leaves when a faster one outranges it.
- **BARb's commander counts as armed wherever we meet it**: the attack's target guard, a raider's intercept, and `foe_reach` for our jobs.

**rs118** (2026-11-30): swing stop at 11:00. Metal income 7.7 vs 13.2, army 454 vs 2588; killed 652, lost 3639. Note: docs/spectator/rs118.md.
- Hooked has 6 metal spots: 5.2 at each start and 2.0 at each of four mid-map. Our metal income led 9.2-10.2 to 7.2 from 4:00 to 8:00. The army was lost between 6:00 and 7:00: 507 down to 120, 779 lost for 120 killed.
- Energy was 0 from 1:40 to 2:05 with 750 metal banked, and every Solar read `short=0.0`. A Tidal frame in the pond (+80 e/s) counted as income from f=2500, while it was being built on an empty store until f=3750.
- **Every unit's ground range read 0.** BAR weapons aim at category bit 64 (`armcom_armcomlaser ... r300 ... m64`), and the check against the flags named SURFACE/UNDERWATER missed it. The commander's `hold ... range=0` and every reach `range_ground + speed * t` came out short by the weapon's range.

Changes, tested from rs119:
- **A weapon's targets are read against the categories units carry**: the bits of all ground units and of all flying units.
- **A producer being built gives energy from when it is done**: its remaining build time at the build power on it, at the pace energy allows. A frame nobody builds gives nothing.

**rs119** (2026-11-30): loss at 8:19, our commander killed at (1200,820). The range fix acts: all 109 holds read `range=300`. Energy hit 0 at 2:00 again with 750 metal banked. At 0:49 the Tidal and the Solar read `short=0.0`: the store's 583 was spread over the Tidal's life starting 70 s on, while a net draw of ~35/s emptied it in ~17 s. The commander went to the pond for Tidals (v=10923 against com_risk=4052), then, idle, chased a Grunt toward (1307,929). It walked into BARb's LLT (corllt), which no fight counted (`foes=1`), and died.

Changes, tested from rs120:
- **The energy shortage counts only the stock left when the producer is up**: the store less the net draw over the travel and build time, spread over its life. Producers being built count for the part of that life they stand.
- **A tower joins a fight** when its reach covers where the unit stands, or where it would fight from: within its own reach of the nearest attacker.
- **A unit that wins a fight with nothing outranging it holds where it stands, with or without a job**, and stops an earlier fight order.

**rs120** (2026-11-30): swing stop at 5:00. Metal income 7.2 vs 9.2, army 162 vs 800, killed 0 vs lost 742. Again energy was 0 at 2:00 with 737 metal banked, and BARb's buildings were worth 890 against our 380.
- **Replay view of the three Hooked 1v1 winners** in `runs/replays.db`:
  - TM_SlickLikeVik (1415ee.., Armada): LLT 31 s, Tidal 46 s, Bot Lab 54 s about 660 from start toward the pond, Tidal 72 s.
  - thompha (f2b2c4.., Cortex): Tidal 27 s 1000 out, lab 38 s beside it, Tidal 70 s.
  - epienriz (f644ae.., Armada): three home Solars by 28 s, Air Plant 37 s.
  - The reason: pond energy is the best on the map (80/s for a Tidal), and the lab that will draw it is planned with it. Ours valued the Tidal against the shortage standing at 0:13, without the lab about to be built (`armsolar v=1557 [er=20.0 short=15.1]` won), so the Tidal came at 2:08, alone.

Changes, tested from rs121:
- **The lab about to be built joins the energy shortage.** Each energy of its draw is worth the metal it lets the lab spend (`[lab_e= short_lab=]`).
- **Spots in their start box that their commander could have built on by now, and that none of ours sees, are theirs** (rs119: 65 picks of `armmex@32,1952`, three Construction Bots lost).

**rs121** (2026-11-30): swing stop at 5:00. Metal income 7.2 vs 9.2, army 162 vs 732.
- The lab's draw in the energy shortage acted: energy never hit 0 in minutes 1-4, where rs119 and rs120 hit 0 at 2:00.
- No pick went to BARb's start spot (rs120 had 65 or more).
- Metal still sat at 495-650 for four minutes, with one constructor until 2:00 (winners average 3.5), and lone Pawn scouts died at BARb's tower.

**An economy simulator** (`core-rs/src/brain/sim.rs`), from the owner: "you know how the game works do you really need to run it? wouldn't a model be more efficient?"
- It plays our economy forward second by second by the engine's rules:
  - jobs start when their builder arrives and draw build power x cost / build time;
  - a shortage slows every job by the same share;
  - upkeep is paid first;
  - a finished producer adds its income;
  - stores cap.
- It replaces the run of one-term corrections to `e_short` (rs119-rs121) that each took a game to find.
- `[ANV-SIM]` logs the state every 5 s. `cargo run --release --example sim_check -- ../runs/<run>/g00` replays the model against the harness truth 30 s later. Any model change is then checked on every logged game without playing.
- rs122 logs the first states. The decisions move onto the simulator once its error is known.

**rs122** (2026-11-30): swing stop at 9:00. Metal income 7.9 vs 11.1, army 315 vs 1837. We led at 3:00-4:00 (army 738 vs 452), then lost it on an attack into their base. 21 of 25 scouts died; from 4:53 every one went to (218,1812).

**First check of the simulator** (`sim_check` over rs122's 108 states, 30 s ahead):

| Converters run on | Metal error | Energy error | Energy bias |
|---|---|---|---|
| any stock | 81 | 901 | -774 |
| stock above 0.75 of the store | 78 | 249 | -93 |

- BAR's converter gadget runs converters only above the team's level. It is now read live from the team rules param `mmLevel` (`Game::team_param`).
- A lab still being built now produces in the model once it stands (the 0:40-1:00 errors).
- The log now shows the measured draw beside the model's (`now flows= use= pull=`).

**Scouts** no longer go down a road within a scout's sight of the point where an earlier one died, until we have seen more of them than when it fell (rs120-rs122: 7, 5 and 21 scouts lost that way).

**rs123** (2026-11-30): swing stop at 9:00. Metal income 8.5 vs 15.3, army 1005 vs 2409, killed 153 / lost 2035.
- **Simulator:** `level=0.750` read live (mmLevel). 30 s forecast error over 103 states: metal 73, energy 136 (bias +14).
- **Scouts:** 8 sent, 7 died (rs122: 25 and 21). The road test used the straight line, so scouts on the hooked middle road died near the earlier death points. It now uses the ground path's length.
- **Not a gap:**
  - The spectator read `enemy=3899` (a strength) as metal. The metal estimate was `budget=1377` against a real 1274 at 6:00.
  - check_game's extractor target (11.7 by 5:00) comes from all maps. Hooked has 6 spots, and the three Hooked replays show 7-14 metal income and a 300-1200 army at 9:00, which is about where we were. BARb's 15.3 comes from holding all four middle spots.
- **The gap:** Grunts killed five Construction Bots at the middle spots while the army stood on defend at our corner.
  - Intercepts saved only buildings.
  - The defend front was only extractors already standing.
  - Now builders are saved too, and the front includes the extractor sites our constructors are going to (rs124).

**rs124** (2026-11-30): LOSS at 15:11, our commander killed. No swing stop: we led until about 13:00 (rs123 was stopped at 9:00).
- **Economy:** metal income ahead from 4:00 to 14:00 (17.4 vs 8.3 at 9:00); extractors 4-5 from 8:00, BARb's 1 all game.
- **Army:** ahead from 2:00 to 13:00. From 4:00 to 8:00 BARb had 43 metal of army against our 456-1619, yet kills stayed at 258: the lead was not used.
- **Defend front (rs123 fix):** works. The army stood at the middle spots the constructors were going to, and no Construction Bot died there. Five died deep in BARb's half instead (x 430-624), to Thugs, Grunts and the commander.
- **Builder intercepts:** none happened (16 intercepts, all for the Bot Lab).
- **Scout roads:** 10 sent, 5 died, four on the same western road. Our own attacks raised `seen`, so the rule let the next scout through.
- **The loss, 8:46-10:30:** 28 units attacked BARb's base at (184,1512). We lost 1862 metal for 172 killed in 10:00-11:00.
  - `blind` shows BARb's commander corcom#12786 killing about 20 Pawns between 9:48 and 10:26, in full sight, while `here=` read about 200 against `ours=3944`.
  - `Defs::dps_n` left out manual-fire weapons, so the D-gun counted for nothing, and our own commander never fired its D-gun.
  - Fix (rs125): a commander's D-gun counts in its damage. Per shot it kills at most the target's health, and it fires no faster than its reload or than the energy income pays for (`WeaponDef_getCost`). Our commander fires it (`[ANV-DGUN]`) at the target whose blast takes the most enemy value net of our own units, when that beats the shot's energy at the converter rate.
- **Still open, from the spectator:**
  - BARb's towers (`defM` 375-455) do not appear in the attack's strength.
  - `[ANV-SAFE]` flee targets flip east and west every 15 frames; the commander died at about (900,750).
  - After 11:00 the enemy army is under-estimated (`unseen=0`), since their reclaim of our wrecks (37-46 metal/s) is missing from the model.

**rs125** (2026-11-30): swing stop at 6:00. Metal income 7.2 vs 9.2, army 129 vs 635, killed 884 / lost 1126.
- **D-gun:** no shot. Our commander never had an enemy in reach (0 damage dealt or taken), so the firing rule is untested, not shown wrong. BARb's commander killed one Pawn with its D-gun (4:11) and 8 units with its laser at (1096,632).
- **One extractor for 6 minutes** with 500-760 metal in store from 1:00 to 5:00. The commander's middle builds failed (a Tidal killed twice, an extractor never finished, a forward lab abandoned), and the first Construction Bot was sent to BARb's spot (1096,632), where their commander killed it.
- **`[ANV-SKIP]` all `loss=inf`:** the local guard reads larger than BARb's whole army (`gs=1355` vs `enemy=694`). One Grunt killed extractor (1984,640) and walked to our lab unopposed.
- **The enemy-army estimate is wrong both ways:** `budget=` read 0 and 84 at 3:00 and 5:00 against a real 172 and 592 (rs125), and several times too high at 4:00-8:00 in rs124 (the live page's "estimate vs truth" chart).
- **Tooling:** the README now documents the simulator (`docs/simulator.gif`, `sim_check --paths`, `tools/make_sim_gif.py`) and our own games from the deep capture with our sight (`make_replay_gif.py --id ours-<run>`, `docs/our_game.gif`); the live-page GIF is re-recorded from rs124. Open: check_game's "what we knew" table printed empty, and `game_view timeline` printed nothing with its default tags.

### rs126: the commander in the army (2026-11-30)
- rs126 (Hooked, Armada vs Cortex): swing stop at 3:00. Nothing was built: 0 extractors, income 2.0 against BARb's 7.2.
- Cause: removing `eco_value` also removed the builder branch of `on_finished`. The commander, mobile and armed, then fell
  through to `army.join`. The builders' step and the safety check skip army members, so it never got a job
  (`[ANV-TIME] builders=0`, 0 `[ANV-PICK]`). Fix: armed builders don't join the army (`mod.rs` on_finished).
- The new enemy estimate, seen across this short game (spectator, docs/spectator/rs126.md):
  - Before the first sighting it assumes a full lab pace from 0:00 (313 at 1:00, truth 0).
  - One Rover seen at 2:07 dropped the observed rate from 13.9 to 0.23/s, and `budget` from 313 to 31 against a truth of 386-506.
  - What we have seen is a floor on what they made, not their pace. To judge over a full game in rs127 before any change.

### rs127: the opener loses the middle (2026-11-30)
- rs127 (Hooked, Armada vs Cortex): swing stop at 7:00. Metal income 9.2 vs 13.2, army 54 vs 809. We killed 258 and lost 1263.
  The rs126 fix holds: extractor at 0:12, lab at 1:11.
- **Extractors 1 all game, BARb's 2/3/4 at 3/5/7 minutes** (harness tech lines). BARb's constructors went 4 -> 11.
  - The commander's first picks valued the middle spot at `mex:armmex@1976,1272 v=1047 t=59 ... gm=2.0 kept=609/663`, against
    the lab at 3251. It walks 59 s from the corner start, and the value counts only our income: the income the
    enemy takes there if we leave the spot free is in no term. BARb took 3 middle spots.
  - No Tidal Generator was ever an energy candidate in the first picks (only Solars, 7 by 3:00). From 2:23 to 5:02 the
    commander stood on a Tidal at (1560,1032) it never reached (`won=0.03 frame_risk=1011`).
  - Winners on Hooked (f644ae6a, f2b2c46a, 1415ee6a) start at the inner box edge. They take a middle spot at 14-57 s and
    build Tidals at 28-80 s.
- The army went in one unit at a time (`n=1` in 191 of 268 `[ANV-ARMY]` lines). BARb's commander alone killed 12 of ours,
  5:21-7:03. Every intercept read `[ANV-SKIP] loss=inf` (304 lines).
- Their income estimate stayed at 7.2 (truth 9.2-13.2), so `budget` ran at 0.3-0.57x their army after the first sighting.
- Next, designed as one: the start, the commander's first jobs (contested spots valued for the income they deny the
  enemy, Tidals) and the lab position. Then `loss=inf` and the one-at-a-time army.

### rs128-rs132: the start chosen like a player, towers known by their shots (2026-11-30)
- rs130, rs131 (Hooked, Armada vs Cortex): the start still went to the corner. `their_time` measured the enemy from the
  nearest point of their box in a straight line, which can lie behind a cliff (rs130), then from every point of their box
  at once, which put their commander first on every spot (rs131: our own corner at 1:21, `v=-335`). Fixed as a player
  reasons: they start where their box is best against ours, and we answer that start (`start.rs`, `Them`, walk time over
  a grid of their box).
- rs132: `[ANV-START] best=(2530,1378) v=-71` at the pocket mouth (corner -95), enemy read at (72,1958) against a true
  (48,1880). Swing stop at 18:00, after leading on income 3:00-12:00 (up to 17.2 vs 7.2) and on army (993 vs 140 at 8:00).
  - The opener built three Tidals (0:34, 0:45, 0:54) before the first extractor (1:29); energy wasted at 140-213/s in
    minutes 1-5 with metal stalled. Each Tidal was valued against the Bot Lab's full energy draw (`v=12399
    [lab_e=129.4 short_lab=129.4]`), which 2 metal/s can never feed. Fixed: the lab's energy counts only at the share of
    its metal draw that income and stock cover (`econ.rs`, `fed=`).
  - The game turned at 11:50: 21 units attacked (355,1536) valued `taken=1795 loss=1130 keep=0.54`, fell to 13 in 11 s,
    2203 metal lost for 461. `game_view blind`: a Twin Guard and a Guardian, at 0% sight, killed ~14 Pawns there and at
    9:34. Fixed: a hit from an unseen shooter names its weapon; when only buildings carry it, a ghost tower is kept in
    the cells within its reach of every hit, less the ground looked at since, and the attack counts it (`[ANV-HEARD]`,
    SCRIPT_SIGHT.md).
  - Also open: 5 extractors at most, 2-5 constructors (winners at 5:00: 11.7 and 8.5); the army defended while stronger
    in minutes 3-7, 11, 15; the target switched every 30 frames under fire.

## 2026-12-01: the decision replay, the raid model and its check (rs167 -> rs168)

- **Decision replay** (`core-rs/examples/decide.rs`, the tape in `src/tape.rs`): rs167 replays line for line
  (`--check`, 1250/1250), so a change's decisions are seen offline before a game.
- **Lab value over time** (`sim::Out::stood`, unit test `a_lab_s_units_count_for_the_share_of_the_run_they_stand`):
  a lab's output counts for the share of the horizon it stands. It acts, but rs167's 0:49 choice stays radar
  (got 8316 against lab-first 7473). The sim shows lab-first starving energy (4.6 e/s), as the winners' Tidal-first
  openings avoid.
- **Raid model** (`econ.rs raid_by`, `their_first`): the enemy ground fighters that can stand at a spot within t s.
  Every extractor's hold and retake read it.
  - The known ones walk from where they were last seen.
  - Their commander walks from its start while unseen.
  - Unseen production runs on the game clock, at the fighter metal they have shown, as the kinds seen.
  - Logged as `[ANV-RAID]` every 30 s.
- **Feedback**: `tools/raid_check.py` sets each forecast against the deep capture. On rs167 the first version was off
  by +2500-3600 metal, because it priced their commander as a raid. The current version, against all they had, is off
  by -81 / -5 / -2 / +1 metal at +0 / 30 / 60 / 120 s. Their commander is over-forecast (8 forecast, not there).
  Effect: `won` fell from 1.00 (our commander alone retakes everything) to 0.23-0.55, and the order search now
  orders the first lab at 0:53 (f=1592; rs167 built it at 3:10).
- Widget fix: the analyzer logs `START` at frame 1; starts chosen in game were (0,0) in every capture.

### 2026-12-01: the raid forecast before any enemy is seen (rs169 -> rs170)

- The raid model is one function now. `raid_first` and `raid_then` (econ.rs) feed every reader: builder picks, a builder's own hold, towers, raid paths, the constructor's value and the frame valuation. `raid_mix` is gone.
- Offline, on rs169's tape, the unified model made the lab pick a Pawn over a Construction Bot at 1:16 (`armck=-0.438`) and the commander build Sentries at 1:10. The reason was that before any enemy was seen it forecast 119-221 metal of raiders at the middle at 1:00-1:30, against 0-26 in truth (rs168 raid_check). There were three causes, each fixed:
  - Production before sight was priced at the lab's full rate. It is now only what they have shown: their first fighter, then the rate seen and killed since.
  - Their first fighter's clock counted build time only (0:24). It now also charges the lab's energy beyond the starting energy at the commander's make rate. BARb's lab stood at 1:04-1:20 and its first fighter at 1:20-1:28 (deep capture of rs167-rs169).
  - A never-seen commander walked from its start since 0:00. It now builds at home until seen. raid_check at +0 on rs168: "forecast not there" went from 17 to 5.
- The rs169 replay now values the Construction Bot at 1:16 as the live game did (`armck=2.758`), and no Sentries go up at 1:10.
- raid_check, mean metal error against everything they had: rs167 −102/−49/−76/−158 and rs168 −259/−96/−83/−68 (+0/+30/+60/+120 s).
- Still open:
  - the Flea is still made first (the spectator found a scout look-time of FLT_MAX);
  - their commander is forecast but not there 15-18 times at +30 s and later.
- #137 (owner): scorched earth. Self-destruct a doomed unit so it leaves no wreck.

### 2026-12-01: rs171, the lab gap closed and the extractor gap left (rs171 -> rs172)

rs171 (Hooked, Armada vs Cortex): swing stop at 10:00, metal income 8.0 against 13.2, army 801 against 1286. The fights
were even (kill share 0.52). The economy lost it: 1 extractor all game against BARb's 3-4.

- **Mirror clock** (`their_first`): their first fighter is now expected no sooner than our own best order puts our lab
  up, plus one unit (`plan_lab`). `ready=80` at 0:00; BARb's first Grunt was done at 1:22. The lab came at 1:09 with no
  Sentry before it (rs170: four Sentries, lab at 4:05). The plan's lab time now sums the walks job to job (it summed
  each job's walk from the commander's current position).
- **Commander walked to the corner.** The corner extractor (2976,32, 5.2 metal/s) read 16067 against the lab's 3967 at
  0:00. The commander walked 40 s to it, and the lab went up in the corner, 1154 from home. The winner on this map
  (1415ee6a, 54.6 skill) took the middle extractor at 0:20, put up its lab forward at 1:10, and took the corner by
  constructor at 2:54.
  - Fix: the commander's extractor value counts only the income it brings forward of the first constructor that could
    take the spot (`other_builder_at`). The extractor's cost cancels in that comparison.
  - The rs171 replay at f=0: Solar > lab@2384,1408 > Solar > middle extractor; the corner is left to a constructor.
- **Commander left a lone Grunt at 1:42** (`t_kill=53.3 taken=3946`, hp 3700): the walk to the Grunt, still 50 s off on
  radar, was charged as time under fire. Now the walk counts only inside the attacker's reach (`hold ... t_kill=0.7`
  in the replay).
- **The raid's kinds keep those we killed** (`killed_kinds`). The forecast went back to Rascals once the Grunt that
  showed their Bot Lab died.
- Still open:
  - The lab's first unit is a Flea (`armck=-1.008` at 1:09).
  - The first Construction Bot chose a Beamer in the corner over the middle extractor (`held=0.00 raid=1.0`).
  - A second lab at home was started 7 times and killed unfinished.

### rs172 (2026-12-01): swing stop at 3:00, the lab at 2:12
- Commander: Solar, middle extractor, Solar, converter, then three Tidals 1000 out. The lab started at 1:55 and was done
  at 2:12. Grunts raided home meanwhile, 2:05-2:13: extractor, Solars and converter lost (spectator, docs/spectator/rs172.md).
- Cause, found in `decide` on the rs172 tape: the plan simulator put a lab-first plan below the others
  (`lab@2384,1408:got=6188` against `mex:6412`). It counted the lab's constructors as metal lost, and the extractors
  they would take as worth nothing.
  - sim.rs: a constructor's metal now stands like a fighter's.
  - econ.rs: a new `x=` term counts the lab's constructors taking the open spots, nearest first.
  - That term read 0 at first: the plan's constructor was the cheapest builder per build power, a Lazarus, which builds
    no extractor. It is now one that can build an extractor (Construction Bot).
  - After the fix, lab-first leads or ties at 0:00-1:04 (`lab:24698 x=15276`).
- The commander's extractor value counts the constructor time it saves for the spots left (`saved*rest*held`):
  `kept=24/1580` became a value of 584 at 0:00.
- Radar blips are read by their speed (owner's hint): SCRIPT_SIGHT.md. On the rs172 tape both raiding Grunts read as
  corak at speed 81 while still blips.
- Tools:
  - `replay_view.py` runs under `python -I`.
  - `unit` explains that playback renumbers units (live id 13936 is armcom#1 in the capture).
  - `[ANV-HEARD]` names a carrier-less weapon a death blast.
- Still open:
  - The mirror clock `ready=33` is too early. BARb's lab started at 0:37 and its first Grunt was out at about 1:30.
  - A second lab at 2:16 drained metal.
  - Their income was read as 13.2 against a true 7.2.

### rs173 (2026-12-01): swing stop at 9:00, no extractor all game
- The lab was done at 0:35 (rs172: 1:55) and made three Construction Bots. No extractor was finished in 9 minutes:
  metal income was 2.0, from the commander alone.
  - Cause: Construction Bots #7086 and #11460 ping-ponged between `[ANV-SAFE] leave` and a new job pick every 15 frames.
  - The leave was triggered by a Grunt blip, #18578, 950-1500 away and read by its speed.
- Fix: `Econ::threat`. An enemy counts only if its path, at its measured velocity, brings our builder into its reach
  before the builder can reach cover. The same test keeps a builder that left out of the job pool.
  - `decide` on rs173 to 6:00: 15 leaves, each one steady toward home.
- The micro fields were fixed zeros and are now measured (`unit_last_shot`, SCRIPT_SIGHT.md).
- The D-Gun now counts a unit's body radius: on rs173 it killed our own Construction Bot #11460 with `ours=-0`.

### rs174 (2026-12-01): swing stop at 4:00, the Bot Lab killed by one Grunt
- The commander's lab order at home, (2384,1408) at 0:17, never held. The lab came at 1:55, 870 forward at (1776,848).
  At 3:55 a single Grunt (#30170) killed it in 32 s; the commander stood 790 away at home (docs/spectator/rs174.md).
- Three causes, found in `decide` on the rs174 tape:
  - **Army skip, over-long guard window.** `[ANV-SKIP] ... loss=inf gs=1815 t_kill=59` weighed the guard over the whole
    kill time. It now weighs it over the time to arrive plus the fight, killed unit by unit (`t_u + t_fight`).
  - **Intercept at the commander, not the lab.** `intercept (2365,1375)` was the commander's place. The commander's
    loss there is now priced by the square law against what can reach it. The intercept moves to the buildings near
    the Grunt ((1584,810), (1708,749)). It still skips: one Pawn against the Grunt and the uniform-disc share of their
    commander.
  - **No player decision to send the commander.** New `Econ::rescue_target` (`[ANV-RESCUE]`). An armed builder that is
    not itself threatened goes to a building of ours under fire when three things hold:
    - it gets there before the attackers kill the building (`t_go < t_b`);
    - it beats the attackers, killed one at a time (`taken < hp`);
    - the building's value, plus the rebuild time at its job rate, beats the time away plus the hp spent.
  - The rescue keeps the raiders it came for until they are killed or seen gone. An idle event keeps the rescue and
    sends it again at the next look.
  - `decide` on rs174: the rescue holds from f=6120 to f=6555. The commander would have arrived around f=6510, with the
    lab still at about 14 s of life.
  - Other rescues on the tape: a Tidal at 1:57 (worth 1930 against cost 1703) and the lab at 2:33 and 2:43.
- Also: the SAFE names give `dps` per foe, and the expand term counts the order's own extractor spots.

### rs175 (2026-12-01): swing stop at 6:00, the rescue acted but under a fight order
- Metal income 7.2 against 13.2. Army 0 against 379. Behind the winners on extractors, constructors, energy and army
  in minutes 1-6. Army 0 against 102 already at minute 2.
- `[ANV-RESCUE]` acted: 117 lines in six groups. The Bot Lab at (1984,1376) was under two Grunts (#5561, #30233) from
  f=4830, with the commander 515 away (`t_go=5.9 t_b=38.6`).
- The commander did not get there. Under FIGHT a builder repairs on its way: the capture shows `building_u=35` at most
  looks, and the commander moved from (2501,1450) to (2391,1454) in 26 s (f=4800-5580).
- Fix: an ATTACK order on the first raider in the kill order while it is in sight or radar, else a MOVE to the
  building. The log names the order (`attack #id` / `move`).

### rs176 (2026-12-01): swing stop at 5:00, the lab put off for four minutes
- Metal income 4.0 against 7.2. Army 0 against 626.
- The commander built a Solar, a converter, one extractor, three Tidals and two floating converters. Then a Hovercraft
  Plant at 1:57, killed unfinished. The Bot Lab came at 4:27.
- The rescue sent ATTACK orders twice: a Rascal on an extractor at 2:16, and a Gator on the lab at 5:11.
- Two causes, found in the log:
  - **A slow order refused for good.** The lab order at f=510 read as "never held" at 15 frames and was dropped into
    `refused`. It arrived late at 30 frames, but the Bot Lab at that site was never offered again (`armvp`, `armhp`
    after). An order that arrives late now lifts its refusal.
  - **A plan never carried out.** The lab led every best order (v=7018-8473), but each pick the simulator put one more
    cheap job first, the plans within 1-3%. The builder now takes the job its last plan put next while that job is
    still offered (`[ANV-ORDER] ... next as planned`). `decide` on rs176: the lab is picked at 0:28.

### rs177 / rs178 (2026-12-01): the first factory at 0:41, the army still short
- **rs177:** swing stop at 9:00 (rs176: 5:00).
  - The plan commitment worked: a Vehicle Plant at 0:41-1:00, 150 from the start.
  - At 4:00 we led on metal income (11.2 against 7.2). By 9:00 we were behind: 7.2 against 11.2, army 106 against 1393
    (BARb: 28 Grunts, 7 Thuds).
  - Gaps:
    - towers at the corner extractor, about 700 metal;
    - near extractors lost to single Grunts and never retaken;
    - the commander left Thuds 44 times at 98-100% hp (`t_die=16.7 t_kill=12.7`) while both factories fell.
- **rs178:** swing stop at 6:00.
  - The Bot Lab order arrived at 36 frames, after the watch had dropped it at 27.
  - The extractor picked in its place replaced it in the engine. The lab frame was left at 0:19, and a plant came at 0:42.
- **Fixes:**
  - A late order is **taken back**: the builder resumes it, and the job picked meanwhile becomes the plan's next.
  - **Kiting** is read from the foe: a faster foe that outranges the commander kites only if it moves away, and isn't
    firing on a building of ours. On the rs177 tape at 8:22-9:00: 17 fight, 15 leave (every leave a losing fight), where
    it was 32 leave.
  - **Rescue:** a raider faster than the commander is not chased; it moves to the building instead (rs176: a 70 s Rover
    chase). A rescue that ends because the commander is threatened ends with a STOP.

### rs179 (swing stop 4:00; metal 2.7 vs 13.2, army 0 vs 473)
- `taken back` acted (f=540, Bot Lab 0:19-0:35), but no extractor stood before 4:00. Cause: the energy price.
  At f=1095 `pE=15.078` (the lab's draw short of energy), and the first extractor's upkeep was charged at that price over its
  whole 132 s: `mex:armmex@1976,1272 v=-5622`. The commander built a Tidal instead, and the first extractor came at 1:32.
  Fix: `energy_flow` prices a lasting draw at most at the cost of building a producer for it (the builder's cheapest
  energy per E/s). decide on the rs179 tape: f=1095 `v=360`.
- The commander held 23 times at (2453,1338) with `t_kill=0.7` while a Grunt killed the Bot Lab frame from beyond its
  reach. Fixes:
  - `hold` now applies only with the foe in reach, or a faster one moving off. On the tape it fights at f=5250.
  - The rescue now covers frames, by their built share.
- Spectator: docs/spectator/rs179.md.

### rs180 (swing stop 11:00; metal 8.9 vs 19.2, army 584 vs 1826)
- Income was level to 9:00 (ours 9.2, BARb 7.2-8.6). The metal went into frames that never stood:
  - 6 of 9 extractors and 3 of 3 Twilights were never finished;
  - 14 Pawns were never finished;
  - 42 of 48 Pawns died, mostly to Incisors plus one Leveler (#17469 killed about 25 units).
- **Spots rebuilt into the same raid.** (1984,640) was begun 5 times from 1:49 to 6:53, and each frame was lost after
  10-64 s; (1104,640) 3 times. Each pick read `kept=263/369 held=0.00 won=0.92`, because the raid model counts one raid
  and then the army winning the spot back. Fix: `spot_kept` measures the spot's own life (the time since we first began
  one there over the deaths there, an exponential mean like the constructors' life) and caps `kept` at L(1-e^(-left/L)).
  On the rs180 tape the spot reads `kept=53/279` after the first loss and is no longer picked (`v<0`).
- **Anemone against land.** A torpedo tower was valued at `worth=3532` against Incisors (rs177). Fix: `Def::in_water`
  (floater, hover, or a minimum water depth) and `hits_where`: a TorpedoLauncher counts only on targets in water.
  On the tape armdl is no longer chosen.
- **Group spacing was a distance read as an area.** `splash` sets spacing against a footprint area, so Pawns 144 apart
  read as packed for a Leveler. It is now squared at `group_spacing`.
- Open from the spectator:
  - the commander's SAFE fight is overwritten by build orders (f=4335-4421);
  - the commander chased an Incisor 1100 from home;
  - the rescue flaps between two labs;
  - Wolverines are seen only on radar and nothing goes after them;
  - the attack on the commander ignores interceptors on its path (7 Pawns lost 484 metal against 120).
- Spectator: docs/spectator/rs180.md.

### rs181 (swing stop 12:00; metal 7.2 vs 11.2, army 867 vs 1677, kill share 0.53)
- Torpedo fix acted: no Anemone was built. Spacing now reads as real distance (15-35 for groups of 9-16).
- **The spot life moved `kept`, not the picks.** `kept` fell from about 1000 to 100-250 after the first losses, but
  `v` stayed positive: `mex@1976,1272 v=505 kept=247/890` for a frame begun at 9:25 and killed at 9:29. 10 of 11
  extractor frames were lost (8 unfinished) and 3 constructors died. An extractor pays back in about 25 s, so a short
  standing time still pays. What it misses is that the frame must outlive its build, and that the builder meets the
  next raid. Fix: `spot_odds` scales the standing time by e^(-tb/L) and takes the builder's risk as at least 1-e^(-tb/L)
  (`met=` in the note), at both extractor valuations.
- **The commander's SAFE fight was overwritten by build picks** (rs180 f=4320-4421: SAFE `fight` at 4320 and 4350
  against Incisor #16061, build picks at 4335 and 4365). The threat test reads the raider's velocity line, so a weaving
  raider reads as a threat on one tick and none on the next. Fix: a fight is a job (`Job::Fight`, `Brain::engaged`)
  until each foe it took on is gone or farther off than when the fight began, then `fight over`. On the rs180 tape it
  holds from f=4320 and ends at f=4425 when the Incisor leaves.
- Open:
  - only one factory all game, and the Vehicle Plant was abandoned at 3:34;
  - the commander's far jobs (six Tidals 1030 out, none finished);
  - the commander's extractor picks read `kept=0`;
  - a Rocketeer killed one of our own Pawns.
- Spectator: docs/spectator/rs181.md.

### rs182 (20:00 timeout, no swing; metal 13.2 vs 7.2, buildings 3888 vs 2328, army 1210 vs 1750, killed 6004 vs 4775)
- This is the first game in this run not outplayed: metal income led BARb's from minute 4. It was not a win, so the
  streak stays at 0.
- **Fight commitment acted.** The commander had 30 fights: 23 ended with `fight over`, 5 with leave and 2 with hold.
  Only one build pick landed inside a fight. Constructors lost: 2 (rs181: 4).
- **`met` moved the risk, but not where it counts.** The risk is `at_stake × (1-held) × max(exposure, met)`: at
  held≈1 `met` is multiplied away (`1096,632 held=0.99 met=0.15 risk=1`). (1984,640) was tried 7 times, lost 7.
- **BARb's commander was priced without its D-Gun.** `Def::dgun` holds the D-Gun apart for our manual fire, and the
  loader `continue`s past it, so `dps_n`'s D-Gun branch (rs124) never ran. BARb's commander killed 17 Pawns in the
  attacks on it at 8:54-10:54, with one-shot hits of 6000-108000 in the capture, while the attacks read
  `keep=0.33-0.75`. Fix: `dps_n` chains `dgun` for commanders. ANV-DEF now prints it
  (`corcom_disintegrator:DGun:r262:t0.90:a18:manual:e500`).
- Open:
  - The D-Gun's rate counts the energy income alone, not the store a commander fires from at the fight's start.
  - It counts one target a shot, not the line it passes through (4-5 Pawns hit within 539 s).
  - Graverobbers resurrected 10 of our Pawns; wrecks and resurrection are blind (SCRIPT_SIGHT).
  - Extractors stuck at 3 from 7:00, and the Advanced Bot Lab took 7:20 to build.
- Spectator: docs/spectator/rs182.md.

### rs183 (swing at 3:00; metal 4.0 vs 7.2, energy 58 vs 140, army 54 vs 240)

The D-Gun change (dps_n) went untested: no attack came. What lost the opening:
- **Builders left frames for a raider still far off.** `f=4275 armck #412 leave ... t_die=8.1 ... [corgator#1804:94@981]`; three
  Construction Bots left extractor frames 82-91% built for one Gator 981-1523 away, none went back, one extractor at 3:00 (the
  winners' 5.9). `t_die = hp/dps_in` took a raider on its way as firing now. Fix (econ.rs `safety`): a coming foe adds its dps only
  if it gets there before the frame the builder stands at is done (what is left of its build time at the builder's power).
  decide on rs183: the leaves at f=4185 and f=4275 are gone.
- **The pick took the commander out of a fight.** `fight` on a Gator at 387 at f=5175, `energy:armtide@1560,1032` picked at
  f=5190 (the engine's idle at the fight spot cleared the job). Fix: a unit in `engaged` is not idle for the pick.
- **Energy empty 1:10-2:40.** Order at f=0: Solar, lab, extractor, Tidal (w=25). sim_check agrees with the game (e_sim 0 from
  0:40), so the model saw the stall and the plan still chose it, by 1.5% (`got=32970` against the Tidal-first 32468). The plan
  values the lab's output over a 1600 s horizon and not the army it needs by the first raid (2:20 here). Open.
- **The lab made three constructors before a Pawn (1:51)**, `raid=0` until contact. Same open item.
- Tool: decide answered a site query the game never made with (0,0) (`lab@0,0 w=73`); tools/gen_tape.py now answers a missed
  position query with the position asked (still listed as a miss).
- Spectator: docs/spectator/rs183.md.

### rs184 (swing at 6:00; metal 2.0 vs 9.2, army 0 vs 340, buildings 445 vs 1630)
- Build: D-Gun in dps_n, extractor `met` risk, a frame finishing before the raider arrives is not left (rs183), no job
  pick for a unit still engaged.
- The Bot Lab made four Construction Bots and no fighter; one Gator (#7997) killed it at 3:10 and three lab frames
  placed beside it after. First Pawn at 5:46. Their commander raided our west 2:45-4:54, read at their start (unseen).
- Our D-Gun killed our own Construction Bot (`[ANV-DGUN] f=8325 at corcv ... ours=138`): the path term counted it and the
  gain still won.
- Cause of the empty army: `raid_value` counted only raiders already seen on our side, so before contact a fighter was
  worth its force value alone (f=1830: `armck=9.5`, `armpw=2.2`, `raid=0`).
- Change (rs185 build): `raid_value` weighs the first raid that can stand at home (raid_first, the same forecast the
  builders read spot risk by) while none is seen. decide on rs184: Pawns at f=1800, 1830, 3300, 3330 instead of
  Construction Bots (`raid=3112..3904`). `[ANV-SAFE]` now logs `fin=` (the frame's seconds left).
- Spectator: docs/spectator/rs184.md.

### rs185 (20:00, points win, no swing; army 2401 vs 2238, buildings 4575 vs 2547, metal 13.2 vs 7.2, killed 4357 vs 3682)
- Not a kill: the streak stays at 0 (as rs182).
- **Forecast-raid fighters acted.** First fighter pick at 0:59 (`raid=3112`) before any enemy was seen (1:30); Pawns at
  1:15 and 1:53, the Bot Lab survived the game, the first Grunt raid was held 1:40-2:21. Constructors unchanged.
- The Hooked yardstick, like for like (runs/replays.db, the three Hooked 1v1 winners 1415ee6a, f2b2c46a, f644ae6a): they
  held 1-3 extractors and 4-12 metal, as we did; the extractor gap vs_winners ranks first comes from other maps. What
  differs is the army (540 at 2:00, 364 at 2:00, 270-1052 at 4-6:00; ours 108 at 3:00, 204 at 4:00) and towers: one to
  three Sentries by 4:00, ours 37 Light Laser Towers (3145 metal) with metal stalled from 3:00 to the end.
- Causes in the tower value: (1) its gain measured the raid against the tower alone with it and against all that stood
  there without (`have=2683 with=3033` vs `bare=4210 en=2588`, v=10986); (2) no alternative for its metal.
- Change (rs186 build): the raid with the tower is measured against the tower and all that stood there (`enw=`); the tower
  must beat the lab's best fighter of the same metal (the part the store can't pay), on the tower's own clock (`alt=`,
  with `n`, `out`, `by`). decide on rs185 to 12:00: Light Laser Tower top pick 32 of 202 picks against 53 of 132 in the game.
- `fin=` showed 4 of 22 leaves where the frame would finish before the builder could die (t_die leaves out the foe's walk).
- Spectator: docs/spectator/rs185.md.

### rs186 (swing at 5:00; metal 4.0 vs 9.2, army 162 vs 360, buildings 1037 vs 2870)
- The commander built nothing from 1:18 to 4:34 (deep capture, `game_view.py capture rs186`): Tidal ordered at f=2430
  at (1560,1032), the site of the Hooked winner f2b2c46a's Tidal at 0:34, then `fight` at f=3105 toward a Rascal 996
  off (it was firing on a building, so `on_ours` sent the commander at it, three times slower than it), then Gators,
  rescue moves and stops. No Tidal on Hooked in rs184-186.
- The Bot Lab made Construction Bots at f=2655 and f=4740 (`raid=44`, `raid=96`): once a Rascal was seen, the raid was
  priced at what was seen alone and the forecast was dropped. Lost to Gators at 4:00 with the army 506 against 885.
- Tower notes read `by=32212254720`: `t_kill` was unbounded against a raid that has no dps on the tower.
- Changes (rs187 build), each checked with decide on rs186:
  - Safety holds when the nearest foe is coming on or moving faster than the commander now (`coming`, `outpaces`). A
    foe firing on our buildings is not coming. f=3105 now `hold`; at f=3990 a Gator standing at a Solar is still fought.
  - `raid_value` takes each kind as the larger of the seen and the forecast count (`raid_home`).
  - The tower's `t_kill` is capped at the horizon.
- Not changed: the army's flip from defend to a raid with `v=0.1 worth=3` at f=5640. That is a 7 s look at a near enemy
  spot (`base_loss` is 0 because 2t < meet). It costs little.
- Spectator: docs/spectator/rs186.md.

### rs187 (swing at 8:00, game over 8:24; Armada vs Cortex, Hooked 1.1.1)
- The Tidal came at 1:54, our first on Hooked (the winners: f2b2c46a 0:34, 1415ee6a 0:53). At 0:55 the commander went to
  a Solar first (`next as planned`).
- Our D-Gun killed our only Bot Lab at 2:23 (f=4308/4309: the lab stood 87 off the commander and took 4954 from the shot).
  We had no lab from 2:23 to 5:18 while metal banked 650-970. Fix: the shot is withheld while one of our buildings stands
  within its reach. Buildings count by their footprint, not their unit radius, and anything within the muzzle radius of
  the commander counts too. decide on rs187: the f=4290 shot is withheld, and the 5:33 shots on our own buildings are gone.
- One Gator burnt two Solars, an Energy Converter and an extractor from 2:59 to 3:51. Meanwhile the army changed its
  front 17 times in 33 s. Causes:
  1. Each front's guard test was timed from where the army stood, so every step changed which fronts passed. It is now
     timed from home.
  2. The claim on (1096,1272) by constructor 7562 came and went with each of its safety leaves from the Gator, because a
     claim was its Build job. The extractor it walks away from now stays its claim (`leave_claim`) until it gets its next
     job.
  decide on rs187 f=5850-6150: one target, (1096,1272), until the guard there rose to 451 against our 337. The defend
  line now logs every candidate front with its guard (`[front ours=.. x,z:guard ..]`).
- Their commander walked into our base from 6:13 to 7:31 and killed the Tidals and the rebuilt lab. Our 3-Pawn attack had
  died to Levelers.
- The lab-type pricing that the spectator suggested is in (`their_options`). Once a lab of theirs has been seen, the
  unseen mix, the raider speed (`meet`), their answer and their lab output read what that lab makes, and no longer all of
  their tier 1. It did not act in rs187: the new scout `end` line shows the 2:01 look saw only a `corllt`, not the
  Vehicle Plant (the spectator's "lab seen at 2:01" was wrong). Not yet fixed: no scout looked after 2:01, and the enemy
  army read 2.7x the truth at 8:00 (dead units still counted).
- Spectator: docs/spectator/rs187.md.

### rs188 (Hooked, Armada vs Cortex): swing at 13:00, metal 8.4 vs 14.5, army 139 vs 1635
- D-Gun self-damage fixed (spectator: none). The Bot Lab was lost at f=7860-8227 to 2 Gators while 4 Pawns (675 vs a guard
  of 571) stood 8 s off: every intercept was skipped `n=1 of 4 loss=inf t_kill=7`, because units were counted only up to
  the first building's fall. The intercept now runs over the time the whole save is lost in (first building, then the
  rest at the raider's rate). On rs188 decide: the Pawns go to the lab (`intercept (1984,1280) n=4`), POST 49 -> 79, SKIP 344 -> 266.
- The enemy was over-counted 3.7-4.5x at 8-11 min: radar blips were matched by speed to the fastest def at or above it,
  constructors left out, so Construction Vehicles (51) read as Lashers (52). With constructors in, the shown army vs truth
  is 240/460, 375/235, 640/355, 1065/810 at 7/9/10/11 min (it was 690, 995, 1260, 1840). Attack decisions at 8-11 min: 8 -> 70.
- New: `[ANV-FOES]` each minute (every enemy we hold, where and when seen, L/R); `their_options()` (seen labs' options
  before the faction's T1 list) for the mix, the cap, raids and the shooter; `leave_claim` keeps a claim a builder fled
  from on the front; ANV-DEF logs constructors with their speed.
- Still open: the scout's name list reads `e.building` (under construction) as labs; the commander's Tidal (ordered 1:20)
  was abandoned for a rescue against a Rover at 1:48 and not resumed; energy stalled from 2:00 to 4:00.

### rs189 (Hooked, Armada vs Cortex): swing at 17:00, metal 8.2 vs 13.2, army 1838 vs 3750
- Longest game of the streak so far. No Bot Lab lost (the intercept counting the whole save acted). The enemy army we
  show is 0.8-1.2x the truth from 7:00 on (rs188: 3.7-4.5x); 207 attack decisions.
- The commander stood at (2205,1728) from 6:23 to 12:20 with an LLT order at (2176,1488), a cliff of 100 below it,
  pressing north at ~15 with z unchanged; nothing built 5:01-12:27. No rule checked that a walk gets closer. New:
  `[ANV-STUCK]` - a builder still moving, no closer along the engine path than its best for the time walking the rest
  from there takes (+ the order delay), is blocked: its job goes and the site is out of reach for its move type
  (`travel_secs` infinite, the pick dropped). Checked on the rs189 capture (the rule over real positions, velocities
  and queues): the commander caught at 6:40 instead of 12:20; the two other low-ground sites (2424,1544) and
  (2224,1344) caught too. decide can't check it (no builder velocity on the tape).
- Still open (spectator, docs/spectator/rs189.md): Pawns fed into Thuds and two LLTs (Thuds killed 30 for 1); the
  attack weighs army against army, not range or towers on the way; Necros resurrected 10 of our Pawns; 1 extractor at
  1:00 against the winners' 2.6, 4 constructors at 16:00 against 33.

### rs190 (Hooked, Armada vs Cortex): LOSS at 13:17, commander killed at 13:11
- Traded about even (3559 killed, 3391 lost); no swing before the end. No `[ANV-STUCK]` all game, and the capture
  agrees: no builder was blocked by pathing (spectator, docs/spectator/rs190.md).
- The commander fought two Brutes from 1648 hp to 0 on `t_kill=1.6-4.0`; it dealt 2505 and killed neither. Two wrong
  inputs, both found from the capture:
  - **The D-gun priced from the whole income.** `dps_n` paid the shot from `e_inc` (141-171/s) while the store stood at
    1-15 of 1600 (a shot costs 500): it never fired. Ours are now paid from `e_ours` = income less the measured use, plus
    the store over one reload (BARb's still from the income: their spending is not seen).
  - **The underwater laser counted on land.** armcom_armcomsealaser (200/s, fires submerged) was added to armcomlaser
    (187.5/s): `dps=392`. The capture: 3 shots of it all game against 54 of the laser, every hit on the Brutes from the
    laser. New fact `WeaponDef_isFireSubmersed` (`:sub` in `[ANV-DEF]`): beside a weapon that doesn't fire submerged, it
    counts only against targets in water (unit test `underwater_gun_only_in_water`).
  - decide on the rs190 tape: `e_free=0-2 dps=388-395` (the laser fix needs a new tape: the old one answers the new
    question `false`). With one laser, the fight at f=22605 (two Brutes, `t_die=6.6`) reads `t_kill` about 13: leave.
- The commander's death explosion destroyed both Bot Labs; the final hit came from our own Pawn.
- Still open: 2 extractors (winners 5.9 at 3:00), frames begun and left in the metal stall (15 frames, (1984,640) four
  times); idleInRange 256/280 at 10:00 (the counter also counts radar blips; FIGHT is re-issued every 30-60 frames);
  Levelers on packed Pawns; the unit mix unchanged against all-vehicle Cortex.

### rs191 (Hooked, Armada vs Cortex): swing stop at 13:00 (metal 9.2 vs 12.6, army 1349 vs 2130)
- Led to 8:00 (killed/lost 990/358), then gave it away in an even fight at 8:08-8:44; a Necro raised 9 of our Pawns and a
  Hammer for Cortex (docs/spectator/rs191.md). The commander was never in a fight (no Brutes), so the fight fix was not
  exercised; `:sub` showed on the sea laser.
- **Posts re-picked every tick moved the front.** f=14430-14790: the posts on #8903 (at the Solar (1560,1032)) and #17289
  (at a Construction Bot) came and went tick by tick, 5-8 members in and out of the body; the body's strength crossed the
  front test and `defend` flipped between (1096,1272) and (1984,1280) six times in 12 s, each flip a new FIGHT for all 20.
  The capture: 30 of 45 units idle in range had just been re-ordered, all with a target in sight.
- Fix: a post is carried over with the raider and the unit it stands by (`Army::post_rid`); it is dropped only when the
  raider is dead, a hunt's raider is lost from sight, the unit it guards is dead, the group there would lose (`a <= gs`),
  or the raider can't reach the post within the horizon the save is valued over. `[ANV-POST] ... kept|dropped` log the
  inputs. decide on the rs191 tape: one front change in that window instead of six; 89 army re-orders to 13:00 instead
  of 124.
- Open (spectator): neither D-gun priced in the army's fight sums (we attacked their commander at even strength, 9 Pawns
  lost in 4 s); `[ANV-RESCUE]` orders MOVE/STOP/REPAIR cancelling each other at 10:43-11:47; every SKIP against Thuds
  `loss=inf`; 2-3 extractors all game.

### rs192 (Hooked, Armada vs Cortex): swing stop at 16:00 (metal 9.2 vs 11.8, army 1728 vs 2791)
- Posts carried between ticks acted: 67 front changes to 13:00 (rs191: 124); units idle with a target in reach 22% of
  contacts (rs191: 48%). But posts outlived their raiders: 70% of kept unit-ticks had the raider >1000 off, since for a
  guard post `t_raider` subtracts the raider's uncertainty, which grows unseen and reads 0. At 13-16 min 60-82% of the
  army's strength stood in posts; the body was n=1-5 (docs/spectator/rs192.md).
- Fix: a post is carried only while its raider is seen (los or radar); one unseen is decided again by the posting rule.
  Every post that ends logs why (`ended ... raider gone|raider unseen|guarded #id gone`).
- The commander "fought" Thuds on `dps=1410` and never fired: the capture shows it closing from 961 to 393 at
  f=7800-8190 and the Thud walking off (Thud speed 45, reach 380; our commander 37.5, laser 300, D-Gun 250). Fix:
  `Defs::dps_ours` counts only the weapons that can land; a mobile foe at least as fast as us keeps its own reach,
  so our shorter weapons don't count (test `ours_only_from_weapons_that_land`). decide on the rs192 tape: no fight at
  f=5985 and f=7845; `leave` at f=7965 on `dps=332`.
- The D-Gun is now paid from the energy income plus the store spent over one reload, both sides (`e_sto_ours`,
  `e_sto_theirs`; test `dgun_paid_from_income_and_store`).

### rs193 (Hooked, Armada vs Cortex): swing stop at 11:00 (metal 8.8 vs 12.3, army 1265 vs 2149)
- Posts: 327 kept lines (rs192: 1323); 144 ended on an unseen raider, 3 on a dead one.
- **Energy overflowing in a metal stall, no converter.** From 2:05 metal 0 with income 4.0/s, the energy store full
  1350/1350 from 2:15, the lab idle 1:52-3:02 (Hooked winners: a unit every 10-40 s; f2b2c46a thompha, 1415ee6a
  TM_SlickLikeVik). The convert pick read `over=0.0`: it took the engine's energy pull (192/s) as drawn, but metal let
  the jobs run only 22% (metal use 4.0 of pull 17.8), so they drew 41.8. Fix: the pull counts in the metal-covered
  share (upkeep + the rest × metal use/pull). decide on the rs193 tape: the converter is the best pick at f=4140
  (`over=118.3`, 1 metal/s for 1 metal) and f=5385, and still negative at f=3375 (`m_share=0.92`).
- Hooked winners' extractors (replays.db, the three Hooked 1v1s): 1-2 by 3:00, 2-3 by 5:00, 2-9 by 12:00, with metal
  income 4-11/s at 2-5 min, like ours: the map is metal-poor, and extractor count is not the gap there.

### rs194 (Hooked, Armada vs Cortex): WIN by elimination at 15:30 (streak 1)
- First win on the reach, post and converter fixes (game 1 of 5 for them). Spectator note: docs/spectator/rs194.md.

### Reclaim (written 2026-12-01, held until the reach/converter batch ends)
- Winners reclaim: in the three Hooked 1v1 captures every player gave reclaim orders (5-30 each, from 0:44-5:16).
  1415ee6a team 0 (TM_SlickLikeVik, won): the commander reclaimed the Solar wrecks by its base at 2:52-3:55 (93 metal
  each) and Construction Bots area-reclaimed at 7:04-9:42. Wreck metal on the field: 2009-3127 per game, 489-1679 of it
  taken. We gave no reclaim order in any game; BARb did (rs192: 69 reclaim and 34 resurrect orders, the Necros raising
  our wrecks).
- New: `Brain::reclaim_best` takes the feature worth most a second of the builder's time (metal at pM + energy at
  pE over the walk + reclaim time left / reclaim speed, engine facts) where no seen fighter reaches it first
  (`foe_reach`), and the builder reclaims it when that rate beats the leading job's value a second (the order jobs
  are ranked by), logged `[ANV-RECLAIM]`. Old tapes have no answers for the new callbacks, so `decide` can't show it;
  the first game with it records them.

### rs195 (Hooked, Armada vs Cortex): swing stop at 7:00 (metal 8.4 vs 11.2, army 615 vs 1404); streak back to 0
- Army 54 at 5:00 (Hooked winners 866); extractors 1 at 1:00 (winners 2.6); Grunts killed 5 extractors 3:09-5:59,
  all in full sight (blind view). Game 2 of 5 for the reach/converter change.
- rs194's spectator: the win came when the Cortex commander walked into our 23-unit clump (f=27406-27717). It had
  captured our Tidal (f=8760-9060) and Bot Lab (f=10050-10540) unseen by us.

### Capture (written 2026-12-01, held until the batch ends)
- A unit captured away stayed ours in the world: the engine's capture event was read only for units coming to us.
  Now it is a loss (`[ANV-CAPTURED]`, also caught in `World::refresh` by its team), and a capture under way is an
  attack: the share taken since the last tick, as hit points, from the nearest seen enemy able to capture
  (`Unit_getCaptureProgress`, `UnitDef_isAbleToCapture`; `[ANV-CAPTURE]`), so the rescue and fights answer it.
- rs195 spectator (docs/spectator/rs195.md): the converter pick was right (f=4215 `over=118.3 m_share=0.23`, the top
  pick) but stood only at 3:18, a minute after energy filled, the commander walking home and its rescue flip-flopping
  first. Grunt #27508 alone killed a Pawn, the Tidal, 2 extractors and a Flea. The commander dealt and took 0 damage.
  SAFE's `t_kill` does use `dps_ours` (a Grunt's reach is under the commander's 300 laser, so the laser counts); the gap
  is the hold rule: `outpaces` (the nearest foe moving faster than the commander) holds it while a Grunt that keeps
  moving shoots our Tidal 415-720 away, and the rescue ended a tick later (`f=4215 done`). Next candidate after the
  batch: a raider on a building of ours is walked to - the walk does force the choice (fight or leave the building).
  Builders took far extractors under raid on an inflated metal price (`f=4095 pM=38.24 mex@1096,632 v=51757 risk=138`).

### rs196 (Hooked, Armada vs Cortex): swing stop at 18:00 (metal 3.6 vs 13.2, army 1815 vs 3317); streak 0
- Game 3 of 5 for the reach/converter change. Kills nearly even (damage share 0.47), but the economy fell away: behind
  the winners on extractors, constructors, energy and army in every minute 1-18. At 18:00 `defend=13 attack=0`,
  `enemyArmyKnown=2402` vs a true 3317; posts skipped on `loss=inf`. Spectator: docs/spectator/rs196.md.

### rs197 (Hooked, Armada vs Cortex): swing stop at 6:00 (metal 7.2 vs 11.2, army 162 vs 700, energy stalled); streak 0

### Opener replay view, east start (written during rs198; the next change's target)
`replay_view.py compare 1415ee6a:0 ours-rs197:0` (Hooked 1.1.1, TM_SlickLikeVik won, Armada, start (2461,1357);
ours (2530,1377)):
- winner: extractor (2048,1344) by the commander at 0:14, LLT 806 out at 0:31, Tidal 963 out at 0:46, lab 662 out
  toward the tidal field at 0:54, a second Tidal at 1:12, Centurions at 1:25 and 1:36; energy +110 by 1:01.
- ours: Solar at start 0:07, lab 149 out at 0:18, extractor (1984,1280) 555 out at 0:48, Tidal only at 1:48;
  energy +50-77 until 2:00. Also f644ae6a (epienriz won, west start): extractor at 0:03.
- why ours: the opener's order search (`[ANV-ORDER] f=0`) valued all four first moves within 1.5% over h=1598 s
  (Solar 32969, lab 32916, extractor 32698, Tidal 32466), so the order is decided by noise in the model; the
  difference the winners buy (one walk west that builds the extractor, Tidals and the lab together, so the lab
  stands where the energy is and the army comes out on the way to the front) is not in what the search compares.
  Our extractor sites sit ~72 off the players' (1976,1272 vs 2048,1344) - a walk of ~100 more; check the site centre.

### rs198 (Hooked, Armada vs Cortex): WIN by elimination at 5:58 (f=10750, "BARb has been conquered"); streak 1
- Our commander held on one foe at (2228,1505) on `t_kill=0.1` and BARb's commander died (hp 1343 -> 726 ours).
  Economy was behind (extractors 1 vs 2.6 at minute 1, army 108 vs 338 at 3:00, mex=0 at 6:00): the win was the
  commander trade, not the plan.
- Batch rs194-198 for the reach/converter change: 2 wins (both commander deaths), 3 swing stops. The converter fix
  acted (rs194, rs196: no energy-full-while-metal-0 stretch); the opener is the common gap in all five.
- rs196 spectator: attacks at 5:31-8:48 with 4-8x BARb's army never passed x~1000; the enemy estimate ran ~2x the
  truth (2477 vs 1309 at 11:00); a second Bot Lab at f=5190 on 11.2 income stalled metal 4-8 min.

### Installed 2026-12-01 after rs198: reclaim + capture (game 1 of 5 = rs199)
- rs197 spectator (docs/spectator/rs197.md): energy at 0 from 1:10; Incisors killed 11 Solars while builders kept
  rebuilding under them (f=6630-6765 `frame_risk=3058-7141 won=0.00` yet `v=9466-20031`, the `short=` term over the
  risk); the commander held (`t_kill=4.7 t_die=39.5`, f=6825-7080) while Incisor #3073 killed 5 Solars ~460 off, and
  when it engaged it killed 5 Incisors for 73 hp. The Cortex commander killed both forward extractors (4:24, 4:48) after
  7 CAPTURE orders. Builder time 120 -> 1081 ms per game minute by 6:00 (`options=1007`).

### Commander: a raider firing on our building is walked to (written 2026-12-01, held for the batch after rs199-203)
- The hold rule's `outpaces` (nearest foe moving faster than the commander) held it while a raider strafed our
  buildings; the three other hold reasons already excluded a foe firing on ours. Now `outpaces` does too.
- decide on rs197's tape: f=6885-6915 `fight ... to (2556,1430) [corgator#3073]` where the game logged `hold`
  (Incisor #3073 killing Solars ~460 off). Frames where the Incisor was not on a building of ours still hold.
- rs198 spectator (docs/spectator/rs198.md): the Cortex commander killed extractors at 4:53 and 5:16 while 0-25% in
  sight and nothing reacted; the commander sent to a Tidal 1029 off three times (1:21, 1:47, 2:24), done 2:54; the
  first constructor to an extractor 1417 off; `enemy=229` at 1:00 against nothing built.

### rs199 (Hooked, Armada vs Cortex): swing stop at 15:00 (metal 9.2 vs 11.2, army 330 vs 1290); streak 0
- Game 1 of 5 for reclaim + capture. Reclaim acted: 48 `[ANV-RECLAIM]`, no wreck picked more than 3 times (orders
  land); 25 over no paying job, 11 over energy, 10 over a converter, 1 over the lab, 1 over a tower. No capture line.
- Spectator (docs/spectator/rs199.md): 1296 of the 2342 reclaimed metal went into a full store (f=15990 our own lab's
  wreck, 300 metal, at 1150/1150); at f=14070 all 5 constructors sent to small wrecks with `foe=inf` while Leveler #19780
  raided there (3 died 8:05-8:11). One Leveler took 4 constructors, 9 economy buildings and the lab (6:28-8:39); the
  commander's rescue never had it in its foe list. Store full from 6:00; army 0 at 10:00.

### rs200 (Hooked, Armada vs Cortex): timeout at 20:00 while ahead (army 3370 vs 1032, income 18.0 vs 7.2); streak 0
- Game 2 of 5. 72 `[ANV-RECLAIM]`, no capture line. 14:00-20:00: 211 `attack kept`, 138 `defend kept`; attacks reached
  BARb's base (f=33600 `(110,1667) n=12 ours=6328 enemy=494`) but the army role flipped attack <-> defend every minute
  (`[ANV-CHECK]` 16m attack=8, 18m defend=13, 19m attack=13, 20m defend=13) and BARb ended with 39 units. An advantage
  not converted (open: why defend at (1104,1280) took the whole army at 3-6x the enemy).

### Reclaim: only the metal something spends (written 2026-12-01, held for the batch after rs199-203)
- `reclaim_best` valued a wreck at its full metal; now as an extractor's metal in `options`: what our spenders draw
  beyond income over the reclaim time plus the store's room (the log shows `kept=<m>/<m>`). From rs199 above.
- Why not finished (decide on rs200's tape with the new `gs_min` input): every target left was by BARb's start,
  least guarded `gs_min=5330@168,1638` (commander, Sentinel, HLLT, two LLTs, all there in the capture at f=31500);
  ours read 4182-5751, so the army attacked only while reinforcements lifted it past the guard. The guard was real; the army was
  small because the economy was: 5 extractors 14:00-20:00, metal stall every minute. Spectator (docs/spectator/rs200.md):
  a resurrected Pawn of ours killed our extractor at 11:46 unlogged; one Grunt (5:46-9:52) took 3 extractors and the forward lab.

### rs201 (Hooked, Armada vs Cortex): swing stop at 16:00 (metal 5.2 vs 11.2); streak 0
- Game 3 of 5 for reclaim + capture. Batch cut here: reclaim acted, and its two flaws (a full store, raids) are fixed.

### Installed 2026-12-01 after rs201: reclaim store cap + commander `outpaces` + `gs_min` log (game 1 = rs202)

### rs202 (Hooked, Armada vs Cortex): swing stop at 10:06 (metal 7.2 vs 9.2, army 499 vs 1978); streak 0
- Game 1 of the reclaim-cap build. Behind the winners on extractors from minute 1 again.
- Spectator (docs/spectator/rs202.md): energy income 77-84 from 5:00 to 9:59; the Advanced Solar took 5:26-9:51 and
  the commander started a Hovercraft Platform in the stall (f~12500 `pE=0.67`); a Construction Bot sent 56 s to a wreck
  in BARb's half (`foe=inf`, f=7200) died to a Grunt at 4:58; the commander chose `fight [corak#14220]` (f=16830) and
  stood still at (1948,1204) through four FIGHT orders; BARb's Graverobber raised our dead forward lab (6:53).

### The yardstick on Hooked was every map's (tools fix, 2026-12-01)
- Hooked 1.1.1 was missing from ref/maps.json (the map came after it was built), so check_game weighted all 106
  winners alike and every note since rs174 read "extractors at minute 1: 2.6" and "24.5 at 10:00". Hooked has 6
  extractor spots in all (3 a side; tools/analyze_maps.py). Its own winners: extractors 1-5 through 10:00, army
  595-1264 at 10:00 (1415ee6a, f2b2c46a, f644ae6a in replays.db) - rs200 had 1350. Measured and added; the curve now
  weights the three Hooked games 0.52-0.72 and names energy first (rs202: 84 vs 151 at 5:00, win-chance model's
  biggest cost at minutes 5-8). check_game also no longer stops when numpy is missing (win chance skipped).
- Cause found with the simulator (sim_check on rs202: energy 0 in model and truth through 5-9 min): two labs each sized
  their batch on the whole energy income (`e_free = e_cur + (e_inc - upkeep) t`), drawing 110/s apiece on 84
  (`[ANV-SIM] f=9000 ... missE=146`). Fixed: a lab counts only the energy the other labs and builders leave. decide on
  rs202: f=10170 Mace batch 2 -> 1; it acts but only a little - the deeper gap is that energy is priced (`pE=0.36-0.70`
  in a 2x shortage) by the metal it lets the current jobs spend, not by what an energy building finished sooner brings.

### Installed 2026-12-01 after rs202: labs share the energy income (with the reclaim cap; game = rs203)

### rs203 (Hooked, Armada vs Cortex): points win at 20:00, not an elimination
Army 3794 vs 1370, metal income 21.5 vs 9.2, ahead from 8:00 (2.3-7.9x), never killed BARb. Cause found in the deep
capture (stuck measure: 30-s windows with <64 elmos moved, >=5 FIGHT orders, no shot): 24.8% of fighter time stood still
(rs200: 10.9%). Most of it was post `#19693` (a Brute) kept at (2312,1496) n=8 from f=22020 to ~31000 while the Brute
stood at BARb's base (750-810,1935): the post kept on any seen raider within the horizon, and on Hooked every enemy is.
Second: the commander's fight order was stopped the next tick by `hold` (f=4605 fight on a Gator, STOP f=4631, 17 s
still while the lab burnt), because a raider between shots at a building did not count as "on ours".

### Installed 2026-12-01 after rs203: a post ends when its raider is home; a raider with our building in reach is "on ours"
decide on rs203: the post ends at f=22680 (`raider home`) instead of ~31000. Game = rs204.

### rs204 (Hooked, Armada vs Cortex): LOST by elimination at 19:04
The post fix acted (`ended ... raider home` x2, no post over 3 units). Our army was 2-4x BARb's from 7:00 but the
commander died at 18:57 on BARb's side: three times it walked to Converter/Solar jobs on the shelf beside our base
(2392-2648,1080-1200), whose only path up runs by BARb's base. `com_risk` priced the site alone (338 at f=30555), and with
the whole army's share (`whole`=0.96), as if the army stood by it. BARb's commander's D-gun also took 11 Maces (12:19-15:36).

### Installed 2026-12-01 after rs204: the commander prices the walk
Each waypoint of the engine path is priced: a raider there before the commander (`exposure(reach_w, t_w)`), times the
cover distance, times what the commander *alone* loses to the `raid_by` force there. Logged as `[com_risk= way= pts=]`.
A raider with one of our constructors in its reach now also counts as on ours (rs204 f=4620-4736 hold while a Grunt shot
a Construction Bot). decide on rs204 f=30555: the shelf Converter `v=336` -> `v=-13919` (`way=0.60 pts=91`); the tape
holds no other path answers, so the earlier trips are a game's to show. Game = rs205.

### rs205 (Hooked, Armada vs Cortex): LOST, swing stop at 7:00 (metal 7.2 vs 11.2, army 216 vs 742)
The walk pricing acted: every commander pick had a path (`pts=2-94`), shelf jobs read `com_risk=3770-6005`, and the
commander never went up. Lost to BARb's commander raiding our base 4:08-6:01 (11 kills) with Brutes. Our commander left
it at 0.34 hp: `[ANV-SAFE] f=10470 leave ... dps_in=430 t_die=8.6 t_kill=172.3 dps=47`. The capture (d_dmg) shows the
duel's damage far from the def's: lasers land a share of their def damage.

### Installed 2026-12-01 after rs205: damage measured live (`Defs::landed`, `[ANV-LAND]`)
Every hit (ours on them via the newly wired EVENT_ENEMY_DAMAGED, theirs on us) is summed per shot (one reload of one
attacker on one victim, the whole salvo) against the def's damage, per weapon and armour; `dps_reach` scales each hit by
the mean share. decide on rs205 (their hits only - the old tape has no enemy-damaged events): Cortex commander laser
0.54-0.78, Gator laser 0.42-0.55 (0.90 on the commander), LLT 0.47, Brute/Incisor cannon 1.00-1.26. A foe standing at a
building or constructor of ours is now fought with every weapon (`at_ours`), the D-gun included. Game = rs206.

### rs206 (Hooked, Armada vs Cortex): swing stop at 17:00 (army 1329 vs 2455); streak 0
Owner's remarks on it: "you still build another lab instead of buildpower" (#139) and "why are you building energy
converters in face of the enemy?" (#140).
- #139: the lab pick valued the new lab's output from when it is done (tt + tb) but the metal it takes from our first
  lab from now, and gave the free energy to the new lab alone, so the delay read as a gain (f=3660
  `lab:armlab@1600,1184 v=7703 made=70854 kept=62389`, mInc 4.0). Both now over the same window and energy. decide on
  rs206: f=3660 7703 -> 404, f=4740 18642 -> -1213. The Construction Turret had the same bug (f=1785 `made=7566
  kept=10966`); fixed alike, it now reads its cost when metal is short (made = kept: build power without metal adds
  nothing) - the gap at 4 metal/s was extractors, not a lab or turrets.
- #140: only a lab carried the standing risk (a raid on it once done); a finished Converter read as safe for good.
  13 Converters (BARb 4), one killed by a Grunt in base at 4:07 (f=4740 `convert:armmakr@2536,1464 v=9264
  [frame_risk=1312 won=0.00]`). The standing risk (lab_held) now applies to every yielding building, towers excepted;
  that converter no longer leads at f=4740.

### Installed 2026-12-01 after rs206: lab window (#139) + standing risk (#140); game = rs207 (turret fix not yet in)

### rs207 (2026-12-01, Hooked, Armada vs Cortex): swing stop at 7:00
Spectator: docs/spectator/rs207.md. Three causes of the extra labs, found with `decide` on the game's tape:
- **The order search valued our standing labs at zero.** A new lab's output was weighed against nothing it displaced.
  Fix: the stood output of the labs we have (`mine`) joins both `got` and `made`.
- **The plan hand-off overrode a new plan.** At f=8970 the search put a Construction Turret first and dropped the
  second Bot Lab, but "next as planned" still sent the builder to the lab. Fix: the old plan is followed only while the
  fresh search still has it in its order.
- **Spend measured as drawn during a stall.** `dem=12.0 mInc=7.2 spend=6.2`, the store at 2/1250, read `free=1.8`, and a
  third Bot Lab was begun at 5:52. Fix: `spend_m` is at least what our jobs at their sites want. Replayed, the third lab
  reads v=-1514 and a converter leads.
Still open: the lone Grunt raid (1:43, army on 1-Pawn posts), extractors not rebuilt, the scout's wrong corner, and the
over-counted enemy army.
### Installed after rs207: the three fixes above; game = rs208

### rs208 (Hooked, Armada vs Cortex): pts_win at 20:00 (doesn't count toward the streak)
- Ahead on income (13-19 against BARb's ~7) and on army from 13:00, yet the trade was 1:1.64 against us.
- `python tools/game_view.py fights rs208` (new: each attack's forecast against the truth):
  - 24 attacks, all begun at keep 0.00-0.24.
  - The forecast said 80899 metal taken over the game's attacks; the truth was 145 taken, 4169 killed and 6527 lost.
- Owner: "you were dominating ... you just let the enemy reclaim all metal". The measurement:
  - 7052 metal of wrecks fell on BARb's side, 3692 of it ours.
  - BARb's Construction Vehicles and commander reclaimed about 1800 of it, a sixth of everything BARb produced (#141).
- Changes for rs209:
  - **Attack value.** Their reinforcements during the fight count; buildings are taken only by the survivors over `t_hold`; the wrecks go to whoever holds the field (`field=`, with `wreck_share` measured live from our dead, `[ANV-WRECK]`).
  - **Reclaim.** A wreck their builders reach within the horizon is worth its whole metal to us (`deny=`).
  - **Micro.** The idle measure is reload-aware.
- Issues: 30 obsolete or duplicate issues were closed. Those fixed only in the uncommitted core-rs stay open until it is committed.

### rs209-rs211 (Hooked, Armada vs Cortex): streak still 0
- **rs209: pts_draw.** Reclaim was read as income, and 13 labs and plants were started in 2 minutes, all dying as frames.
  - Fix: metal income is summed unit by unit, and a mobile builder counts only its own make (#142, closed after rs211).
- **rs210: pts_loss.** At 10:26 the army went for their commander in the middle of their base while Levelers, Gators
  and Brute #1457 killed 2318 metal at our lab exits. The why line read `home_lost=0` on 287 of 289 attack lines.
  - Fix: an attack is valued twice, their army home guarding or out raiding ours, and is worth the lesser (`case=`).
  - A commander target adds the walk to find it (`search=`).
  - Committed with the Rust core as 71aa2a5.
- **rs211: pts_win at 20:00.** Army 5683 vs 1790, income 17.6 vs 7.2, trade 1:1.38 (rs210: 1:2.0).
  - No attack began at keep < 0.3, and `home_lost` was nonzero on every `case=out` line.
  - Open gaps:
    - The front read 3-5x the enemy army.
    - Leveler #10614 raided our base from 12:18 to the end, unanswered.
    - Stuck at 5 extractors from 5:00 to 20:00.
    - The AI took 16-58 s per game minute after minute 14.
- **Front cause, found with `decide` on rs211.** At f=22740 the front read 4799 against an enemy army of 1577, and
  BARb's commander alone read dps 1519.
  - The D-gun was paid from our energy income (447) as if it were theirs; BARb earned 200.
  - Its store was also spread over one reload rather than over the fight.
- **Changes for rs212:**
  - Their energy income is ours x (their metal income / ours).
  - The D-gun's store is spread over the commander's life under the fire it takes.
  - Replayed, f=22740 attacks the commander at (285,1758) on keep 0.82, which rs211 had turned to defend. Attack ticks
    went 101 -> 233, none below keep 0.3.

### rs212-rs215 (Hooked, Armada vs Cortex): streak still 0
- **rs212: swing stop at 9:00.** Rascals killed our four middle extractors at 2:10-4:01. A Thud killed both labs (7:17, 8:18).
- **rs213: pts_win at 20:00** (owner: "you quite dominated 213"). Income 15.3 vs 7.2, army 2229 vs 470, trade 1:1.56.
  BARb held one extractor almost all game, but our lead never went into extractors or its base.
  - Found with `decide`: `order_delay` read 1177 frames from f=8700. A fresh pick of the same build at the same site
    matched an old late order. Fix: late orders are dropped at send, and each delay rise is logged (`[ANV-DELAY]`).
    Units marked stuck are logged (`[ANV-WEDGED]`).
- **rs214: elimination loss at 8:44.** Incisors burnt 9 base Solars by 4:28 while the commander held 64-214 off them.
  The only tower offered stood at the middle extractor (1984,1184) and its worth left out energy (v=-6081 at 3:01).
  Energy fell to 37 from 7:00, and the commander lost its 1v1 to a Leveler with no energy to D-gun.
  - Fixes: tower sites are every finished unarmed building, not only extractors, and a tower's worth counts the energy
    it guards. A raider counts as at a building of ours while that building is within its range plus its move between
    two shots.
- **rs215: swing stop at 13:00** (income 7.9 vs 11.2, army 1189 vs 2046). No base Solar was lost before 6:00 (rs214:
  9), and a Light Laser Tower stood at the Solar field at 3:19.
  - Single Grunts and Thuds killed 6 extractors and 3 constructors. A Thud/Aggravator push killed both labs at 10:29.
  - The commander walked 1856 off after one Grunt (f=10245, 17 s, no job), because any building's attackers at any
    distance read as "on ours".
- **Same start in rs212-rs215:** (2530,1377). The spectator notes call it a gap ("forward 0.88"), but two of the three
  Hooked 1v1 winners started there too: 1415ee6a (armada, won) at (2461,1357) and f2b2c46a (won) at (2458,1473), with
  f644ae6a's winner in the west corner (134,1894) (`comm` first frame, runs/replays.db). The start is not the gap; holding
  the middle extractors is.
- **Changes for rs216:** the commander closes on a raider at a building only when it gets there before the building
  falls (that building's hp over the raider's dps on it). Hold lines log their inputs (`near= reach= fleeing= coming=
  outpaces= on_ours=`).
  - Replayed on rs215 to f=12000: 10 holds and 2 fights, no walk across the map (was 14 fights).
  - Replayed on rs214 to f=9000: the holds at the Solar field are all `reach=true`, so the commander fires where it stands.

### rs216 (Hooked, Armada vs Cortex): pts_win at 20:00, streak still 0
- Army 5801 vs 812 and income 16.6 vs 8.2 at 20:00, killed 7004 / lost 5431. BARb's commander, lab and extractor stood.
- Commander fix acted: no fight begun on a foe beyond 504, and foes 997-1160 off got `hold` with `on_ours=0`.
  Base Solars untested; no raider came to them.
- **A 3-8x army sat in `defend` from 13:00 to 20:00** (ours 9662 vs 1338 at 19:00, `att=-5.7`). Defend lines now log
  the best attack (`best_att=`), and with it `decide` found two causes:
  - Their commander's search walk grew with the time since it was seen, to 11850 (`t=292`). It is now bounded by
    their farthest building, as for a never-seen commander.
  - `home_lost` read their raiders' damage as metal one for one, so 19 s out razed our whole base (6025, the cap).
    It is now damage x our buildings' metal per hit point.
  - Replayed: rs216 attacks from 14:00 (60 of 60 ticks for minutes 16-19, keep 0.98). On rs210, attack ticks at
    10:00-12:00 are 11/7/8 against 34/58/58 in the game, so its over-reach doesn't come back.
- Spectator gaps for later:
  - Two commander attacks at keep 0.10-0.31 lost the army to their commander and an HLLT (8:06, 12:21). The D-gun
    kills one unit per shot, which the model doesn't price.
  - The commander reclaimed wrecks in BARb's half at 14:24 (`foe=inf`).
  - Scouts wedged at the lab counted as "looked".

### rs217 (Hooked, Armada vs Cortex): swing-stop loss at 9:00, streak 0
- Ahead to 4:30 (army 345 vs 215). At 4:13 (f=7590) the army attacked their commander at `keep=0.01` (8 units, 0.8 left
  by the square law) on `taken=3233`. It turned back at f=7680, but the lead was gone by 5:00. Grunts then took 3
  extractors, the converter and a forward lab frame, and Thuds razed the base from 7:03.
- The commander stood 70-150 from Bot Lab #25101 and left it 25 times (f=13935-14850) while it lost only 30 hp/s:
  - `taken=inf`, from a Leveler 700 off that it could not hurt (`#2450:106/inf`);
  - the Thuds razing the lab read as firing on it, `dps_in=656`;
  - the per-foe line used `dps_ours` and skipped the closed-on test `at_ours`.
- The changes for rs218, each replayed with `decide`:
  - an attack is valued only if a whole unit survives (n x sqrt(keep) >= 1). rs216's and rs213's late attacks stay;
  - for the commander, a joiner busy at our buildings fires its share, spread over our things in its reach
    (`fire_share`). A foe it can't hurt fires for the fight's length. The line uses `at_ours`, and the
    `line=[#id:dps/secs]` terms are logged. rs217 f=13875-14850: 22 fight, 12 leave (was 0 fight). rs215: 4 fights,
    all within 341;
  - a wedged scout no longer marks its spot as looked.

### rs218 (Hooked, Armada vs Cortex): swing-stop loss at 12:00, streak 0
- Income 7.2 vs 11.2, army 1612 vs 2250. We led income from 3:00 to 7:00 (12.5 vs 7.2 at 6:00) and lost 10 extractors
  over the game. Incisor #19495 alone lived from 2:37 to 11:52.
- The commander fix acted: 7 `fight` lines (rs217 had 0), never below 3533 hp, lab kept all game. It won neither
  fight: Incisor #19495 got away at f=4725-4860 and killed extractor #2365 at f=4833.
- The base raid at 7:59-8:30 (a Leveler and a Brute: 3 Sentries, 3 radars, 2 nanos, 2 constructors, 2 extractors)
  went unanswered. The commander logged no `[ANV-SAFE]` line from f=13590 to f=21090.
- The attacks: all 115 ticks went at their commander. The one started at keep=0.11 with 3 units sits on the
  one-survivor line (3 x sqrt(0.112) = 1.004).
- Tools: check_game now counts wedged scouts apart from looks and shows the commander's contacts with hp. game_view
  `fights` shows the units left (n x sqrt(keep)). The live page draws the commander's fights.
- The changes for rs219, each replayed with `decide` on rs218 (f=14300-15100, the base raid):
  - **The stand.** An intercept at our building counts our Sentries and commander that fight there too
    (`Brain::stand_at`). It counts only those whose reach of the raider covers the raider's own reach of them, so a
    Leveler (r315) can't stand off. Counted by their reach of the building alone, six Sentries read as covering
    (2433,1601) `n=0 loss=0`.
  - **Kept as sent.** A post is kept on the same fight it was sent on, with the stand. Posted at `loss=39`, it was
    dropped on the members alone the next tick (`a=472 gs=1514`).
  - **Unseen but hitting.** A post whose raider is unseen but hitting us stays where it hits: the latest hit from no
    seen shooter, inside the raider's disc plus its reach. Before, Leveler #27037's post ended `raider unseen` each tick.
  - Replayed: the post on #27037 is `kept` 44 of 52 ticks from f=14310, with 4-5 units (was `n=0`, or ended every
    tick). The raid on #20878 is posted with 5-6 units, `kept` at a=1700 vs gs=1150-1380.
  - **The commander's rescue** (`econ.rs rescue_target`) values the raid, not only the building under fire. A raider left
    alone razes building after building (their dps x our buildings' metal per hp, over the horizon, at most what
    stands) until the first of our other armed units that is already answering, and outlives it, kills it. Only a
    raider that can't open our reach is ours to kill. Every refusal is logged with the first test it failed
    (`[ANV-RESCUE]`), and check_game shows them.

### rs219 (Hooked, Armada vs Cortex): swing-stop loss at 9:00, streak 0
- **Result.** Income 7.2 vs 11.2, army 558 vs 1165. We were behind the winners from minute 1 (energy 50 vs 86) and
  on extractors from minute 2 (1 vs 2.6). Our army was 0.47-0.76x BARb's from 5:00 on.
- **The posts acted:** 112 `kept`, 49 sent with units, 27 `ended raider unseen`.
  - Grunt #15567 was posted on with 2-3 Pawns at the base from f=7800 to f=8430.
  - It was skipped at the forward extractors (1067,653) with `loss=inf gs=700`, and it killed 2 extractors, a
    constructor, a Pawn and a Flea there from 3:57 to 4:41.
- **What broke us:** a Thud and Grunt push at 7:28-8:38 (Thud #16664 killed 3 extractors and 4 Pawns), and our army
  was smaller from the start.

### rs220-rs224 (Hooked, Armada vs Cortex): streak 0
- The spectator notes are in docs/spectator/rs220-224.md. They show the opening gap: the start at the edge and the
  Tidal late or never. The owner's remarks ("take tidals first") are still open.

### rs225 (Hooked, Armada vs Cortex): pts_win at 20:00, doesn't count, streak 0
- Income 17.6 vs 10.2, army 2340 vs 1517.
- The commander's opening: a Solar, the lab at home (2400,1392) at 0:35, then an extractor. The one Tidal came at 3:21.
- `frame_risk` zeroed the pond until 3:10. The enemy start guess was (508,652), about 1310 off.
- The owner then asked for full length: swing.py now defaults to `--minutes 0`. That 0 means no cap in swing,
  run_match, the harness and the tape.

### rs226 (Hooked, Armada vs Cortex, uncapped): WIN at 21:06 (their commander killed), streak 1
- **Opening.** Tidal at 1:45, only one. 4 extractors all game against the winners' 8-23.
- **Lead not converted.** We led on army from 4:00 to the end, but the army defended from 8:00 to 15:35.
  - The best attack's `home_lost` was 2619-4743 against `taken` of 0-1728.
  - The attack was valued on a body of 2-15 units while the rest stood posted at base.
  - The united push at 15:37 killed their Vehicle Plant at f=33203.
- **Bug: the army went to an empty corner after their lab died.** `refine_enemy_home` fell back to "an unlooked
  start", and the look that had found their base at f=8850 had ruled that base out. The army walked to (362,218)
  for 80 s.
  - Fix: with no lab standing, their base is the cost-weighted centre of their buildings within their commander's
    reach of the costliest one.
  - In the offline `decide` replay, f=33210 goes to `attack (437,1676)`.
- **Bug: an army estimate of 88424448000 metal at f=35580.** BARb's only lab was then a new Aircraft Plant, so
  `meet_secs` found no ground fighter and divided by EPSILON. The attack flipped to defend.
  - Fix: the fastest ground fighter, else the fastest plane, else their commander.
  - In the replay, f=35580 reads `attack ... enemy=0`.
- **Bug: 3 Bot Labs.** The 3rd lab was valued on `free=3.4` because `dem_m` left out assisting builders.
  - Fix: assists now add their build power x the assisted job's cost / build time to the demand (econ.rs).
- **Bug: radar blips read as ships on land** (shown 2510 vs a real 1755). Fix: a def with `min_water > 0` can't be
  a blip on dry ground.
- **Tooling: end-game stats.** The owner: "endgame stats are broken because everything explodes when you kill
  commander". The final line read killed 8540 -> 11240 and BARb's army and buildings 0.
  - The harness now logs `[HARNESS] decided` when a team's last commander dies and freezes the counters there.
  - batch.py takes that line as the end state, swing.py takes it as the end time, and live.py drops the series
    after it (older games: after the sample where a side is wiped to nothing).
- **Live page.** The Battlefield and the unit lists are at the top again.
  - Each unit kind has its own color, and the shape gives its role: commander, fighter, constructor, lab, tower or
    building. The ring shows whose it is.
  - The army chart's axis no longer follows a wild guess.
- Still open: `home_lost` (the attack valuation's home risk) and the opening (Tidal first, lab placement).

## rs227-rs228 (2026-12-01): 1 loss, 1 win; the advanced lab, lag, formations

- **rs227: LOSS at 20:22, behind on both from 9:00.** Spectator: `docs/spectator/rs227.md`.
  - 12 extractors built, at most 2 held; the middle spot was rebuilt 7 times.
  - A second Bot Lab at f=5610 with free=3.2, and a Vehicle Plant at f=11626 with free=0.
  - No attack after 6:24. `home_lost=453` counted the whole enemy army against our base. The members left home and
    the commander were not counted.
- **rs228: WIN at 32:53, never behind on both.** Spectator: `docs/spectator/rs228.md`.
  - Trades were only even (18192 killed vs 17895 lost) with an army 2-15x BARb's from 8:00.
  - The advanced lab stood 89% built for 15 minutes: `lab:armalab frame=0.89 v=-324 made=19043 kept=19043`.
  - Builder thinking time reached 306 s per game minute at 27-30 min.
- **Fixes (uninstalled during rs228, installed after it):**
  - **Home risk in the attack valuation.** It counts what stays home (members not in the body, armed buildings, the
    commander near our base). A raid's time is capped by how long the raiders live against that.
    - Offline rs227: f=10530 and f=11010 now attack (home_lost 92 and 3, was 453).
  - **Lag.**
    - Tower candidates merge one kind's weights, so each kind is valued once per site: options 208747 -> 88474 ms
      over rs228 to 27:00.
    - Idle builders always re-plan. Helpers (already building) re-plan longest-waiting first, until the tick has
      used one frame (1/30 s).
    - Offline rs228 to 27:00: options 30237 ms, tower 26882 ms (was 208747 and 192466).
  - **The advanced lab.**
    - A job no spare builder can build (a Moho Mine, for an Advanced Construction Bot among Construction Bots) is
      the new constructor's alone. Before, 40 Construction Bots that can't build one stood ahead of it in line.
    - A lab's output is its best constructor plus its fighters, not the better of the two.
    - Offline rs228: the armalab at (2440,1032) is valued +150..+1319, was -324.
  - **Formations** (owner: "your formations are shit", "army moves one by one"). Every member got one fight order
    to one point, so the fast ones met the enemy alone and the rest piled on a point. Now `form_up`:
    - each member stands at its own range from the target, so all fire at once;
    - side by side across the approach, a body or a blast apart;
    - a half circle per row;
    - `defend` stands on a line across the way from the enemy's base;
    - members that would arrive a tick or more before the slowest hold, on a fight order, so they arrive together.
    - Logged as `[ANV-FORM] n= sent= waiting= slowest=`. Offline rs228: it acts (most hold for the slowest).

## rs229-rs244 (2026-12-01): the commander's walks lose won games

Hooked 1.1.1, Armada against BARb's Cortex. rs229 W, 230 L, 231 W, 232-233 L, 234 W, 235-241 L, 242 W (102:53), 243 L
(4:51), 244 L (13:38). Notes in `docs/spectator/rs2NN.md`.

- **rs243.** The commander died at 4:51 to six Grunts and two Thuds at a Floating Converter in the middle. Our army
  there (216 against their 691) had counted as cover at any strength. 78c0502: cover holds at our share of the fight
  against what of theirs we can't rule out (`bound=`); the commander leaves by the fire it takes on the walk.
- **rs244.** A lost won game: at 13:38 our army was 1481 against 0. From 11:00 we had 1320-2015 against their 170-745.
  Their commander killed ours alone at (363,551), 900 from our army, while ours reclaimed wrecks on their side
  `over nothing pays foe=inf`.
  - Against the Hooked winners we were below on both from 3:00 (metal income 4.0 against 7.2, army 162 against 278),
    level at 5:00-9:00, then the economy stayed flat at 11-14 metal while theirs reached 18.4 at 10:00.
  - 78c0502's bound never acted: it was gated on a building seen (`static=870` from 1:29).
- **1d89cd6** (offline on rs244):
  - The bound is ungated: 766-1992 against their real 146-745.
  - Reclaim carries `com_risk` and `army_d`. The commander picks home jobs from f=23895 and makes none of the
    fatal walks.
  - The commander's stake values energy income too.
- **Next: the opening's pond.** Both Hooked winners' commanders built the middle Tidals at 0:27-1:12, before any
  raider could be there (f2b2c4 `cortide` 0:27 and 1:10, 1000 from start; 1415ee a Sentry and a Torpedo Launcher,
  then `armtide` 0:46 and 1:12). Ours builds Solars at home and goes to the pond at 1:43.
  - At 0:00 the Tidal finds no site (`nosite=armtide`).
  - At 0:17 energy is priced at pE=0.017, as nothing draws it yet though the lab comes next.

### rs245 (LOSS 24:25, below the Hooked winners on both from 3:00): the commander's last walk was a help order

- The walk into the middle at 22:52 was `help()`: with every job priced below zero it assisted the nearest unfinished
  unit by the straight line, a Bulldog in our Vehicle Plant at (2329,1032); the engine's path from (2061,1434) ran west
  through the middle (deep capture: `REPAIR 16412` at f=41171, the commander's only order, then (1626,1250) at 23:06).
  No line logged it. Fix: the commander's help is priced like its jobs (`com_risk` along the path against what is left
  to build); `[ANV-HELP]` logs the pick and every refusal. Offline on rs245 f=41160: `armbull#16412 rest=1174
  com_risk=105917` refused.
- The 23:14 rescue (`save=armtide worth=230 cost=34`) was a 0.5 s fight where it already stood, not the cause. The
  rescue fight now takes in every enemy in sight or radar that reaches the building before the fight ends, from the
  second it arrives (`joined=`): the Levelers that came on it were never in its sum.
- `[ANV-TIDE]` says why the opening's pond Tidal finds no site (`nosite=armtide` at f=0/510 while 4 stands exist).
- Open: from ~22:00 every commander job reads com_risk 100k-240k, home ones too (the unclamped bound against a thinned
  army); the opening (metal 2/4/4 at 1-3:00 against the winners' 4/6/7.2, army 54 against 278 at 3:00) stays the top gap.

### rs246 (LOSS 12:26, below the Hooked winners on both from 10:00)

- The base fell at 5:45-6:44 to their commander and one Leveler (army 345 -> 0, lab 1 -> 0) and was never rebuilt;
  the winners went 295 -> 465 army over the same minute. See docs/spectator/rs246.md.
- The commander's death: `[ANV-SAFE] leave` with raiders at our base had only the walk straight off them, into their
  half (`to (1173,778)`, `(905,0)`, `(582,579)`; home excluded as `shot`), then `fight` a tower (corllt) 427 off at
  `taken=1630` of 2931 hp. Fixes (offline on rs246 f=20430-22000, every leave now `to (2530,1374)`):
  - the commander's leave prices each cover by the fire on the walk as that share of the stake plus `com_risk` along
    the path; home under fire stays a candidate, priced as no cover; `cover=[...]` logs what was weighed;
  - a fight nothing of ours needs is fought only if what it kills is worth the hp share of the stake it gives.
- `[ANV-HELP]` acted: 11 assists at home, far ones refused; but it refused our own unfinished labs at home
  (com_risk 24839-65652, way=0.04) - open: the help weighs the commander's risk against the rest of the building, not
  what the building is worth to the game. `[ANV-TIDE]`: the stand list keeps the stand our own Tidal covers (open).

### rs247 (WIN 5:39) and rs248 (LOSS 27:28) on 10f8d75

- rs247: the commander's leaves stayed on our side (`cover=` all home-side). Their commander walked into our base
  alone and died to a Sentry, Pawns and Hammers. See docs/spectator/rs247.md.
- The help refusals at our own lab (rs247 f=4200 `armck rest=90 com_risk=251327 way=0.00`) came from three faults,
  each fixed and checked offline on rs247's tape (at f=4200 it now assists the Construction Bot):
  - **Units.** Every price was the jobs' (`p_m=86.8`, the stake 1406126), but the building's rest, a builder's own
    loss and the fight gate's kill were counted at bare metal cost. All are now `priced()` = cost at p_m and p_e.
  - **Home was one point.** Our finished labs and armed towers now hold as home does in `com_risk`'s cover.
  - **The site read any raid as lost.** The commander's own share against what can reach the site by the end of the
    job now counts, the better of it and the army's.
  - The logs now show it: `stake= hold= reach= busy= caught=` on each HELP refusal, and the fight gate's verdict
    (`chose=kill/hp-share`) on SAFE lines.
- Open: `p_m` swings 1 <-> 87 within seconds (rs247 f=4200-4860), live and offline alike, so every priced stake
  swings with it.

## rs249 (LOSS 12:05) on 536b9d7, and two opening fixes

- rs249: no extractor before the lab; at 0:37 the commander began a Hovercraft Platform (74% paid, left to decay); one
  extractor all game (4:11, corner); the Bot Lab died to an Aggravator at 7:47 with 14 units in the blast; below the players
  on both from 10:00. Note: docs/spectator/rs249.md.
- Cause 1 (decide f=1080): the commander's middle extractor read `held=1.00 raid=1.0 risk=10201` - its hold was taken at
  the home share against their whole estimated army (`whole`), which cannot exist before their first lab. Now the commander's
  hold is against what `raid_by` puts at the spot before it is home again (walk there + build + walk back). Offline: `v=225
  risk=282`, the commander builds the middle extractor at 0:36 (rs247, rs248, rs249 tapes); the winner 1415ee6a took it at 0:20.
- Cause 2: the second lab was credited with the first lab's spending of the moment (`spend=30.0` with `mInc=2.0`, `disp=9.1`).
  The moved metal is now capped by income + store over the horizon (`disp=2.2`).
- Open: Hammers idle in range at targets 100-190 higher (rs248 13:00-18:00, hold position, 2D reach); the commander standing
  on its own spot under fire (rs249 11:50).

## rs250 (LOSS 23:29) on d9ae300; rs251 on 38186f4 (units walk, step to a clear shot)

- **The opening fix acted.** The commander's pick for the middle extractor read `v=225 held=1.00 risk=282` at 0:36
  (rs249: `v=-14829 risk=10201`). It built the extractor from 0:49 to 0:55. From 4:00 to 9:00 we were above the Hooked
  winners on metal income (11-18 against 6-11) and on army (1556 against 695 at 9:00), the first rs24x game to get there.
  The swing at 3:00 (4.0 against 7.2) came from the 2:00-3:00 army and from energy at 1:00 (50 against 110).
- **The lead was not converted.** At 9:33-10:16 the army attacked into Cortex's base past a Twin Guard and lost 584 for 153.
  From 11:00 on it only defended.
- **Graverobbers decided the game.** 21 were built from 5:18 and raised 13 of our dead, including 6 Hammers. From 11:21 to
  13:05 the raised units killed 13 of ours (the middle extractors, the Sentries, the Tidal, the radar). At 20:26 a raised
  Tumbleweed killed the Vehicle Plant. We built no Lazarus and left our wrecks lying on the field. We had 1-2 extractors from
  13:00. Open: our wrecks are a resource for whoever reclaims or raises them first.
- **Idle in reach, cause found** (rs248 deep capture against the library's Hammer 1v1s):
  - Under FIGHT, our moving Hammers fired in 52 of 555 contacts with a clear shot. The players' Hammers, moved with MOVE,
    fired in 258 of 330.
  - The Hammer's arc hit the slope in 640 of our contacts, 567 of them without a shot. For the players this happened 3 times.
  - Fix, 38186f4: positioning orders are now MOVE, and a unit steps to the nearest place it can fire from (`[ANV-STEP]`).
- Spectator note: docs/spectator/rs250.md.
- **rs251 (LOSS 23:00) on 38186f4.**
  - Moving units now fire: with the target within 100 in height, Hammers fired at 88 of 97 contacts and Pawns 93%
    (rs248 under FIGHT: 18%; players 78%).
  - The steps acted but were aimed wrong. 53 of 55 led to the foot of the plateau, 145-190 below Thugs, and no shot
    came. Hits from more than 40° below thin out in the library (atan of height over distance in d_dmg/d_pos): the
    unit scripts limit how high a gun aims, and the AI can't see that limit.
  - Fix (uncommitted until rs252 ends): a unit that reaches its step place and still doesn't fire marks that target out
    of its kind's aim (`[ANV-NOREACH]`), so no further steps go to it.
  - Economy: 1-2 extractors until 13:00, then none. Four second labs were started and never finished.
- **rs252 (LOSS 31:47) on 38186f4.**
  - Moving Maces (armham; called Hammers above by mistake) fired in 44% of contacts under MOVE.
    The idle seconds are mostly targets more than 40 higher.
  - The army was again above the Hooked winners at 6:00-9:00: 636-1377 against 295-695. It was spent at 9:16 attacking
    two Guards: lost 401 for 140.
  - Graverobbers raised 19 of our dead.
  - Both rs250 and rs252 lost their lead the same way (an attack into towers), which makes it the next decision to rework.
- 93612dd (out-of-aim targets) is installed for rs253 onward.
- **rs253 (LOSS 31:23) on 93612dd.**
  - Moving Maces under MOVE fired in 64% of contacts (rs252: 44%, players: 78%).
  - 15 `[ANV-NOREACH]` marks, and no unit stepped at a marked target again. But a step re-ordered every half second never
    reaches its place, so it never learns (Mace #13002: 19 steps in 10 s, minute 29).
  - The attacks of 11:00-16:00 lost 2902 for 593. No towers were on the way this time (way=0/0 was true).
    - The forecast counted the whole army; 0-4 of 10-17 units arrived.
    - 13:16: forecast loss 23 for 254 killed, truth 1124 for 129.
  - 22 one- or two-second flips to attack.
  - No extractor was started 8:03-23:46 while the army was above the Hooked winners at 5-9 min.
  - Graverobbers raised 18 of ours, and the raised units killed 34 of ours.
- 32340e1 (towers measured on the walked route, rs252) is installed for rs254.
- **rs254 (LOSS 25:00) on 32340e1.**
  - The route change got no test.
    - 74 attack lines asked for the path (`route=2..32`); no known tower stood on any.
    - Guard #100, 193 from the 9:23 target, was first seen 4 s after the decision.
  - The army was above the Hooked winners at 7-10 min but made no attack after 9:55.
  - From 11:00 it flipped between defend, intercept and retreat 15-18 times a minute, and `n` jumped between 1 and 16.
  - It lost 1942 for 470 to Thugs at home at 13:30-14:45, every killer in sight.
  - One extractor from 11:30; the Advanced Bot Lab was tried three times and never finished.
- fb1d3cf (a step stays under way until walk + reload) is installed for rs255.
- **Why the army flips (rs253 f=11100-11280).**
  - Lines: `enemy=383` (attack, keep 0.20) -> 678 (defend) -> 816 (defend) -> 676 (attack, keep 0.01), one second apart.
  - The target was their commander's guessed spot (72,1232). Its prize (about 3500) dwarfs the forecast loss (420-746),
    so the attack value is the sign of `keep`, and that sign follows the jumps of the enemy estimate.
  - Next: make the estimate of their army hold what was seen until it is known to be gone or elsewhere, instead of
    swinging as units cross our sight. Then the forecast counts the members that arrive together (rs253: 0-4 of 10-17).
- **rs255 (LOSS 26:07) on fb1d3cf.** The fifth loss of the rs251-255 batch; the swing came at 10:00 (metal 10.4 vs
  the Hooked winners' 18.4, army 422 vs 1230).
  - Step churn is gone: 7 `[ANV-STEP]` all game against 179 in rs253, and 3 `[ANV-NOREACH]`. Each NOREACH came
    0.5 s after its step, because reaching the place ends the step before the reload. None of the 5 stepping units
    fired within 10 s.
  - Attack/defend flips are down to 0-3 a minute. The 5:45 attack went out with keep 0.01 on the commander's prize
    (`com=1 taken=4031`), and at most 2 of 3-11 units got within 800 of the target.
  - A Guard at (1232,752) was counted in `guard=` and not on the way (`way=0/0`). It killed 6 at 14:12-14:49.
  - Graverobbers raised 19, 13 of them ours. The raised units killed 12, the commander among them: a Sentry raised
    in our base at 25:08. Resurrection is still not seen.
- **We don't look at their base; the players do (deep capture, sight bit of each ally team).**
  - The Hooked winners saw an enemy building at 0.05 (1415ee), 2.17 (f644ae: a Blink at 830 from a Tidal) and 2.82
    min (f2b2c4: the commander, 415 from a Sentry).
  - We saw one at 3.6, 4.27, 4.23, 24.9, 9.38 and 5.88 min (rs250-255).
  - Our scouts went down one road. Ticks and Pawns sent at 1:20-4:40 were killed by Grunts at (527-541, 557-560) and
    (1195-1210, 957-965), on the way to their guessed start.
- ddfe96d is installed for rs256-260.
  - A commander's prize counts only when the fight kills it. Run through `decide`, rs255 f=10350 now intercepts with
    keep 0.93; it had attacked with keep 0.01 and `razed=0.02`.
  - A step that reaches its place now waits one reload before it is marked out of aim.
- **rs256 (LOSS 56:44) on ddfe96d.** Never below the Hooked winners on both metal income and army two minutes
  running. The army was at or above them at 4:00-10:00, and metal income was above them at 3:00-8:00.
  - The commander prize acted. The one `com=1` tick had `razed=1.00`, and no attack went to a guessed commander.
    Early attacks went at what was seen at the front: lost 964, killed 991 (rs255: lost 509, killed 129).
  - Still: 6 of 8 attacks lasted 1-15 s, with 0 units within 800 of the target. At 12:26 the army went in with keep
    0.41 and a forecast loss of 1868, and 3 of 13 arrived.
  - The step wait acted. Every NOREACH came 30-195 frames after its step, and 8 of 15 steps fired within 10 s
    (rs255: 0 of 5).
  - Open: Mace #29033 fired at f=33630 and was still marked at f=33660 (the `fired_now` edge, to check).
  - The economy never grew. Extractors peaked at 3; from 13:17, 24 factory frames were started under Thugs and died
    unfinished (1605 metal), each picked at a negative value (`lab:armhp v=-371`). From 27:30 the commander stood at
    1000/1000 metal and started nothing.
  - Graverobbers made 17 raises, and no log line saw them.
- **rs257 (LOSS 20:36) on ddfe96d.** Below the Hooked winners on both from 3:00 (metal 4.0 vs 7.2, army 162 vs 278).
  - No commander tick came up, so the prize change was not tested.
  - Every attack arrived (5-8 of 7-10 units) and traded well: lost 160, killed 419.
  - The first extractor's constructor went to the far corner (2976,32), 1400 away. There were 3 extractors all game,
    and the Advanced Bot Lab took 7:37 to finish.
  - Energy at 1:00 was 50 against 110, the seventh game running.
  - One Solar site, (2536,1176), was started 29 times under rocket fire (`v=+254..+4754`, `won=0.00-0.08`): the
    shortage term outweighs the risk.
  - The step wait leaked to a new target. The nearest target changed and replaced the step under way: 15 steps in
    210 frames at 19:10, and none fired.
    - Now no new step is issued while one is under way. In `decide`, rs257 drops to 8 steps, each ending in a shot
      or a NOREACH.
- **rs258 (LOSS 6:04) on 3d0dbe9.** Below the Hooked winners on both from 3:00: metal 3.0 vs 7.2, army 54 vs 278.
  No step and no attack happened, so the game tested none of the changes.
  - The first constructor went to a Twilight (200 metal) in the far corner (2976,32), 1400 away, built 2:01-5:38. Its
    pick was v=53193 against 50558 for a plain extractor there; the difference was `held`.
  - The middle extractor died at 2:27 to one Grunt. Its spot was never offered again while the wreck lay on it.
  - The army was one Pawn until 4:00. It skipped Grunt #9015, which killed the Flea, the extractor and the radar
    (`[ANV-SKIP] n=1 of 1 loss=inf gs=274`). Corrected after a check on the tape: the unseen part was 0. `gs` was a
    second Grunt, #955, last seen 1828 off at (396,375). Its disc of uncertainty (324) only grazed the reach (1532) but
    counted whole.
  - Energy at 1:00 was 50 against 110, the eighth game running.
- The opening is where 7 of the last 8 games fell below the winners (3:00). It is designed next, as one pattern, from a
  replay view of the Hooked winners' first 4 minutes set beside ours.
- **Changes after rs258 (to be played as one batch of 5):**
  - The guard at an intercept weighs a remembered enemy by the share of its disc of uncertainty that lies within the
    reach: the lens area over the disc's area, not 1 whenever the disc touches. Their units can move toward a fight
    only from when they can know of it: when their raider sees the first of ours coming (`react=` on `[ANV-SKIP]`).
    On rs258's tape the Pawn now keeps the intercept on Grunt #9015 at f=4080 instead of skipping it.
  - A frame's own builder counts as standing at it when its risk is weighed. Before, the commander about to walk to the
    pond read as 1043 away, and every Tidal there was `won=0.00` (rs258 f=1080). The Hooked winner on our start built
    two Tidals there with its commander at 0:54 and 1:20 (1415ee, TM_SlickLikeVik). On the tape it now reads
    `frame_risk=0 won=1.00`.
  - `[ANV-FAC]` lists every unit the lab could pick, each with its fight and raid value, so the low Centurion value can
    be read: the raid forecast is one Rover.
- **rs259 (LOSS 55:27) on 88a4486, game 1 of the batch.** Below the Hooked winners on economy and army through 42:00,
  though never on both two minutes running. The thinking time ran away late in the game: the army pass took 3.9 s a
  minute at 40:00 with 68 of theirs remembered, 85 s at 50:00 (155), and 331 of 364 s at 55:00 (182). The game ran
  at about a sixth of its speed.
  - The advanced vehicle plant made a Bull at 25:49, then a Mauser only at 42:09. The tape to 46:00 logs no idle pick,
    so it always had a unit it wanted. Metal sat at 0-0.1 of 1450-1500 from f=50100 to f=71700 (28:00-40:00), and the
    plant was starved like every other spender. The economy never grew, as in rs256.
- **Change after rs259 (ce70509):** the guard reads their army in groups, as a player does. Their armed units of one
  kind within one weapon range of each other form one disc that holds every member's possible place, weighted by
  their number. On rs259's tape the army pass takes 2.9/5.3/9.0 s a minute at 47/50/52 min, against 37/85/164 s live
  (the replay machine is about 2.3x faster, judging by the builders). rs258's intercept on Grunt #9015 is unchanged.
  `[ANV-TIME]` now splits the army pass into its parts, and `[ANV-FAC]` logs a lab that finds no pick worth building.
- **rs260 (WIN 17:05) and rs261 (LOSS 22:03) on ce70509.** In rs260 we were below the Hooked winners on both
  economy and army from 3:00 (metal income 4.0 vs 7.2, army 129 vs 278). We won when their commander walked into our
  base a second time and six of ours hunted it down by the Bot Lab (`[ANV-HUNT] f=30690 ... us=1937 them=1936`).
  Army thinking time stayed at 0.3-1.0 s a minute with 34-39 enemies seen.
  - From 6:27 to 7:20 their commander killed 18 of ours, the Vehicle Plant and both extractors among them. Our 9 units
    stayed on `defend kept (1984,1280)` and never fought it together. The cause was a sight bug: its memory had been
    dropped, and its radar dot came back read as a Pounder by its speed (f=7995).
- **Changes after rs261 (a new batch of 5 from rs262):**
  - A lab another builder is walking to place counts as that lab's frame (6d99f17). rs259 began four Advanced
    Vehicle Plants on 14-24 income, two of them 90 frames apart (f=30960/31050), and two never finished. The
    Hooked winners built one advanced lab each.
  - A unit of theirs seen once keeps its type on radar, as the engine shows a player (68f1091).
- **rs262 (LOSS 28:57) on 68f1091** (spectator: [docs/spectator/rs262.md](docs/spectator/rs262.md)). It was the first
  game of the batch.
  - The opening lost the middle to one Grunt at 2:02-2:20. Our army was 54 against the Hooked winners' 278-364.
  - We held 1 extractor from 3:00 to 14:00, while the winners held 2-4 by 4:00. Attacks went into fortified spots
    ((1104,1360), (224,1872)), and the trade was 0.42.
  - Their Graverobbers raised our wrecks, and the raised Maces killed our lab.
  - The army flipped mode 21 times in minute 22.
  - Advanced Bot Lab: one frame at 5:41 starved and died. Builder #9577 sat 138 away from the 17:46 frame for 7
    minutes.
- **Changes after rs262:**
  - A Tidal stand the engine accepts is its site (4485e3d). The spaced search had refused the pond next to our first
    Tidal (rs259 f=2550, rs261).
  - An extractor at a raided spot is weighed with a tower beside it (8746358): the tower's cost against the time the
    pair holds the spot. This is how 1415ee6a took its spots at 3:50/4:10.
- **Stop rules synced (3da09fb).**
  - swing.py marks "below" under the same-map winners' median. The 0.9 share was a hand-picked constant.
  - Past a winner's last minute, its final state is carried. Before, nothing after 10:00 was judged on Hooked, so
    rs261 and rs262 read "never below".
  - Extractors are judged too, and the result lists each stat's first fall. Over rs259-rs262 the army is under the
    winners from 2:00 in all four games, and extractors from 3:00 in the three losses where that applies.
  - No path kills a game any more: swing's `--stop` and run_match's wall-clock limit both go through `LuaUI/STOP`.
  - The live page shows WIN/LOSS from the infolog the moment the game ends.
- **rs263 (LOSS 7:05) on 3da09fb** (spectator: [docs/spectator/rs263.md](docs/spectator/rs263.md)).
  - From 3:00 we were below the Hooked winners on both economy and army: metal income 2.0 against 7.2, army 54
    against 278.
  - One Incisor took the middle at 2:05-2:19, as one Grunt did in rs262. It killed the Tidal and our only extractor.
    The commander then picked a Hover Plant at negative value from 2:20 to 3:48.
  - The Tidal change acted. The extractor+tower pair was picked once (f=3405, a Beamer), but the builder fled the
    Incisor and built neither.
  - A Leveler killed the Bot Lab at 6:20. The chain of death blasts through the converters packed around it killed
    all three constructors within 2 s.
  - The commander tried to leave toward its own position (`[ANV-SAFE] leave ... to (2530,1374)`) and died at 6:59.
- **After rs263** (8c2688f, then the opening commit after it):
  - Commander safety: a place ends a chase only once our fighters there can kill the chasers. Fire on a faster foe is
    read at the distance it stands, not at its reach (rs263 f=12330-12570).
  - `holds_spot`: the commander no longer counts as defending or retaking a spot that a faster raider reaches first
    (rs263 f=2550).
  - Raid forecast: before any fighter of theirs is seen, their lab makes a build of its own choice, then fighters in
    turns with it. `decide` on rs263 now reads 134 for +60 s and 236 for +120 s at 1:00, against BARb's true 120
    and 240. Before, it read one 26-metal Rascal. The lab now picks a Pawn after its first constructor at 1:25, as
    the Hooked winner's lab did (1415ee6a: Maces at 1:25 and 1:36).

**Standing price, offline (2026-12-02, tools/hold_check.py on rs259-rs263, no game).** The pond's Tidal was lost to the
first raider in all three games where it was built (done at about 1:23, killed at 1:56-2:10 by an Incisor or Grunt) while
priced `up=0.96`. Two changes were tried and scored, and neither was kept:
- Applying holds_spot to the commander in `lab_held`: the Tidal stayed at 0.96 and rs259 went 0.284 -> 0.306.
- Reading the first whole raid that comes once it stands instead of the raid at the first possible arrival: the Tidal
  went to 0.98, and the Brier score was worse on 4 of 5 games.

The cause, found with a debug line in `lab_held` (rs263 0:36): the raid is one unit (`them=[(353, 1.0)]`) and the
defence is `have=135-269` with no fighter of ours, so the share comes from `guards_by`, the lab's first fighter counted
as standing at the pond in time. In the truth (deep capture) our nearest Pawn was 400-500 away and the commander
855-1009 away when the Tidal died, in each of rs261-rs263: nothing went to it. The price credits a guard the army never
sends. Next: either the army answers a raid on a standing building (what a player does with the first units) or
`guards_by` counts a guard only where the army's orders put one. That decision comes before the price.
- rs263's army log at the Tidal's death (f=3300-3600): `defend kept (1984,1280) n=1 ours=169 enemy=324`. The one Pawn
  was guarding the corner extractor, 500 from the pond, and was outmatched there too. `guards_by` credits the same
  guard (and the ones the lab will make) to every site at once; the army can put it at only one.

## 2026-12-02: the freeze and the catch-up (owner's game: two Anarvās vs a player, Comet Catcher Remake)

Owner: "it was freezing down to 1 fps since the beginning", "it started stalling at 6m", "the game crashed", and "i think
the catch up actually ruins your entire decision tree". Measured offline with `decide` on rs264 (Comet Catcher, the AI's
own ms per game minute from `[ANV-TIME]`), no game until the end:

- **Start, 1 fps from frame 0, and the panic at 5:43:** the start route search grew as n^2 and indexed a 16-wide bit
  set (`index out of bounds: the len is 16 but the index is 16`). Rebuilt in start.rs; rs264 ran 22 minutes with no
  panic, and its start choice now takes 2.8 s (`[ANV-START] ms start_all=2810`) where rs264 itself waited 60 s.
- **Decisions depended on the wall clock.** The builders skipped weighing an Assist helper once the tick had used one
  engine frame of real time (`tick.elapsed() > 1/FPS`), so a slow machine, or a second AI in the same process, took
  other decisions than a fast one, and `decide` could not replay them. Now one helper is weighed per tick, the one
  unweighed longest: the same on any machine.
- **A unit's force value was rebuilt from scratch for every unit at every metal spot of every lab the commander
  weighed:** 950k calls a game minute at 12 us (rs264 12:00: `force_value=11507` of `lab=13086` ms). What does not depend
  on the unit (both mixes, both forces, their fighters, the raid on our side) is now taken once a frame (`force_ctx`).
  It must be dropped wherever its inputs change in the frame (raid_home set after the D-gun, a unit joining or leaving
  the army, the group spacing that splash reads), and `our_force_met`'s cache with the spacing too: kept, the values
  after it differed from fresh ones (rs264 f=10950, a post's `held=39` cached against 32 fresh). Cached and uncached
  runs of `decide` on rs264 to 15:05 now give the same log line for line.
- **The spot bound cost more than it saved.** The straight-line bound in `constructor_value_now` took a force value
  per spot to pass over 421 of 746460 spots a game minute. Removed, with the same decisions.

AI ms per game minute on rs264, from 8:00 (before -> after): 1234/8407/12517/7344/10396/16663/12119/11029 ->
889/5932/8792/5279/7121/11161/8418/7060. Still heavy at 12:00 (11 s of each 60 s); the rest is the lab's walk over
every spot for every candidate (`cv.mexloop` about 5.9 s, `cv.head` 1.8 s): next to cut, deterministically.
- Left: `[ANV-LAND]` lines vary in order between two `decide` runs (a HashMap's order), which is harmless to the
  decisions but breaks a line-for-line diff.
- **Second pass.** The force value's sums over their mix are kept once a frame (`MixSum`: adding n of a kind changes
  one term of each sum, not the whole pair table). `can_build_at` is memoized for the frame, cleared when a unit is made
  or dies. The raid paths (one engine path per building of ours, 100-260 us each live) are kept until a building of
  either side goes up or comes down, not one frame. Each change was checked with `decide` on rs264: the same picks (the
  `MixSum` change moved only digits, in 64 lines); AI ms per game minute from 8:00 is now
  624/4356/6891/4051/5876/8567/6274/4809.
- **Live is about 3x `decide`.** An engine path costs 100-260 us live against 2 us read off the tape. rs265 (self-play on
  Comet Catcher, the code before the second pass, `docs/spectator/rs265.md`) ran with no panic to its end (Armada won at
  20:54), at real time up to 7:00. It fell behind from 12:00 as Armada's base grew to 310 units, 62 constructors, 8 labs
  and 75 Sentries. At 20:00 its AI took 73.5 s per game minute: `options=67681` ms, `tower=51907/1094` calls, `lab=10179`,
  `path=7907/76084`. The tower job's cost grows with the base, so the next profile is rs265's own tape. (62
  constructors and 8 tier-1 labs is a play gap too: no winner builds that.)
- **Third pass, on rs265's own tape** (`decide`, AI ms per game minute at 20:00 with 310 units; 44615 at the start):
  - who stands behind a tower site (the raid's ground up to each building) is kept per site until a building goes up,
    finishes or comes down, with each extractor's spot metal found once (`behind_cache`): 22336;
  - `raid_first` asked once a site and frame for every builder's tower and extractor jobs (`raid_first_memo`), and the
    armed buildings framed by others gathered once a job instead of once a site (`armed_up`): 18838;
  - the tower job's path sites are spaced against every site already in, not only those of the same path. rs265 put 731
    sites in a job, of which 86 were half a reach apart: 8953. This one changes picks: 555 of 767 on rs265, mostly
    which spot of the same ground a Sentry goes to. The mix: towers 403 -> 407, extractors 101 -> 132, energy 139 -> 147,
    and the first tower at the same frame. On rs264, 1 pick of 1172 (a Sentry 190 away);
  - the extractors standing (ours and theirs) gathered once a job search instead of a walk over every unit at every
    spot (`extractors`, `spot_open_in`): `mex` 1933 -> 858, `cv.mexloop` 1522 -> 1130, total 7401.
  - how a raid comes to each building of ours (where it stands to fire, the walk up to it, the box around both) is
    worked out once per raid reach instead of again at each tower site (`raid_ways`); a site tests the box first:
    `tower.behind` 1131 -> 361 ms, its misses 1054 -> 179.
  Every step but the spacing gave the same picks and orders on rs264 and rs265 (only last-digit differences, which vary
  between two runs of the same code). The rest at 20:00: `tower=2629/1258` calls (`tower.behind` 1095), `lab.out=1571`,
  `plans=1281`.
- **The play gap rs265 shows:** towers are about half of all builder picks (403 of 767), with 75 Sentries standing at
  20:00. No winner builds that many; the tower's worth against a raid is the next thing to read in the replays.
- **Tried and dropped: keeping path lengths until the ground changes.** It cut the engine path queries on rs264 from
  547627 to 40443, but the engine updates its path estimate a little at a time after a building goes up, so a kept length
  goes stale: the commander's path to the lab site read 243 at f=495 and 513 at f=765 with nothing built between, and
  the lab moved in the build order (rs264 decide, a check that asked the tape again on every kept answer). Path lengths
  stay kept for one frame.
- **The army's late-game cost (rs266, Comet Catcher self-play).** From 25:00 the AI time per game minute rose from 10 s
  to 149 s (31:00 live: `army=123727`, of it `army.attack=82170/1190`, `army.raiders=35853/1190`). Sub-timers on the
  replayed tape put 38.8 of 44.4 s of the attack in the guards: `us` holds our units one by one, so every guard of every
  target (65 a pass) worked out each enemy kind's dps against each of our ~100 units again, weapons and reach included.
  Now each kind's dps against the body is worked out once a pass (`force_us`); their towers' dps and the attack's
  approach, cover and prize once per target instead of once per case; a raider's places and its dps per kind pair once a
  pass. rs266 team 0 at 31:00, replayed: army 85006 -> 11859 ms, total 98182 -> 24727 ms a game minute (`army.attack`
  5516, `army.raiders` 2936). rs264 and rs265 decide: the same picks and orders (only digits differ).
- **Per-kind memos, the raid's strength once a pass.** `retake`, `fighters_in_time` and `lab_held` value each kind once
  (`force_of(&[(id, 1.0)])` is exact: weight 1.0), and `raid_strength` memoizes the raid against our mix by every input
  it reads (`e_inc`, `e_sto_theirs`, `spacing`). rs266 team 1 at 31:00: 27504 -> 10322 ms a game minute; rs264 and rs265
  decide unchanged.
- **The freeze is a frame, not a minute (2026-12-02, owner's 1 fps game).** `[ANV-TIME]` now logs the worst frame of
  the minute, its split by part and the frames over the 33 ms a frame has (`worst= over= worst_at= worst_parts=`).
  rs266 team 0 replayed to 31:00: worst 557 ms (builders 172 + army 378, f=54360), 113 frames a minute over. Every pass
  ran on the slow update's frame (f % 15 == 0) and the army's on every other one of those; the 14 frames between did
  nothing. Now, by frame number (never the clock, so the same game takes the same decisions on any machine):
  - the army decides on its own frame, the one farthest from both slow passes (f % 30 == 7), reading the world fresh;
  - the idle builders are queued at the slow update and weighed one a frame (`pick_next`), each read where it stands;
  - the pass memos (`FrameCache`) hold while the world they read stands (`epoch`, the frame of the last world read),
    so the builders weighed one a frame share them as they did when weighed together (without it builders' time
    doubled: team 1 18504 -> 28596 ms).
  rs266 at 31:00 replayed: team 0 worst 557 -> 314 ms (now the army tick alone), builders' worst frame ~70 ms; team 1
  worst 294 -> 115 ms, total 19639 -> 14839 ms. The army's own tick (att.eval/att.path over ~1300 targets) is the
  remaining spike.
  - Offline hides the engine: decide answers path and site queries from the tape. Live rs266 (old binary, 41:00-48:00)
    spent `path=54209/167706` and `site=33843/23627` ms a game minute in the engine - most of it the lab sites (2 places
    x 4 facings per lab kind per builder pick: `lab=42654/2505`). A path kept past its frame was stale before
    (engine estimate updates lazily, rs264 f=495/765), so the next cut is fewer queries, not longer-kept answers.
  - rs264 decide with the new cadence: army ticks and posts the same count (1179 FORM, 5634 POST); picks 1172 -> 920
    and drops 3 -> 17, which the tape cannot judge (orders given on frames the game never ordered on read back as none).
- **Fewer engine questions (2026-12-02).**
  - The jobs line now counts each engine query under the timed part that asked it (`path@att.path=`, `site@lab.site=`).
    rs266 team 0 replayed to 31:00: of 44061 path queries a game minute, the army's attack search asked 25484, the
    constructor value's spot loop 5797, the lab sites 4984.
  - Build sites kept past their pass (`site_keep`): the engine takes the nearest square no immobile object blocks within
    the spacing (GameHelper.cpp `ClosestBuildPos`; mobile units read `OCCUPIED`, which passes), so an added building
    only fails squares. A kept site is re-tested at itself (4 squares instead of up to (2 x radius / 16)^2) and stands
    if it passes; one is searched again after any immobile unit we knew of is gone. Not seen: wrecks reclaimed and
    buildings leaving sight, after which the kept site is still buildable but maybe not the nearest.
  - The attack search asks the path only when a tower's place on the route depends on it (a path is no shorter than
    the line: a tower inside the line's ellipse is near whatever the path). rs264 decide: army lines identical; rs266:
    25484 -> 19469 queries a game minute.
  - The harness widget: foes cached per team and only the last stats entry read (the whole history was fetched every 5
    game seconds); rs266's widget ran LuaUI out of memory at 44:01, which also took the STOP and game-over quit with it.
  - rs267 (Anarva vs Anarva, Comet Catcher, Armada won 18:21): stable, worst frame 626 ms (builders), the army never
    spiked; it ended before the minutes rs266 froze in. The top asker was the constructor value's spot loop:
    `options=14663/191`, `path@cv.mexloop=4987/66204` ms/queries a game minute at 18:00 for team 1.
  - The spot loop now values each spot at its straight-line travel first: the path is no shorter, and every term of
    the value falls with the travel except the rebuild, which the bound leaves out. A spot that can't make the jobs
    that count even then is passed over without a path. Checked on every spot of rs267 team 1: the bound was never
    below the spot's value; path queries 66204 -> 19698 a game minute.
- **Decisions were not deterministic (2026-12-02).** Every `HashMap` was seeded at random per process, so walks over
  them (sums of floats, ties) went in a different order each run: two runs of one binary on the rs267 tape differed in
  318 log lines - and the same game on two machines could too, against the rule that the same game takes the same
  decisions. `crate::det` gives every map the same hash with fixed keys; two runs now match line for line. (The
  ANV-LAND differences between runs were likely this.)
  - The tape still can't judge a change that drops engine queries: a path the live game read from the AI's own cache
    was never asked, so it is not on the tape (rs267 with the spot bound: 25050 path questions unanswered, the
    neutral answer given). A query cut is judged by its proof and a check that runs both ways, not by the log diff.
- **rs268 (Hooked 1.1.1, Armada vs BARb hard Cortex): lost at 45:07.** Spectator: docs/spectator/rs268.md.
  - Speed: 45 game minutes in 236 s, worst frame 110 ms; `path@cv.mexloop` 400-2200 a minute (22-84k in rs267). Only
    24-50 of our units, so the late freeze at 400+ units is still untested. `options` grew to 24 ms a call by 41:00
    with 32 units, and `path@lab.site` led the path askers in 39 of 45 minutes.
  - Against the 3 players who won 1v1 on Hooked: income and extractors under theirs from 9:00 (7-13 against 14.2, 1-3
    against 4); the commander built no extractor all game. Our army was 3-8x the one we faced at 7-11 but attacked
    guessed starts ((1114,1209), (648,511)...) while theirs was at (48,1880); the commander was first seen at 7:43.
  - The Armada types in `[ANV-FOES]` (`armwar#17719` in sight at f=81000, `armanac`, `armpw`) are not a stale record:
    BARb fielded Graverobbers (`cornecro`, hit at 4:50, a blip read as one at 8:40), which raise our wrecks as theirs.
- **The commander's extractor: the paired tower was dropped after it was chosen (2026-12-02).** rs268 f=630: the near
  spot (1976,1272) read `pair=armllt held_t=0.99` and still `kept=3/1835 v=-223`. The commander's value is the income it
  brings forward of the lab's first constructor (`lead`, ~3 s here) plus the later spots moved forward, and both that and
  the rebuild read the bare spot's `held=0.00`, not the share the chosen option keeps. They now read `kept/left`: offline
  the spot reads `kept=185/1835 v=642` and the commander's order becomes Solar, extractor, Solar, lab (before: Solar,
  Solar, lab, no extractor). The replay view (docs/replay_view_hooked_commander_mex.md): the Hooked winners' commanders
  took 5 extractors before 6:00 and lost 2, which made 3208 metal for 250; across 17 deep 1v1 games, 25 commander
  extractors taken after the enemy's first fighter lost 2 (8%), a raider came in range of only 23% of them, a median 91 s
  after. Still open: `safe` counts the raid from the earliest moment the fastest raider could be there.


### 2026-12-02: the builder's risk at an extractor was priced twice (rs269, rs270)

rs269 lost at 11:54, rs270 at 10:06 (the commander killed at its base by a Wolverine; the Bot Lab 519 out at (2048,1184)
killed at 5:46 by Incisors and their commander). In both, from 3:00 the constructors built Energy Converters with metal
at 4-10 against the Hooked winners' 7-18. rs269 f=6285 offline: Construction Bot u=24635 had every free middle spot below
zero, `(1976,632) risk=2058` against `kept=238`, at pM=13.77. The builder's risk (`at_stake`, metal at pM and energy at pE)
was added to the extractor's metal costs and the line multiplied by the price again: pM counted twice. Now risk and idle
go back to metal before the price, in the value and in `face`. Offline: f=6285 the top pick is `mex@1096,632 v=163114`
(was the Advanced Solar at 34490); rs270 constructors with pM>3 picked extractors 6 times and Converters 2 (were 2 and 6);
rs269 extractor picks 8 -> 15. The commander's middle extractors stay negative (pM=1.00 there; `arr=5 safe=0`, its stake
the game) - the expected-vs-earliest raid arrival is next. Also next: a lab's standing risk reads only the first raid, so
the forward and home sites tied (rs270 f=1605 `v=3698` against `3695`, both `up=1.00`). Batch: rs271-275.

rs271 (game 1 of the risk-units batch): lost at 20:08, the longest of the three (rs269 11:54, rs270 10:06). The risk is
counted once (f=6255 the commander's `mex@1096,1272 v=-234552 risk=219055`), but only two constructor picks came with pM>3,
both with Grunts already on the middle (`mex@1976,632 v=-6602 risk=2601 kept=153 held=0.00 raid=8.9`). Extractors 1-2 all
game against the Hooked winners' 2-4. The Bot Lab at (2048,1184) again (the f=1605 tie, third game running) died at 6:13
to their commander with all three Construction Bots; the commander was the only builder 6:14-19:09. The army matched the
winners' 1090-1775 from 11:00 to 19:00 and lost half at 13:17 at the empty guess (508,652); their start never found.
- Offline at f=1605 both lab sites read the same first raid (one 90-hp scout 21-24 s out, `up=1.00`): a lab's standing
  risk sees only the first raid while it stands the whole horizon. Next: scan the raid over the lab's life, our own
  production growing with it.
- `tools/vs_winners.py` read `--map` only before the run dirs; after them it compared with all 110 1v1 winners. Fixed.
- A blip read by its speed is read again by the weapon that hits us when the guessed def can't fire it (the speed fits
  many defs, the weapon few). rs271's commander read as a Leveler only 13 s (f=10185-10380) before sight named it, not
  all game as the spectator wrote.

### 2026-12-02: no frame over 33 ms - the work spread by count, never by the clock (rs266 replayed)

Owner: "barb clicks a hundread times a seconds and still doesnt freeze"; "after you resolve it we need a performance test so
it never crawls back"; "i think the catch up actually ruins your entire decision tree". rs266 froze the game: whole
updates of AI work fell on single frames (37:00: one 292 ms frame, `army.raiders=166/89`, `rd.stand=111/50766`).
- **The gate:** `python -I tools/perf_check.py runs/rs266/g00:1 --to 40:00` replays the game's tape through the AI and
  fails on any frame over 33.3 ms (one frame at 30 fps). Run it before every install.
- **Picks:** each builder pick takes a counted share of the last update's looks (cache misses in the job search, plans
  played in the economy simulator, counted apart) over the frames left. A pick cut short goes on next frame with its job
  list and played plans kept (`pick_jobs`, `plan_seen`). It was 375 plans on f=14 and `options` 45 ms on one frame.
- **Army tick:** its passes (one per intercept, then the army's own) are spread the same way over the 28 frames to the
  next tick (`army_share`, `ArmyRun`). The posts are given once the run ends. It was 76 passes, 40-57 ms on one frame,
  31 frames a minute over at 35:00.
- **Counted, never timed:** the same tape decides the same on any machine. Decisions replayed on rs269-272 (`decide`):
  army modes match the recorded games within 1-2% (rs270 exact, rs271 816 defend vs 823), the rest from a pick or pass
  landing a frame or two later.
- **Result:** PASS. Slowest frame 31 ms at 1:00; heaviest minute 7.1 s of AI at 36:00 (163 of ours, 177 theirs).

## 2026-12-02: rs274 (LOSS 30:46) and the replay that costs what the game cost

- **rs274** (All That Glitters, Armada v Cortex, BARb hard; `docs/spectator/rs274.md`): lost at 30:46. Against the
  players who won 1v1 on this map: under their median on energy income from 1:00, army 2:00, metal income and
  extractors 3:00; at 29:00 metal income 20 vs 67, energy 30 vs 1220. The opening walked ~950 to a far extractor with
  the lab ranked first (lab 2:41, first constructor 4:02); energy short all game with metal banked; no tier 2.
- **Live frames still over** (rs274 infolog): worst 285 ms (rs273: 1976), at most 122 frames a minute over 33 ms
  (rs273: 852). Heaviest: `tower.setup` up to 202 ms in one call, `options` up to 235 ms; from 25:30 the commander
  re-picked a Hover Platform at `v=-8966` every ~15 frames.
- **The replay answered the engine free, so the gate passed frames the game ran over** (owner: "you also need to fix
  your simulation"). vfy276: `path=` 12869 ms live, 441 replayed; f=72 57 ms live, 25 replayed. Now each real engine
  call is timed live and the tape carries one `T <callback> <calls> <ns>` line per callback per update (+2.5% tape);
  replayed, each answer spends its update's mean. vfy277: `path=` 13719 ms live, 13684 replayed; worst frame per
  minute 64/37/38 live, 89/46/41 replayed; `decide --check` matches 713/713 lines.
- `perf_check` reports a tape without `T` lines as UNMEASURED (exit 1): rs266 and rs273 were recorded before, so the
  gate needs new tapes, recorded by the next games. `decide --check` now matches lines the engine cut at its log
  buffer (the cap read from the log's longest line).

## 2026-12-03: questions by change, picks that end, walks that end where the walker can stand (rs275 replayed)

All on the rs275 tape (All That Glitters, team 0, replayed to 25:00 with `decide`), not yet installed.

- **Questions a minute** (m19 / m23): 132k / 124.6k → 111k / 104k. Unit facts and wrecks are let go at each update,
  not at each event (126,474 events, no answer changed within one update). Income and pull are re-read after each
  15-frame team update (Recoil `TEAM_SLOWUPDATE_RATE`). A member's last shot is kept until its first weapon reloads,
  and while no enemy is within reach of it.
- **Build-site searches are counted** (`BUILD` look, 3.225 ms by `perf_check --cost`). Uncounted, one builder's order
  took 137 in one frame (35.7 ms, f=41180).
- **Picks end.** A cut pick re-read the raid share (`spot_hold`) at every attempt. The enemies seen between attempts
  moved it, so every spot's held value missed again. One builder's pick was dropped after 686 attempts over 762 frames,
  and no pick was made in minutes 15 and 17. The share is now read once for the frame the pick began on. Picks replayed
  to 18:00 went from 90 to 164 (218 to 25:00), with none frozen. Each update still works out ~2.2k fresh held values
  (spots × tower kinds × raid shapes against the live army). Bounding that by change is #125.
- **Walks to a point nobody can stand on.** 6 of the 8 frames still over 33 ms were lab-door walks to their base with
  goal radius 0: 5-6 ms each, against ~1 ms for a builder walk as long with a 130 goal (rs275 f=19814, 20546, 28344,
  34228, 40918, 41728, 42117). A door walk now ends within the shortest ground range of the lab's fighters. An army
  route ends at the target's footprint half plus the walker's (f=32451: 63 routes, 28 ms).
- **The gate can't judge the last fix on an old tape.** The replay charges each walk its update's mean walk cost, which
  the old walks set. The new walks are tape misses (straight line). `perf_check` on rs275 still FAILs: 1 frame a minute
  over (34-41 ms, the old door walks' charge), and growth in minutes 14-24 (119-138k against 108k), with twice as many
  picks made. A fresh tape (the 8v8) is needed for both.

## 2026-12-03 (later): questions by unit, not by minute; perf_check PASS on rs275

rs275 replayed to 25:00 with `decide` (All That Glitters, team 0), not yet installed when written.

- **The army no longer re-reads the world.** It decides on the slow pass's read: an order on any frame of the engine's
  slow update acts at its end. `Unit_getPos` was 13.1k a minute at 12:00 and 24.4k at 19:00, every place asked three
  times a second.
- **Micro asks a member's velocity only when it was hit and didn't fire.** Of 14.2k velocity questions a minute (19:00),
  11.8k were for members never hit.
- **Build progress is kept in `Own.progress`**, read once a slow pass. `Unit_getBuildProgress@eco` was 4,786 of 7,129
  asked again (14:00).
- **Storage is kept until a unit of ours is made, done, lost, given or taken** (`forget_storage`). 2,702 of 2,710 were
  asked again (24:00).
- **A dead unit's wreck is watched only as long as wrecks take to appear in this game.** `wreck_after` is the longest
  delay measured, plus one slow update. Watched for ever, 1,934 of 1,942 `getFeaturesIn` were asked again (24:00).
- **The gate judges questions per unit in use.** `decide` prints `units=`; `perf_check` fits questions = overhead + a
  share per unit on the first half's minutes. It fails a later minute above that line, both for all questions and for
  those asked again. On raw minutes rs275 failed for its army alone: per unit, 189 at 12:00 (167 units), 148-195 after
  (232-272 units).
- **perf_check rs275 0-25:00: PASS.** Questions reach at most 0.97 of the line (19:00), and those asked again 0.84
  (20:00). Slowest frame 28 ms, no fixed fact asked twice, 184 picks. The busiest raw minute is 53k (19:00); it was
  132k before this day's work.
- **Still open:**
  - the pick rate (184 against 218 earlier today; #125);
  - the moving-state repeats at their update rate: `ResourceMake` ~5.2k a minute and `Health@w.refresh` 3.4k. Health
    could follow the engine's autoheal (Recoil `CUnit::SlowUpdate` adds `autoHeal` every 15 frames, and `idleAutoHeal`
    once `restTime` > `idleTime`), but those def facts aren't exposed yet;
  - re-recording the gate tapes. rs275 was recorded before these changes; `decide --check` parts at line 602 as
    expected.

## 2026-12-03: the 8v8 hung before frame 0 (rs276, Supreme Isthmus): the start reasoning grew with the sea

- **rs276** (8v8 Anarvā against Anarvā, Supreme Isthmus v2.1; `docs/spectator/rs276.md`) never reached frame 0.
  - `[ANV-TIDE] armtide can stand at 26079 points`, and each stand was one place.
  - Their box was walked from 1,296 points to each place: ~34 M path questions, ~6 h for one AI's first pass.
  - The tape held 1.0 M `cmd 17` at 9 minutes. The engine's watchdog flagged the AI every 30 s.
  - It can't be stopped through the harness: the stop widget runs only once the game plays.
- **Fixes in `brain/start.rs`, measured offline on rs276's tape with a probe build:**
  - **Water stands within the commander's reach of each other are one place**, one job of their sum: stands in a square
    of side build reach / sqrt(2). 26,079 stands become 6,395 places, plus the 90 spots.
  - **Their box is walked nearest first** and stops once the next point's least walk can't beat the best found. A place
    they can't build before the horizon even at its least counts as never. Both are exact. `start_their` went from
    ~6 h to 0.6 s.
  - **Each candidate weighs every spot, and of the water the nearest places whose build times fit the horizon.** Water
    earns the same per stand, so the nearer is taken first. That is 162-174 places a candidate, against 6,485. A
    candidate went from 5-6 s to 5-40 ms.
  - **A route climb that meets a route already climbed stops there with that climb's end.** Each move depends only on
    the route, so this gives the same result. `start_route` went from 44 s to 15 s.
  - **What a commander builds on the way (`places`) is made once for each commander kind and kept.** It reads only fixed
    facts; regrouping 26,079 stands for every candidate cost ~16 s.
  - **The whole start went from 63 s to 17.5 s per AI, at 455 MB peak with the tape** (the live rs276 game had reached
    21 GB). It sends the same start, (5148,7200). 16 AIs load one after another, so an 8v8 still waits ~4.7 minutes;
    most of that is the route search (15 s).
- **On All That Glitters (no water) nothing changed:** `decide --check` on rs275 matches 602 of 602 lines to 0:03.
  `perf_check` on rs275 gave a slowest frame of 34 ms at 22:00 while the hung game held a core (4.8 CPU-s in 5 s), with
  the same questions as the passing run. Rerun once the owner had ended it: **PASS**, 29 ms. Installed; the 8v8 is rerun
  as rs277.

## 2026-12-03: the start's walks from the ground model; allies' starts seen (rs277 replayed offline)

- **rs277 (8v8, Supreme Isthmus) also never reached frame 0** (`docs/spectator/rs277.md`): ~8.2 minutes per AI, all of it
  engine path answers. The 17.5 s above was wrong: it was measured offline, where the tape answers each walk at once.
  The live engine took ~0.5 ms a walk, and team 0 asked 544,543 distinct walks.
- **The start's walks now come from the ground model, not the engine** (`walk_len` in `brain/start.rs`, `Coarse` in
  `brain/ground.rs`).
  - The slope map is cut into pieces of 16 squares (the engine's own path-estimator block). A field is made per walk end
    and kept, and a walk is read off it.
  - Against the engine's own 544k answers on the rs277 tape (`ground_check --coarse`): median 2.4% under, 76% within 10%.
- **The candidates are searched best bound first** and stop once no bound can beat the best found.
  - A candidate's bound is the value its places would have at their least walk (net falls with time).
  - The pick is exact: searched 250 of 1,322 candidates, same start (5148,7345).
- **A walk's start is snapped to the nearest piece of each part the field reaches.** The pieces form 1,908 connected
  parts among 3,645, mostly pockets cut off by slopes. A small part is found from its own squares, not by rings: a mean
  of 166 rings had been walked out to one.
- **Team 0's start, replayed offline on the rs277 tape:**
  - 465 s on engine walks;
  - 71 s with the ground model;
  - 47 s with the bound;
  - **12 s with the per-part snaps**;
  - the same pick at each step.
- **Allies' starts are seen.** All AIs load in one process, one after another. Each start sent is kept (`SENT` in
  `engine.rs`), and later AIs of the same ally read it as a player reads the allies' markers.
  - It is recorded on the tape as a `shared` answer (`tape::shared`). `decide --shared "Anv_allyStarts 0=x,z,..."`
    replays a start as if allies had placed.
  - A place an ally reaches first is theirs (`ally_times`).
  - With one ally at (5148,7345), team 0 picks (5148,7200); with two, (4472,7560).
- **Still open: allies still crowd.**
  - Humans in 206 Supreme Isthmus 8v8s start a median of 1,531 elmos from their nearest ally (p10 1,128, p90 2,286; 1%
    within 300).
  - Ours start 145-700 apart. The enemy is modelled as one commander, and the allies not yet placed are not counted.
- **perf_check rs275 0-25:00 FAILs on this code, and only on the start's walk source.**
  - Its busiest minute is that of HEAD, which passes: 53,714 questions against 53,085 at 19:00, 272 units in use.
  - The line it is judged against fell, from 4,672 + 183.9 a unit to 4,523 + 172.5.
  - The cause: rs275 was recorded with the start on engine walks. The ground model's start parts from the tape at its
    first line (`[ANV-THEIRSTART] likeliest`, line 386). The replay then makes 125 picks against the game's 184, and
    the first half is fitted on that other game.
  - With `walk_len` probed back onto the engine's walks, the same diff PASSes: 0.99 of the line at 19:00, those asked
    again 0.84, slowest frame 32 ms, 181 picks.
  - A tape recorded with the ground-model start is needed to judge it: the gate tapes' re-recording, from rs278 on.

## 2026-12-03: the start the game allows; the late game's questions by part (rs275, rs278 replayed)

- **Start (7798064).** rs278's team 0 sent (5148,7345). The game refused it for its ground and placed the team itself, in a
  corner behind its allies. The start now passes the game's own rules before it is sent:
  - ground the commander stands on;
  - no blocking feature under its footprint;
  - the box margin;
  - `tooCloseToSpawn` from another team's start.

  Replayed on rs278 tape_0, the first start allowed is (3698,9230). `[ANV-START] placed ... sent ...` (with `REFUSED`) is
  the check in the next game.
- **Questions by part.** `decide` now tags every question with the part that asked it (`tape::Scope`) and prints
  `[ANV-ASK-ALL]`; orders are counted by kind. Setting minute 8 or 10 against minutes 14-19, per unit in use, found what
  grew faster than the units (rs275 replayed). Each fix below is in the README's rule table.

  | What grew | Fix | Questions a minute |
  |---|---|---|
  | `path waypoint@safety`: the commander's cover priced once per army member | one cover per army group | 4,764 -> 1,252 |
  | `command fight@army.post`: posts on a raider re-sent each tick, and to members already there | re-sent only when the place moved farther than a tick's walk, or the order ran out short of it | 3,652 -> 1,189 |
  | The same pattern for the hunters' chase and the army's rejoin | the same rule | not judged offline: rejoin 371 at 14:00 |
  | `Unit_getVel@w.refresh`: every enemy's velocity at every read | derived from its change of place while it stays seen | 4,446 -> 79 (14:00) |
  | `Unit_getHealth`: enemy health at every read | read only when a decision weighs an enemy in sight | - |
  | `Unit_getResourceMake`: extractors' make at every read | kept, until a nearby extractor comes or goes, or an energy stall | 3,641 -> about 2,200 (15:00) |
  | Standing builders' make at every read | a builder adds only its def's make | - |

  - An order rule can't be judged on an old tape. The replayed units keep the recorded game's places and queues, which
    never got our new orders, so a member short of its place with no order stays so at every tick. The next game shows
    whether the rejoin and post orders fell.
  - The standing-builder change also stops a Construction Turret's reclaim from counting as income, as for mobile
    builders since rs209.
  - Extractors are still asked during an energy stall, because their make can change at each unit update. The changed
    reads (424 of 14,732) follow no store level that a test could catch. rs275 runs its energy store at or near zero
    from 10:00 to 25:00; that is an economy problem of its own.
- **The slowest frame: raid paths.** The raider kind their raids are read as changed 10 times (path types 16, 39, 34, 30,
  24, 15). Each change threw away every raid path and walked up to 52 again in one frame (35-36 ms at 15:00).
  - Each kind now keeps its own set.
  - A path not found yet is charged as a `WALK` to the frame budget, so a new kind's first walks spread over frames.
- **perf_check rs275 to 25:00: PASS.**
  - Line 4,326 + 133.7 a unit; the closest minute is 15:00 at 1.00 of it.
  - Questions asked again: at most 0.89 of their line.
  - Slowest frame 29 ms.
  - The pass is thin, and rs275's tape predates `EVENT_COMMAND_FINISHED`: its queues are read again at every update
    (`Unit_getCurrentCommands@army.rejoin` 426 of 489 asked again), which a new tape won't do.
- **Next.** rs278's tape parts at its first line, since it predates the start rules. The gate tapes are re-recorded with
  the next games.

### Scouts look at every enemy start (owner: "you sent the scouts behind yourself ... you knew the enemy starting position and sent nothing there")

rs278 (8v8 Anarvā, Supreme Isthmus): no scout went to our own box. But all 88 of ally 0's scout sends went within ~500 of
(7345,5148). That is one enemy start, the corner nearest us, while seven enemies started elsewhere. The guess held all
1,321 candidates of one player's valuation, and the scout's gain sums the values within reach, so the dense corner won
every time. The fix places one start per enemy player, each seeing those placed before it, as their players place them,
and refuses a start where the game would. The scout takes the best unseen guess, then searches the box. Replayed on
rs278 (team 0): 5 of 8 guesses fall within 220 of a real start, and the cost is 5.4 s for 7 starts (the build-reach grid
took 41.7 s). Against humans their markers are visible to players but not to the AI (SCRIPT_SIGHT, still blind).

### The start check covers the commander's whole footprint (rs279)

rs279 ran 7798064's start check: 2 of team 0's 8 starts were still refused by the game. The fifth AI sent
(1667.5,9519.5); the log rounds it to (1668,9520), a different square. The square under the point has a slope of 0.261,
but the next square, which the commander's footprint covers, has 0.852 (the commander climbs 0.412). BAR's gadget tests
the whole footprint (`TestMoveOrder`, not centre-only), so the game refused the start and placed the AI at (2688,7957).
The check now walks every square under the footprint (`ground_check --at` shows the ground). The third AI's refusal at
(3988,7490) is still unexplained: the ground is flat and its nearest ally is 410 away. Open.

### The defend line keeps its members' places (rs279 replayed)

The 8v8 formation tally (rs279 infolog) had defend at 8,569 orders in 5,225 ticks, mostly a few members at a time. The
`[ANV-FORM]` line now names each order's cause (`why=new/tgt/form/go`). Replayed on team 0's tape to 9:00, 438 of 516
defend orders were places that moved while the target held: the posts took a different 1-7 of the army each tick (each
post ends `raider unseen` and is decided again), and every join or leave re-centred the line, shifting every member by
half a gap. A held member's hold spot was also kept as its "place", so its release read as a move.

- The line keeps the offset its members already had: the median of their old places, along the line, for the same
  target. Only the side where one joined or left moves.
- Members are ranked along the line by their place, not by where they stand: two walking past each other swapped.
- Each member's formation place is kept apart from where it was sent (`slot_t`), so a hold no longer moves its place,
  and a release from holding is counted as its own cause (`go`).

Same tape, same span: defend 516 orders -> 303 (new 19, target 77, place 147, release 60). Of the 147, 88 are on ticks
where the line's size changed.

### The start check tests the ground the engine tests (rs279)

The engine's footing test for a start (`isFootingUntraversable` -> `TestMoveOrder` -> `MoveDef::TestMoveSquareRange`)
walks the move type's footprint: `xsize/2` heightmap squares each side of the point's square. The commander's move
type is footprint 3 (`COMMANDERBOT`), ±24-31 elmos, against the unit's ±16 we tested. `refused` now asks the def's move
footprint (`UnitDef_MoveData_getXSize`, once per def) and tests each of those squares. A tape without the answer gets
0, and the unit's own footprint is used.

Team 2's refusal at (3988,7490) is still open. The ground is flat at ±32, the nearest ally is 410 off (the gadget's
350 is compared squared, as ours is), and the point is in the box. Left: the map's terrain types, which the footing
test reads and the AI interface doesn't show (SCRIPT_SIGHT, still blind), or a feature the gadget's rectangle finds
and ours doesn't. A harness line for the gadget's refusal would tell which.

### Wrecks: the place decides before the share is asked (rs275 replayed)

`reclaim_best` asked every weighed wreck's share left and place before rejecting it on the walk (longer than the
horizon) or a foe's reach (before the walk ends). Neither needs the share: the reclaim takes no less than nothing, so
busy is at least the walk. Both are now decided from the place last read, and the share is asked only for wrecks that
pass. rs275 minute 34: `Feature_getReclaimLeft@reclaim_best` asked again 17,989 of 18,027 -> 343 of 381 (`decide
--check`). The replay parts from the game at line 386, at the guess of their start (`[ANV-THEIRSTART]`, 0:00): the
start-rule changes, and the tape predates the move footprint (`UnitDef_MoveData_getXSize`: 255 neutral answers). A tape
recorded with this code is needed for a line-for-line match.

### Builder walks: courses from the ground model, and a field is not charged as an engine walk (rs275 replayed)

Late picks were cut every frame. rs275 replayed at 32:00-33:00 shows 1,599 attempts by 8 builders, and 2-5 looks a frame
filled the share. Two causes:

- **Fields were charged as engine walks.** A walk field of our ground model was charged at `WALK` (6.1 ms) while it
  costs ~0.25 ms. It is now its own kind, `FIELD` (`LOOK_MS` 2.5, the largest minute's mean; `perf_check --cost` sets
  it).
- **Courses came from the engine.** A builder's course (`walk_route`: `com_risk`, `route_fire`) was still the engine's
  path. That path held only the start of the walk, ~4 waypoints over ~40 elmos (the tape's `cmd 18` answers), so the
  risk on the way was the first step and then a straight line. The course now follows the same field as the walk's
  length (`Coarse::route`, cut at the goal; `start::walk_way`).
- **Feedback** (`ground_check --route`, rs275, 19,473 courses): course over walk length 0.97/0.99/1.00 (p10/median/p90).
  The engine's first waypoints lie 181 elmos off ours at the median (a piece's middle).
- **Replayed** (counts; wall time inflated by the owner's BAR running alongside): finished picks per 3-minute bucket at
  0/15/30/33 went 3/24/26/27 -> 6/33/45/64, and attempts per pick 74/66/55/56 -> 41/46/30/21. Engine walks fell to 421 in
  the whole game.

### The frame gate passes: fields ahead, army routes on the ground model, frames on the thread's own clock (rs275 replayed, 2026-12-03)
- **Fields to every spot before frame 0.** The lab's constructor pick walked to spots it had no field for yet: 8 fields
  on one frame, `walk_field=30/8` (21:48, f=39251). Now every builder move type's field to every spot is made at the
  start: 1,520 fields for 152 spots and 15 move types in 2.9 s (BAR open). The first minute's two 29 ms frames are gone.
- **Army routes over the ground model** (`army_route` → `start::walk_way`), like the builders' walks: one field to a
  target, a course for every body read from it. On the engine, 32 routes took 23 ms of one army frame (21:00). A move type
  the model doesn't know still asks the engine.
- **The replay times a frame by its thread's own CPU cycles** (`core-rs/src/clock.rs`). With the owner's BAR open, the
  wall clock made the same minute's frames 7x slower: `memo.back_miss` took 1.1 ms a call in one run and 0.15 in the
  next, and 16:00 had 41 frames over in one run and none in the next. Only the frame is timed so: a cycle read at every
  part's entry and exit doubled the time it measured (5:00: 1,569 ms against 705). The engine's charged time spins on
  the same clock.
- **`perf_check` on rs275 to 25:00: PASS.** Slowest frame 32 ms at 12:00. Questions a unit at most 144.5 against 147.9;
  asked again 53.2 against 73.1. Picks replayed 593 (live 508).
- Still open: re-record the gate tapes (headless games load the installed DLL, so they wait until BAR closes), then
  `decide --check` on them.

## 2026-12-03: v0.2.0 released; the brain's layers, first half (same decisions, rs275 and rs278)

- **Release v0.2.0** (Windows and Linux, built from 83e80d5): `release.yml` builds both, runs the tests, installs and
  uninstalls each archive on a fake BAR folder, and publishes the release as Latest. Not yet played from the archives.
- **CI was red on every commit** (`cargo clippy -D warnings`, 36 lints) since at least 800fce3; now clean.
- **Restructure to four layers** ([architecture.md](docs/wiki/architecture.md)), each step checked by
  `tools/same.py check --to 25:00 --set base`: every order and log line the same on rs275 (30,622 orders, 46,686 lines)
  and rs278 (3,183, 10,512).
  - Facts: the keyed caches are `Memo`s, each with its one reason to forget (`Never`, `Update`, `Frame`, `Stamp`,
    `Unused`); a tuple stamp goes through `memo::Gen`.
  - Scheduler: the look budget is `brain/budget.rs` `Budget`; value code reads `budget.cut()`.
  - Estimators: `brain/est/` (`walk.rs`, `raid.rs`, `hold.rs`), 1,254 lines out of `econ.rs`; same decisions.
  - Decisions: the builder's seven job kinds in `brain/jobs/`, one function each on `JOB_KINDS`, sharing `JobCtx`;
    `econ.rs` 8,217 -> 5,613 lines over both steps; same decisions.
  - The wiki's 593 code references point at their code again (`tools/wiki_refs.py`: 573 found by their code, the rest
    by hand where code moved into `jobs/` or the budget; the memo and look paragraphs of frame-budget.md rewritten).
  - Clean-up: seven doc comments sat above the wrong item since the port (71aa2a5); `ctr_cut`, `ctr_army_cut` and
    `m_stored` were written and never read, and `m_stored` was the only use of the store read each slow update
    (`g.current(res_m)`): one engine question an update asked for nothing. Same decisions (tools/same.py).

## 2026-12-03: end to end on the headless engine (e2e001-003); orders read as lost by a kept queue

`tools/e2e.py` plays a 6-minute game with the installed AI (Armada against Cortex, All That Glitters, start chosen in
game) and checks it from its record, ten checks (README, *Tools*).

- **e2e001**, after the brain-layer install: 9 of 9, and the spectator found every build order read as lost and resent:
  21 resends in 6 minutes, each `held` the frame after its resend, the slowest order climbing 2 frames a time (30 to 64).
  rs275, before the queue cache: 2 resends, delays 31 33 42; rs278 (8v8, recorded with it): 2,071 resends.
- Cause, 1ded318 (the queue kept until an event): an order reaches the queue 30-50 frames after it is sent and no event
  tells it, so the queue read in the frame of the order stood until the resend let it go. Not caught offline: rs275 was
  recorded before the cache, and its replay tells every changed queue as an event.
- Fix (`Game::orders_sent`): a unit with an order on its way has its queue read each update, a build until its own order
  is in it (e2e002: a queue changed by the build before it ending read as arrived), a later move or leave order not ending
  the wait. e2e002: 6 resends; **e2e003: 4, delays 30 33 44 46 49, held 1-10 frames after their resend** (real late
  orders; the stale queue gave exactly 1). e2e.py's `orders` check fails when most resends are held the frame after.
- same.py baseline re-recorded (rs275: 30,427 orders, 46,598 lines; rs278: 3,182 and 10,571).
- What the spectators saw in play (docs/spectator/e2e001-003.md), against all 110 1v1 winners (none on this map): the
  commander's first job is the Bot Lab with no extractor or energy (`lab first: the others wait least after it`), metal
  income 2.0 to 3:00, 0 extractors at 1:00 against their 3; at 6:00 7-8 extractors and 14.8-18.0 metal against 14 and
  30.5. Also: a Radar at 0 energy (e2e001, e2e003), a lone Pawn into Guard towers, an Incisor or a Rascal raiding for
  1:46-4:00 unanswered, labs picked on an empty bank and never finished, the enemy army believed at a third of the truth
  from 4:00 while their shown income rose.

## 2026-12-03: games in memory (`play`), no engine; self-play self01

Owner: "I DONT WANT YOU TO RUN ANY REAL GAMES, JUST THESE SIMULATIONS AGAINST YOURSELF IN MEMORY NOW". The real brain
now plays behind a world model (`core-rs/src/play.rs`, `examples/play.rs`, the `World` hook in `tape.rs`): the tape's
fixed facts, the engine's rules for the rest, the same infolog as a real game ([offline.md](docs/wiki/offline.md) §4).

- **Speed:** 6:00 alone in 47 s (7.6x real time, the start choice and first minute most of it); self-play 12:00 in
  207 s. The brain's own work is nearly all the cost.
- **Checked against the engine** (`tools/play_check.py`, solo01 against e2e003, the tape's own game): lab 20/22 s,
  first extractor 70/68, first Constructor Bot 72/73, first Tick 81/82. The opening agrees within 2 s.
- **World faults found by self-play, fixed:** a walk 0.0006 short of its reach never arrived (the Cortex commander
  stood 9 minutes); ships and Tidals built on a map with no water.
- **self01, Armada against Cortex (both Anarva), All That Glitters, 12:00:** metal 44.4 and 34.4 a second at 12:00, 31
  kills. Against all 110 1v1 winners (none on this map; `vs_winners`): the lab at 20 s against their 63, 0 extractors
  and 0 energy before it against their 3 and 3; `check_game`: energy stall minutes 1-6, 8, 10, 11, behind the winners
  on extractors, constructors, energy and army every minute.
- **Why the lab still comes first:** the order search (the econ.rs change in this commit) now weighs the lab after the
  best other first at every step, and the economy model still values the lab first highest: `lab@1456,2512:got=175638`
  against the best extractor first `mex@1416,3000:got=171528` with the lab 12th (self01 f=117). The search is no longer
  the cause; the value is. Next: a replay view of the winners' first minute (why the lab waits for 3 extractors and 3
  energy) set against what `sim.rs` forecasts for a lab first, then the forecast fixed, not the order.

### 2026-12-03 later: the order search reworked (self03-05), not kept; the commander's first minute is the gap

- **The replay view** (all 110 1v1 winners in `runs/replays.db`; none on All That Glitters): their commander makes a
  median **8 builds by 0:70**, the first at 0:03 and one every ~7 s, **all within ~175 of the start** (extractors median
  154): it stands in build reach and never walks. Example 0a82046b team 0: mex 3 s, mex 10, mex 17, solar 23, mex 33,
  wind 39, solar 45, wind 54, lab 61. At 1:00 the winners have 2.6 extractors and 81 e/s; we have 1 and 30.
- **Ours** (self05, start (1378,2392)): the first job is the 3.2 m/s extractor at (1080,3736), 33 s of walking out of the
  start box (`mex@1080,3736 v=6631 b=14 w=33` against the near `mex@1160,2136 v=4898 b=6 w=5`), done at 0:43; the plans
  score within 1% of each other (`177873` against `175642` for the near one first), so the walk decides nothing in the
  value.
- **Tried, uncommitted:** the energy pass started from each first's best order, energy copies right after the lab, the
  lab second in round 1, and the economy run's best plan carried out in full (self03 had the Bot Lab never finished on
  the order by value a second). The lab came at 63 s, the winners' median, but against the winners minute by minute
  self05 is worse than self01 (extractors at 4/6/8 min: 6/7/10 against 6/10/14, winners 8.6/14.4/20.0; army 129/616/1123
  against 357/768/1782, winners 602/1123/2374). The lab time was a symptom; the gap is the commander's build rate in
  its first minute.
- **Tooling:** in-memory games now write the harness truth line once a minute, so `sim_check` runs on them (self05:
  8 states, 30 s ahead, metal |err| 117, energy |err| 282; most of it the jobs started after each state).
- **Next:** why a plan pays nothing for the commander's walk. Its build power is the team's whole build power in the
  first minute, and the winners spend none of it walking; the start choice (`[ANV-START] best=(1378,2392)`) should set
  the spots in build reach against the walk. Model that, check it in self-play, then compare again with the winners.

## 2026-12-04: querytardation out of the plan; the economy run's order carried out (self06-09)

- The rescue re-sent the commander its own move to a raided lab every 15 frames (self16 team 1, 3:00: 10 of 10 repeats in the game, `[ORD] same=Some(true)`); it now keeps the order under way. The last repeat, a member leaving an army post sent the fight it already carried (self20 f=5168), is gone too: self21 to 8:00 gives no order twice on either team (`[ORD]` now carries the frame); perf_check PASS. Searching the order's build sites only for pairs an order puts side by side cut the commander's first pick from 100 to 83 frames (198 -> 151 site searches, self14b against self15), but was reverted: the gate's growth check failed (cheaper first half) and one rs275 pick moved past 5:00 (FROZE minute 4). The first picks' real weight is the plan search (57,685-83,212 plan jobs in one rs275 pick at 5:00 and 5:36), searched, not repeated.

- The commander's first pick (84-127 frames) repeats nothing; the frame guard paces it (one team, first pick: 199 site searches charged 1040 ms, ~25,000 plan jobs 920 ms). The guard can't go yet: off, perf_check rs275 to 25:00 ran frames to 396 ms (one pick played 1,084 plans; one order search asked 386 sites). Next: bound the work by change: the order search's n x n placements and the plan count per pick (#125, #121). A warm start of the energy copies (666 -> 429 plans in minute 1, first pick 99 -> 84 frames) was reverted: it lowered the first half's questions so perf_check's growth check failed in minutes 14, 15, 20, 24.

- Each minute line of an in-memory game counts the orders `given/same/cut/build-cut` per team (`play::Team::orders`): orders not queued, those the unit was already carrying out (querytardation), those that cut a different order short, and of those a build under way. `ANV_ORDERS=1` lists each cut order (`[ORD]`). self14 to 8:00: 340/0/178/0 for us; the cuts are army moves to new targets (median 1035 elmos away, 4 of 151 within 128, 6 back to an earlier target), no builder given its own order again and no build cut short. Every army re-send has a named cause (`[ANV-FORM] why=`, sent only where the place moved more than the unit walks in a tick): self14, both teams, 359 passes, 302 sent nothing; of 240 sent, target moved 134, formation 45, released from a hold 43, new 18.

- A pick cut by the frame budget goes on where it stopped (`Brain::pick_order`, `econ::PickOrder`): the walk rows found, the order reached and, once the search ended, its answer, keyed by the builder and its jobs. Before, each attempt searched the order afresh (self11: the commander's first pick ran it 95 times; order time a minute 59/0/0/36/230/1/15/83 ms, self13 36/0/0/0/1/45/6/2; perf_check rs275 to 25:00: heaviest minute 16.3 -> 6.2 s, replay 167 -> 106 s, PASS at 28 ms). What a cut pick still spends is new work each attempt (~550 distinct plans, ~250 site searches, the constructor value at each lab site), paced by the budget guard.

- **Querytardation named** (CLAUDE.md): asking, searching or deciding again what nothing has changed. self06: an energy
  store crossing empty made the commander search again four times (2-15 s each, a different job each time).
- **The plan keeps its forecast** (`Plan::path`, the stores the chosen order's economy run passed through each second).
  `follow_plan` lets it go on the economy only when the class differs from the one foreseen for that second
  (`stale: economy (a) where it foresaw (b)`). self08: replans 16 -> 12; sim_check metal |err| 24, energy 31.
- **The economy run's best order is the plan** (econ.rs pick). self08 f=815 scored Solar first with five copies at
  311858 against 100518 for the best extractor first, yet the plan kept was the value-over-wait order (18 extractors) and
  `plan_next` put the old plan before the search: the energy store sat empty 1:00-5:00. Now the run's full order is
  the plan, and `plan_next` leads only when no run was made. self09 team 0: three Solars by 2:18 (none before 5:00 in
  self08); against the 110 1v1 winners at 4:00 metal 11.1 (median 19.1), energy 126 (220), army 390 (602); at 5:00 army
  810 (817). Still the top gap: the lab at 0:20 on 30 e/s (winners: 3 extractors, 3 energy, lab at 1:03).
- **A lab's draw lost from the model** (mod.rs `on_idle`): a stale idle erased `fac_order` after the same frame's update
  had queued the next unit; now cleared only on an empty queue. self06 sim_check energy |err| 282 -> 242.
- **The world's own querytardation** (play.rs `closest_site`): 3 Floating Converter sites on a map without water took 19 s
  in self06's first minute. Answered at once from the deepest point (read once); offset rings kept per radius. 8 minutes
  of self-play: 160 s -> 20 s; worst frame 9.4 s -> 70 ms.
- **Pre-game fields** (start.rs `pieces_ahead`): only the move types in the two commanders' build trees (26 -> 25, builder
  fields 15 -> 11 types; ~1.4 s). Small: Armada's tree holds ships and hovers too. Next: fields only for builders a lab
  we have can make, and the start route search (791 calls, 400k walks before 1:00).
- **A lab done breaks only plans that did not foresee it** (`Plan::labs_due`: labs under way when made, and the one its
  own job starts): self09's second Bot Lab, half built when five plans were made, threw all five away (12196-13141).
- **The economy test reads the forecast's trajectory**: the state is "foreseen" if the forecast has it within the
  seconds the stores stand off it (difference / net flow); the stale line now gives the stores against the forecast.
  self10/11: plans let go 20 -> 18 -> 14, kept plans 14 -> 26 -> 21 against 27 -> 24 -> 21 full searches.
  Against the 110 winners self11 at 4:00 energy 197 (median 220; self09 126), metal 11.2 (19.1), army 400 (602); at
  5:00 army 454 (817; self09 810). One game each: the decisions part early, so this judges the mechanism, not the score.
- **Not querytardation: the start search** (2.9 s once, before frame 0; its 282k walks are field lookups, 68 ms). A cost to
  trim (a tighter bound: 180 of 207 candidates searched), not a repeat.
- **Resumable plan runs (2026-12-04):** the energy-copy climb's candidates differ from the order they grow from only after the inserted copy; the economy run now goes on from the snapshot at that job (`sim::Rec`, `resume_crew`) instead of from 0. Same plans on rs275 to 8:00 (`[ANV-ORDER]` identical, picks 1-23 frames sooner since the guard charges only the jobs played again); perf_check rs275 to 25:00 PASS in 100 s against 167, slowest frame 22 ms against 29, heaviest minute 6.0 s against 16.3. The self-play first pick still ends at f=95: its weight is the plans' first runs and the order search, not the climb. self22 showed a constructor's `[ANV-SAFE]` leave re-sent each tick (`armck #1091`, f=7305); an order the unit carries is no longer given again (self23: none twice).
- **Opener against the players, Supreme Isthmus v2.1 (2026-12-04, in memory from rs279's tape, op02):** the three 1v1 winners there (b317da6a Bluedice, 9bf2046b and 14f9046b Extreme_Randy) open on 0-2 extractors and 2-5 wind turbines, lab done 0:32-1:04, then winds between units. Ours: one solar, four extractors, the lab done at 98 s; energy 50/s to 2:00 (winners 87-201) with 880-955 metal banked. Two causes found: (1) one def per site, by per-job value: the wind turbine lost its site to the solar (`armwin v=1533` against `armsolar v=2992`, f=76) and never entered a plan; (2) the plan's value puts the lab 10th-12th whatever comes first (op03, f=73: every first job's best plan `lab10`-`lab12`, `got` within 7%). Letting other energy kinds share a site (op03) put winds in the order but late, the lab later still: reverted. The binding cause is (2): what an early lab is worth in the plan (`made=` 3161-4529 of `got` ~140k). Next: the lab's worth from what the winners' early labs bought (constructors to the far spots, the first fighters at the first raid), set from the live game. (Earlier this session vs_winners was run on rs275 against Hooked's winners: rs275 is All That Glitters, which has no 1v1 replays; that comparison was void.)


- **2026-12-21 18:35, installed without the gate's stamp, on the owner's word** ("i dont want to play the old version" /
  "12-19 passed neither..." / "install now and then improve"). Version ki: kg (the 4v4 churn fixes, `repeat` gate,
  chat, extractor raids on radar and guessed spots) plus two walks timed over the ground (line gate). Memory, 4 seeds vs
  BARb_det hard: won 16:43, 18:33, 19:43, seed 3 no end (kd/kg 12:42, 17:34, 23:10, -). The gate failed 8 stop gates in
  its 36-minute game (trade, misjudged, paid, alone, lean, idle, eaten, repeat); every version since 12-19 fails 7-18 on
  every seed, the 12-19 install too. kh (joins pricing every remembered standing foe at full fire) rejected: joins'
  loss 0.36x to 0.28x of forecast, wins later. Each join now logs `mem=` (remembered foes in reach, seconds unseen) to
  find which still fire.
- **2026-12-24, builders shut in on Angel Crossing.** In the owner's game (three Cortex Anarvas v five players, lost 28:41) six builders were closed in by buildings: Commander #3420 by its own Wind Turbine (6504,7064) from 10:06 to 28:32; Advanced Construction Vehicles #5990 and #11253 by an ally's Guard (6016,6544), 10:30 to 21:09; Construction Vehicles #18011 (13:39 to 27:35), #12285 (24:43 to 27:18) and #4936 (22:42 to 26:36). Each team's own buildings alone leave most of them open: the rings close only with the allies' (test `allies_buildings_close_a_ring`). Each site they could not reach was barred to every builder of their kind. Now `shut_in` (site.rs) tells the builder shut in from the site shut, `[ANV-PEN]`; it takes jobs in reach only and reclaims the cheapest building of ours that lets it out. Both tests fail without it. Not seen in a real game yet. Open: #31657 (12:54), #30100 (13:21) and #12285 (23:16) stood on open ground, cause unknown; a pen only an ally's building opens.
- **2026-12-24, v1a94: LOST 42:07.** Pinewood Derby, Legion v BARb hard_aggressive (Armada). Lost 66,653 metal, killed 31,049. Largest faults: 38:00-42:07 posts of 3 to 10 beaten one by one (29,036 lost, 5,406 killed); 16:30-20:00 an attack kept with 3.5 to 5 times their army that killed nothing; the first Advanced Bot Lab left at 85% when its builder died at 12:47 and never resumed, so the first T2 lab stood at 23:23. Buildings touching a neighbour 64/66/78% at 5/10/20:00 (v1a93 25/25/40%). An attack's value counts wrecks deep in their land as gain: strikes went out at an own gain of -450 and -715. [Spectator](docs/spectator/v1a94.md).
- **2026-12-24, one stuck builder barred a site to its whole kind.** v1a94 (Pinewood Derby, Legion, lost 42:07): at
  11:39 a Construction Bot stood still at (842,2112) with an open way to its site at (576,2272). The site, and all within
  its build reach, was barred to every Construction Bot. The half-built Advanced Bot Lab 104 off read `late[walk=inf]` to
  them until 12:45 while another stood there building it. That one died at 12:47 at 81%, nobody took over, the frame
  decayed to 2% by 18:00, and the first T2 lab stood at 23:23. Barred although a way was seen just before: 3 of 3 in
  v1a94, 6 of 24 on the owner's Pinewood Derby, 1 of 30 on Angel Crossing. Now `late_walk` tells `Wedged` (a way there, no
  gain) from `Shut` (no way), and a wedged builder's site is barred from the square it stands on alone. Tests:
  `a_builder_caught_twice_is_wedged_and_not_shut_out` and `a_wedged_builder_bars_its_site_from_its_own_place_only` fail on
  the old rule, `a_builder_closed_in_is_shut_out` and `a_site_with_no_way_is_barred_from_anywhere` on the opposite one.
  Still open: why the builder stood still there; that 15:53-16:36 the lab, given to three builders in turn, was put behind
  a Solar by 1.6% of the forecast, which does not count that a frame nobody builds loses its progress (after 9 s,
  modrules `constructionDecay`; the engine gives the metal back, not the energy or the work).
