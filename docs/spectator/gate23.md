# gate23: spectator note

Anarvā (team 0, Armada) played BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8. Launched by `tools/swing.py
runs/gate23` into `runs/gate23/g00` on 2026-12-06 (demo stamped 14:31), on 214adb4 (waste counted from the game's rules:
`spill_e`, converter spill, lab draws from its queue, BAR stand-in weapons). Start rule: choose in game. Played to its
end. **No HUNG** (no `g00/HUNG`; the game quit by itself after the result).

**Result: LOSS at 21:45** (`[HARNESS] decided f=39155 dead=true team=0`, `final f=39329`, `RESULT winners=1`; swing.py:
`RESULT: LOSS at 21:45 (winners=1); below the players on both from 5:00`). Killed 5,617 / lost 15,580 metal. From 16:00
we had 1-4 units (commander and a constructor); from 19:00 only the commander, which died at 21:45 at the start.

BARb (the situation we faced): started at (6899,684), the top-right corner; first Grunt on our extractors at 3:17;
advanced lab at 13:00 (`lab=1/1/0`), tier-2 army 1,200 at 15:00, 4,760 at 18:00, 7,960 at 21:00; towers `defM` 2,210 at
10:00, 13,350 at 20:00; metal income 41.7 at 10:00, 162.7 at 20:00. Its army also held resurrected Armada units
(Rezzers, `cornecro`; `mix=armwarx3.2 ...`, `armham_arm_ham on armcom` at 17-21).

Record on disk: demo `runs/gate23/g00/demos/2026-12-06_14-31-29-133_Comet Catcher Remake 1.8_2026.09.03.sdfz` (392 KB),
`infolog.txt`, `tape_0.txt` (14.7 MB), `runs/gate23.swing.txt`.

Pace: very fast (the whole 21:45 game in about 65 real seconds of infolog time), so this note was written right after
the result rather than minute by minute. `[ANV-TIME]`: **1 frame over 33 ms** all game, 41 ms at f=10561 (5:52), a
constructor's job search (`worst_jobs=jobs=39/1,options=38/1,site=28/28`) (gate22: 4).

The yardstick is the players who won 1v1 on this map (`runs/replays.db` via swing.py / `vs_winners.py --map`): n=3 to
10:00, fewer after, "as won" from 19:00.

## 0. Load

- Placed at (1378,3698) (`[ANV-START] best=(1378,3698) v=5704`, 476 candidates), as gate03-22.
- `[ANV-THEIRSTART]` assumed (6626,3262) (box centre (7373,3072)). BARb was at **(6899,684)** (`[HARNESS] start team=1`),
  2,600 north of the guess.

## 1. Opening: six Solars, seven extractors, lab at 4:01

The f=1 plan (`[ANV-ORDER] f=1 u=9875 n=81`): **Solar x6, then 14 extractors, then the Bot Lab at (1488,3664) as job 20**
(`lab@1488,3664 ... lab20` in the sim line). It held, as planned, step by step (`next as planned` every job, no
replan until 3:42):

| time | builder | build |
|---|---|---|
| 0:12-1:01 | commander | Solar x6 around the start (1384,3624), (1384,3544), (1304,3624), (1368,3768), (1496,3752), (1496,3576) |
| 1:08 | commander | Metal Extractor (1256,3704) |
| 1:31 | commander | Metal Extractor (1176,3336) |
| 1:53 | commander | Metal Extractor (1368,2728) |
| 2:17 | commander | Metal Extractor (904,2296) |
| 2:30 | commander | Metal Extractor (680,2344) |
| 3:17 | - | first Grunt hits the extractor (`[ANV-LAND] f=5918 corak_gator_laser on armmex`) |
| 3:20 | commander | Metal Extractor (584,4088) |
| 3:41 | commander | Metal Extractor (536,4536) |
| 3:42 | commander | **replanned**: `stale: a fighter of theirs reaches the next site in 8 s` -> Bot Lab at (672,4352), in the far south, 750 from the start |
| 4:01 | commander | Bot Lab done (f=7236) |
| 4:02 | commander | **replanned (economy)**: a **second Bot Lab** at (672,4256), next to the first, done 4:20 (f=7806) |
| 4:13 | lab | first Pawn (first armed unit; players 1:36) |
| 4:53 | commander | Energy Converter (520,4376) |
| 5:51 | lab | first Construction Bot |

Against the same-map winners (`vs_winners.py --map`, n=3): extractors before the lab 7 (winners 3), energy before the lab
6 (winners 2), **lab at 241 s (winners 77 s), first armed unit 241 s (96 s)**, builders 1 at 4:00 (4), extractors 2 at
5:00 (10). The six Solars came first while the energy store was full: `energy=WASTE` at 1:00-4:00 (banked 1,250/1,250 at
1:00, 1,295/1,300 at 2:00, 1,292/1,300 at 3:00), and the metal store filled with nothing to spend it on (950/1,250 at
3:00; winners 120).

**3:17-5:30: two Grunts took the base.** `corak#17113` and `corak#24101` (`[ANV-FOES] f=7200`) killed extractors from 3:17
and the Solars at the start from 4:17 (`[ANV-LAND] f=7723 corak_gator_laser on armsolar`). The commander, building in the
south at (588,4381), refused every rescue: 209 `[ANV-RESCUE] ... none: armmex/armsolar ... worth=0` lines, 3:17-5:00
(check_game: `worth<cost` 28/117/13 at 3-5 min). Lost 150 at 4:00, 1,079 at 5:00, 1,338 at 6:00; extractors 5 -> 1, energy
income 150 -> 30, static metal 1,180 -> 256. A Pawn killed one Grunt at 4:38-4:41 (`armpw_emg on corak shots=16`).

## 2. The game, minute by minute

Ours from `[ANV-CHECK]` and `[HARNESS] stats/tech` team 0; players' median from swing.py; BARb only as the situation
faced.

| min | metal inc (players) | energy inc (players) | army (players) | extractors (players) | labs | stores | mode mix (`[ANV-ARMY]` lines) | BARb army / towers / inc |
|---|---|---|---|---|---|---|---|---|
| 1 | 2.0 (8.9) | 130 (70) | 0 (0) | 0 (3) | 0 | e WASTE | - | 0 / 0 / 6.6 |
| 2 | 8.9 (8.9) | 150 (120) | 0 (155) | 3 (3) | 0 | e WASTE | - | 43 / 0 / 8.9 |
| 3 | 13.5 (13.5) | 150 (150) | 0 (341) | 5 (5) | 0 | e WASTE, m 950/1,250 | - | 215 / 0 / 13.5 |
| 4 | 11.2 (15.8) | 150 (150) | 0 (547) | 4 (7) | 0 | e WASTE | defend 10, retreat 6 | 344 / 180 / 18.1 |
| 5 | 3.1 (22.7) | 30 (220) | 54 (772) | 2 (10) | 2 | e STALL | defend 19, raid 3, intercept 2 | 637 / 450 / 20.4 |
| 6 | 3.1 (34.1) | 97 (290) | 54 (942) | 1 (15) | 2 | e STALL | defend 10 | 1,167 / 720 / 24.9 |
| 7 | 43.1 (38.7) | 131 (350) | 108 (1,822) | 2 (16) | 2 | ok | defend 60 | 1,393 / 810 / 27.2 |
| 8 | 17.4 (41.0) | 178 (430) | 474 (2,843) | 5 (17) | 2 | m+e STALL | defend 60 | 2,380 / 990 / 31.8 |
| 9 | 20.4 (47.9) | 198 (510) | 1,047 (2,637) | 8 (22) | 2 | ok | defend 57, attack 3 | 2,660 / 1,355 / 34.1 |
| 10 | 31.8 (54.8) | 265 (580) | 1,641 (3,001) | 13 (24) | 2 | ok | attack 42, defend 14, raid 4 | 3,446 / 2,210 / 41.7 |
| 11 | 31.2 (54.8) | 285 (580) | 1,953 (4,242) | 15 (25) | 2 | e STALL | defend 51, attack 8, intercept 1 | 3,715 / 2,695 / 47.0 |
| 12 | 40.4 (54.8) | 305 (580) | 2,688 (3,881) | 15 (25) | 2 (+Vehicle Plant 12:13) | m 1,511/1,975 | defend 52, intercept 4, retreat 4 | 3,715 / 3,070 / 48.3 |
| 13 | 39.0 (54.8) | 252 (590) | 1,827 (3,121) | 15 (25) | 2 | m WASTE | defend 27, intercept 17, retreat 16 | 3,140 (T2 lab) / 3,360 / 54.8 |
| 14 | 31.0 (54.8) | 152 (660) | 1,290 (3,586) | 12 (25) | 2 | m WASTE, e STALL | defend 40, intercept 17, retreat 3 | 3,207 / 4,360 / 68.6 |
| 15 | 6.6 (54.8) | 44 (580) | 1,181 (3,586) | 6 (25) | 2 | m WASTE, e STALL | defend 15, retreat 10 | 5,824 / 5,110 / 138.1 |
| 16 | 6.6 (54.8) | 30 (580) | 0 (4,480) | 2 (25) | 0 | m WASTE | none | 7,355 / 5,200 / 98.4 |
| 17 | 8.9 (54.8) | 30 (590) | 0 (4,440) | 3 (25) | 0 | ok | none | 7,898 / 7,230 / 105.3 |
| 18 | 6.6 (54.8) | 30 (580) | 0 (3,735) | 2 (25) | 0 | m WASTE | none | 11,028 / 10,000 / 125.9 |
| 19-21 | 2.0 | 30 | 0 | 0 | 0 | - | none (commander only) | 11,028 -> 14,228; towers 10,660 -> 19,695 |

Players' values from 19:00 are their "as won" state: metal 54.8, energy 580, army 3,735, extractors 25.

Notes:

- **Extractors peaked at 15 (11-13 min)** against the winners' 25, then fell 15 -> 12 -> 6 -> 2 at 13-16 as BARb's
  Thuds, Pyros and Storms walked through the base.
- **Energy under every winner from 5:00 to the end** (and wasted at 1-4, when it was above them).
- **Metal store full at 13-16 and 18** (1,972/1,975 at 13:00, 1,824/1,825 at 14:00) while the army was dying.
- The army made: Pawns 24, Hammers 8, Warriors 7, Fleas 7, Blitzes 2, a Rocketeer; 10 constructors, 4 Energy Converters,
  4 radars, 2 Twilights (`armamex`, 11:30, 11:42).

## Swing

`Below the players on both from 5:00 (frame 9000): metal income 3.1 vs 22.7, army 54 vs 772 (played on)`. First under
the players' median two minutes running: army 2:00, metal 4:00, extractors 4:00, energy 5:00. The army was under every
winner or below their median at every minute; the only minute above them on metal income was 7:00 (43.1 vs 38.7).
Same swing minute as gate22.

## 3. These changes, and whether each acted

- **Energy thrown away counted free (`spill_e`): acted.** 253 `eFree=` values above 0 in lab/turret options. At f=1
  `eFree=30.0` on the planned Bot Lab; at 3:42 (energy store full, 1,300/1,300) `eFree=138.0` on `lab:armlab@672,4352`
  and at 4:02 on `armlab@672,4256`, the two Bot Labs that were then built. Later on the Hovercraft Plant/Vehicle Plant/
  Construction Turret options at 10-14 min (`eFree` 5-112). But it did not change the opening: the f=1 plan still put the
  lab 20th, behind six Solars and 14 extractors, while the energy those Solars made was spilled at 1-4 min. Counting
  spilled energy free made the second lab at 4:02 cheap, not the first lab early.
- **A converter is worth only the metal the store keeps (`spill=`): acted, small.** `convert:` options carry `spill=`
  0.0-1.0 (e.g. f=22906 `convert:armmakr@1352,3848 v=-3940 ... spill=1.0`); at 12-13 min with the metal store full the
  converter was valued negative (`v=-21648` at f=22366). 4 converters built (4:53, 8:19, 10:19, 10:39), none during the
  full-store minutes. At 3:42 the plan's sim line set the converter's spill at 2,025 metal against the lab's 1,530
  (`convert@1384,3688:got=-503 ... spill=2025`) and chose the lab.
- **A lab draws only from its queue: acted in the model.** `sim_check` on this game: 256 states, 30 s ahead, metal
  |err| 109 (bias +74), energy |err| 243 (bias +114); gate22 through the same build: metal 140 (bias -55), energy 291.
  Two labs idle for long stretches (5-7 min, army 54) were not counted as drawing.
- **Tumbleweeds read as once-a-life bombs: not exercised.** BARb (Cortex) made no Tumbleweed or other stand-in-weapon unit;
  `armvader` appears only in the def dump (`[ANV-DEF] armvader ... armvader_crawl_detonator`). The enemy strength did
  jump once, 559 -> 6,239 at 10:41-11:00, but that was BARb's real army being seen (19 Thuds, Grunts, `mix=corakx9.5,
  corthudx18.0`), read at 1.68x its true 3,715 (see Sight gaps).

## 4. Labs, Construction Turrets, Light Lasers against the winners

Winners at 20:00 on this map: 2-3 labs, 12-27 Light Lasers, 13-52 armed statics, about 4 Construction Turrets at 10:00
and 7 at 20:00.

- **Labs: 2 at most** (`lab=2/0/0` 5:00-15:00): two Bot Labs side by side at (672,4352)/(672,4256), 4:01/4:20, and a
  Vehicle Plant at 12:13. All gone by 16:00 (`lab=0/0/0`). Hovercraft Plant chosen at 12:44 and 13:26, never finished.
  In count like the winners until 15:00, but the second Bot Lab came 19 s after the first, at 4:20, with income 3-11.
- **Construction Turrets: 0** (`nano=0` all game). Chosen at 12:47 (`armnanotc@744,4264`) and 13:46, never finished.
  Winners: ~4 at 10:00.
- **Light Lasers: 0, armed statics 0** (`defM=0` all game). One ordered at 12:17 (`build armllt at (1360,3296)`), never
  finished. Winners: 12-27 by 20:00.

## 5. Tier 2

**None.** No advanced lab ordered (`armalab` only in option lists), no Advanced Metal Extractor (`mex=n/0` all game);
2 Twilights (`armamex`). Winners: advanced lab median 12:42. BARb's advanced lab came at 13:00.

## 6. Army

- **Home until 9:57, one attack, then home again.** `[ANV-ARMY]` is `defend` at 4-9 min (60 of 60 lines at 7 and 8).
  9:57 (f=17917) `attack (6626,1668) n=15 ours=4006 enemy=559`: toward the assumed enemy side; at 10:41 retargeted to an
  LLT at (5152,1760), met BARb's army (`here=114 hit=27`, enemy seen 559 -> 5,424) and at 10:47 (f=19387) turned back to
  `defend (1184,3344)`. 11:25-11:34 the `attack` targets are at (1574-1840, 2577-2975), in our own half (BARb's army
  coming in). From 11:42 to the end: `defend`/`intercept`/`retreat` only, all at our base.
- `[ANV-CHECK]`: `attack=15` only at 10:00; `defend=` 1-23 at every other minute 5-15.
- **Trades:** killed / lost 172 / 1,409 at 10:00, 562 / 2,229 at 12:00, 2,665 / 7,347 at 14:00, 2,665 / 12,085 at 16:00,
  5,617 / 15,580 at the end. The 13:00 fight (`microContact=148 microFired=114 microIdleInRange=47`) killed 990 and lost
  2,392.
- **Attack-move: none.** 0 matches for `CMD_FIGHT`, `cmd 44`, `fight_to` or attack-move in the infolog;
  `Game::fight_to` (`core-rs/src/game.rs:1401`) still has no caller.

## 7. Commander

- **No freeze.** States (`[ANV-SAFE]`): `leave` 250, `hold` 31, `fight` 12. It held against single Grunts in the south (3:33
  `hold ... t_kill=1.0`, 12:00 `armcom_armcomlaser on corak` x3) and left when outmatched.
- **It refused to save its own base at 3:17-5:00**: `[ANV-RESCUE] armcom #9875 ... none: armmex/armsolar ... worth=0`
  209 times while two Grunts (43 metal each) shot extractors and Solars 1,000 away; it kept building the lab in the far
  south. Same fault as gate22 (`worth=0`).
- It did go to save the Bot Lab at 7:36 (`save=armlab@672,4352 worth=723`).
- `heard=` in its lines at the end (f=39075 `heard=[(1838,3689):850/111]`), and it left toward the start.
- **Death at 21:45** at the start (1341,3698): alone since 19:00, shot by Thuds and by resurrected Armada units (a Warrior
  and a Hammer, `foes=3 [armham#2102 armwar#7241 armwar#25231]`), `t_kill=inf`, hp 1,419 -> 375 in 8 s.

## 8. Sight gaps

Truth (`[HARNESS]` team 1) against what Anarvā logged (`[ANV-ARMY] enemy=` with its unseen estimate, `static=` buildings
seen, `inc=` its income estimate), at the first `[ANV-ARMY]` line of each minute.

| min | their army known / true | their buildings seen / true | their income est / true |
|---|---|---|---|
| 4 | 282 / 344 (0.82x) | 0 / 1,810 | 31.8 / 18.1 |
| 5 | 154 / 637 (0.24x) | 0 / 2,390 | 31.8 / 20.4 |
| 6 | 16 / 1,167 (0.01x) | 140 / 3,580 | 43.3 / 24.9 |
| 8 | 21 / 2,380 (0.01x) | 140 / 5,125 | 47.9 / 31.8 |
| 9 | 726 / 2,660 (0.27x) | 480 / 6,250 | 52.5 / 34.1 |
| 10 | 559 / 3,446 (0.16x) | 480 / 7,354 | 59.4 / 41.7 |
| 11 | 6,239 / 3,715 (1.68x) | 480 / 8,116 | 68.6 / 47.0 |
| 12 | 6,890 / 3,715 (1.85x) | 480 / 9,111 | 75.4 / 48.3 |
| 13 | 6,005 / 3,140 (1.91x) | 480 / 11,751 | 77.7 / 54.8 |
| 14 | 6,414 / 3,207 (2.00x) | 580 / 12,601 | 84.6 / 68.6 |
| 15 | 8,212 / 5,824 (1.41x) | 580 / 18,211 | 89.2 / 138.1 |

Classed:

- **Their start was guessed 2,600 off**: assumed (6626,3262), true (6899,684). *Inferable by a player*: the first scout
  ended at (6626,2828) at 5:25 with nothing (`seen=-0`), then stepped to (6626,2538), (6626,2248), and died at (7640,976)
  at 5:58 on the way to (8076,72), 400 from their base, having seen 140 metal. The base was never found (`bases=0/1` in
  every `[ANV-SCOUT]` line); the next scouts went to (8076,6018) (the opposite corner) and (6626,1668) and died on LLTs.
- **Their army under-read at 5-10 (0.01-0.27x)**: 1,167-3,446 true while we logged 16-726. *In a player's sight* had their
  base been scouted; *inferable* from the clock and the income we ourselves estimated (43-59).
- **Their army over-read at 11-15 (1.4-2.0x)**: once seen, it stayed counted as more than it was (19 Thuds read as 6,000+
  against 3,140-3,715). Our army (2,688 at 12:00) was then read as too weak to stand, and `defend`/`retreat` followed.
  Not a sight gap: a strength model fault, the same direction as the Tumbleweed change but on ordinary units.
- **Their buildings: 0-7% seen all game** (advanced lab at 13:00 never seen). *In sight, not looked at*.
- **Their income over-read at 4-14 (1.2-1.8x)**, under-read at 15 (0.65x) when their advanced extractors came. *Inferable*.
- **The Grunts at 3:17** were in sight of the extractors they shot (`[ANV-LAND]`, `[ANV-FOES] f=7200`): a decision gap
  (rescue `worth=0`), not a sight gap.
- Nothing found that is hidden from players too.

## 9. check_game (`python -I tools/check_game.py runs/gate23/g00`)

FAILs:

- metal waste 13,14,15,16,18,19; metal stall 8; energy waste 1,2,3,4,19; energy stall 5,6,8,11,14,15
- army did not move: 6
- below top players' army: every minute 1-21
- builders idle while wasting: 14,18; factory idle: 14
- micro: more outranged hits than shots fired: 10; units standing still under fire: 13,16
- behind the winners on extractors, constructors, energy and army every minute; factories 1-4 and 11-21

OK: army idle while stronger, idle-in-reach, hit-without-reply, lag.

## 10. Bottom line (top failings)

1. **The opening plan put the lab 20th**: Solar x6 then 14 extractors (`[ANV-ORDER] f=1 ... lab20`). Lab at 241 s
   against the winners' 77 s, no unit until 4:13, energy store full at 1-4 min, metal bank 950 at 3:00. The f=1 order
   search (26efae2) scores this order best; the winners' order (extractor, extractor, Solar x2-4, lab) is not what it
   picks here.
2. **The commander refused every rescue at 3:17-5:00** (`worth=0`, 209 lines, as gate22): two Grunts took 1,338 metal of
   extractors and Solars, energy fell to 30, and we were below the players on both from 5:00.
3. **Strength read wrong both ways**: their army unseen at 5-10 (0.01-0.27x; start guessed 2,600 off, base never found),
   then over-read 1.4-2.0x at 11-15; the one attack (9:57-10:47) turned home and the army died defending at 13-15.
   Also: no Construction Turret, no Light Laser, no tier 2.

Good: no hang, 1 frame over 33 ms (41 ms), no attack-move, labs not spammed past 2, the commander never froze;
`eFree` and the converter's `spill=` acted.
