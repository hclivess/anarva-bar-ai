# g8v8b: spectator note

8 Anarvā (Armada, teams 0-7, allyteam 0) against 8 Anarvā (Cortex, teams 8-15, allyteam 1) on All That Glitters
Extended v1.0.2 (15360x10240), code b51fa77. Self-play: there is no BARb in this game. Launched 19:13:04 by
`tools/swing.py runs/g8v8b --n0 8 --n1 8 --opp Anarva:anarva --side0 Armada --side1 Cortex`. Start boxes: allyteam 0
in the top-left quarter (0-0.25 x 0-0.25), allyteam 1 in the bottom-right quarter.


## 0. Summary

- **Result: no result. The game was stopped through the harness at 22:51** (`[HARNESS] RESULT stopped`,
  `LuaUI/STOP` written 19:34 wall, 21 min after the launch). Neither side was close to dying. The spectator did not stop
  it. At the stop it was even:
  - army: Armada 76.4k, Cortex 82.5k;
  - metal income: Armada 492, Cortex 382;
  - static: Armada 145k, Cortex 110k;
  - metal killed (harness): Armada 13.4k, Cortex 14.4k.
- **Against the players** (swing.py; the median of the 110 1v1 winners, since none played this map), every seat was
  below them on income and extractors all game.
  - t0 at 22:00: metal income 32.5 against 66.8, extractors 13 against 25.5.
  - Seat averages at 22:00: Armada 61.5 income and 17.6 extractors a seat; Cortex 47.8 and 16.1.
  - The map has 437 spots, 27 a seat, so the winners' 25 was within reach.
  - Army at 22:00: 9.5k a seat for Armada and 10.3k for Cortex, against the winners' 6.4k (that median counts a
    finished game's final state).
- **Largest faults by metal** (section 4):
  1. **Dead seats.** t13 never built a lab or an extractor: its commander was stuck all game. t3, t4 and t8 ran on
     2-4 extractors with 9.7-17 income and spent on radar towers (t3 99, t4 101, t8 105).
  2. **500 radar towers**, from jobs carried out at a negative value.
  3. **Armada's air and Pawn trades:**
     - Pawn: 5.9k lost (110 units);
     - Stormbringer: 5.9k lost (39);
     - Construction Aircraft: 2.9k lost (26);
     - Banshee: 2.8k lost (21);
     - Juno: 2.6k lost (4).
  4. **Builders fleeing:** 2,259 `[ANV-SAFE]` leave, against 1,318 stay.
- **Performance:** the game fell behind real time at 16:00.
  - 21:00: 184 s of wall for one game minute, and 162 s of AI CPU across the 16.
  - Two frames passed 1 s, both `army.raidp` at t12: 1,209 ms and 1,191 ms.
  - `army.raidp` answered `none` 3,927 times out of 4,447.
- **Variety:** Armada built 52 kinds and Cortex 48.
  - Jammers first came at t5: 8 Umbras walking with the army from 17:50 (11 `[ANV-JAMMER]` lines).
  - No storage, and no static AA on either side. Fighters were the AA: Valiant 66.
  - Extractors were upgraded: Armada 16 Advanced Metal Extractors and 47 Twilights; Cortex 14 Advanced Metal
    Extractors and 5 Advanced Exploiters.
  - No T3. Armada had 6 T2 labs and Cortex 3.

## 1. Load and start

- Launch to frame 0: **70.3 s wall** (g8v8a: 40.2 s with 8 Anarvās and 8 BARbs). "Loading Skirmish AIs" at 24.2 s; the
  16 Anarvās initialised one after the other until 69.6 s (45 s, ~2.8 s each).
- Shared work held: ground pieces 2,239 ms at t0, 22-37 ms in the other 15; the spot fields 705 ms at t0, 108-147 ms in
  the others; their-start computed at t0 (1,471 ms) and t8 (858 ms, the other side), 0 ms elsewhere.
- Still paid by every AI: brain 1.0-1.5 s and start 0.6-0.8 s each (t1-t15), about 2.5 s a seat, ~38 s of the 70 s.
  The `[ANV-THEIRSTART] players=` part alone is 286-707 ms in every seat.
- t0 assumed the enemy start (12028,9638) out of the box centre (13440,8960), `cands=505`, as in g8v8a.

## 2. Frame cost

`[ANV-TIME] f=N ms per minute: ... total= worst= over=` per AI; wall = infolog `t=` at the first line of the game minute.

| game min | wall s for that game min | AI CPU ms per game min, all 16 | slowest AI | worst frame |
|---|---|---|---|---|
| 5 | 6.6 | 2,914 | t5 469 | 87 (t5, `jobs`/`lab`) |
| 10 | 17.9 | 9,154 | t5 1,089 | 116 (t5) |
| 13 | 32.4 | 20,189 | t6 2,936 | 121 (t7, `army.raidp`) |
| 15 | 50.1 | 34,684 | t6 8,455 | 409 (t1, `tower.setup` -> `raid_paths.miss=347/65`) |
| 17 | 65.9 | 45,532 | t5 6,407 | 262 (t6, `army.raidp`) |
| 19 | 94.8 | 72,738 | t14 13,904 | 480 (t5, `army.raidp=360/1`) |
| 20 | 126.5 | 102,080 | t12 23,654 | 892 (t12, `army.raidp=831/1`) |
| 21 | 184.3 | 161,551 | t12 48,713 | **1,209** (t12, `army.raidp=1077/1`) |
| 22 | 168.4 | 142,258 | t12 47,362 | **1,191** (t12, `army.raidp=1056/1`) |

- **The game fell behind real time at 16:00** (60.8 s of wall for a game minute) and at 19:00 needs 95 s a game minute.
  The 16 AIs spend 73 s of CPU a game minute by then.
- **`army.raidp` is again the largest part**, unchanged since g8v8a: one call a second, 100-180 ms each in the large
  AIs (t6 15:00: 5,815 ms of 8,455; t14 19:00: 10,736 ms in 60 calls). 1,912 of its 2,074 answers to 15:00 were
  `none` (`f=27487 none: free=76 towers=55 buildings=370 extractors=69 on spots=313 ... @t6`).
- `tower.setup` -> `raid_paths.miss` gives the single worst frames (409 ms at t1 15:00, 65 misses in one frame), the
  same chain as g8v8a's 1,043 ms frame.
- Frames past 1 s: two (t12 21:00 1,209 ms, 22:00 1,191 ms), both `army.raidp`, which ran about a second a call at
  t12 at the end: `f=41017 none: free=182 towers=152 buildings=778 extractors=114 on spots=607 ... @t12`. Each call
  walks every building and spot of the allyteam and answers `none`: 3,927 `none` against 218 `sent`, 88 `killed` and
  214 `end` over the game.
- Calls at or over 13,000 a game minute:
  - in t0's flag: `walk_s` 33,887 at 0:00 (the start), and `att.path` 13,169-13,727 at 19:00-21:00;
  - in other seats: `held.*` and `memo.held_miss` up to 36,426 (t5 16:00), `att.*`/`army.route` up to 31,069 (t11
    19:00), `cv.spot` 21,450 and `tower.behind/raid` 19,757 (t5).
- t12 used 47 s of CPU a game minute at the end, a third of the whole game's AI time. It had the most buildings (778).

## 3. Play

Harness sums per side (Armada | Cortex):

| min | metal income | army (T1/T2) | static | extractors | lost (harness) |
|---|---|---|---|---|---|
| 5 | 122 / 111 | 1.3k / 4.1k | | 50 / 44 | |
| 10 | 211 / 176 | 10.3k / 17.1k | | 97 / 78 | |
| 15 | 300 / 244 | 33.1k / 42.2k | 70.6k / 55.7k | 115 / 112 | 3.0k / 3.8k |
| 19 | 404 / 293 | 56.3k / 66.8k | 113k / 82.5k | 146 / 134 | 7.5k / 8.7k |
| 22 | 492 / 382 | 76.4k (71.1k/12.3k) / 82.5k (77.5k/8.6k) | 145k / 110k | 141 / 129 | 14.4k / 13.4k |

- **Seats at the stop** (metal income, army, extractors at 15:00):

  | seat | income | army | extractors at 15:00 |
  |---|---|---|---|
  | t5 | 165 | 17.8k | 28 |
  | t11 | 167 | 18.1k | 39 |
  | t10 | 86 | 19.8k | 18 |
  | t15 | 86 | 8.2k | 18 |
  | t7 | 82 | 13.1k | 10 |
  | t2 | 77 | 2.1k | 19 |
  | t6 | 66 | 20.3k | 27 |
  | t1 | 45 | 9.1k | 14 |
  | t12 | 42 | 20.8k | 18 |
  | t0 | 33 | 9.4k | 11 |
  | t14 | 25 | 8.7k | 9 |
  | t9 | 20 | 8.2k | 8 |
  | t4 | 17 | 6.5k | 4 |
  | t3 | 12 | 5.0k | 2 |
  | t8 | 10 | 2.5k | 2 |
  | t13 | 3 | 0 | 0 |

  The spread is the game: two seats played near a player's economy, and four played none.
- **Banked metal at the stop:** t5 8.0k of 8.1k, t11 5.7k, t15 4.4k of 4.5k, t7 3.2k, t2 2.2k of 2.2k, t0 2.2k of
  2.2k, t12 2.3k of 2.3k.
- **Energy at 1** with metal banked: t10 (1 of 3,975) and t15 (1 of 2,655).
- t13 had build power 300, 0 used, and 992 of 1,000 metal banked all game.
- Against the players (t0, from swing.py), below on everything from 1:00:
  - 5:00: metal income 14.0 vs 24.5, extractors 6 vs 12, army 150 vs 817;
  - 10:00: 23.2 vs 51.5, 11 vs 24, 540 vs 2,803;
  - 15:00: 25.2 vs 58.2, 11 vs 25.5, 2,874 vs 5,011;
  - 22:00: 32.5 vs 66.8, 13 vs 25.5; the army was above them from 20:00 (8,494 vs 6,372).

  t0 held 11 extractors from 10:00 to 18:00 while the winners held 24-26.

### Builds and variety (whole game)

- **Armada, 52 kinds** (top):
  - Pawn 297, Radar Tower 259, Wind 221, Sentry 168, Solar 168, Extractor 135, Stormbringer 108, Banshee 107, Stout 102;
  - Construction Aircraft 59, Advanced Solar 52, Converter 51, Blitz 47, Twilight 47, Mace 35, Lazarus 31,
    Centurion 28, Beamer 24, Welder 18;
  - also Mauser 8, Umbra 8, Pit Bull 8, Fusion 3, Juno 1, Shredder 1.
- **Cortex, 48 kinds** (top):
  - Radar Tower 241, Grunt 224, Shuriken 183, Wind 158, Whirlwind 110, Extractor 106, Pounder 104, Solar 101;
  - Exploiter 67, Valiant 66, Incisor 65, Guard 61, Thug 42, Graverobber 32, Twin Guard 23, Dragon's Maw 20,
    Quaker 20, Goon 14, Halberd 11, Hailstorm 6.
- **Per seat, the leading kind shows each seat's own plan:**

  | seat | leading kinds |
  |---|---|
  | t0 | air (Banshee 31) |
  | t1 | Stout 25, Stormbringer 17 |
  | t2 | Solar 46, Sentry 38 |
  | t3 | radar 99 |
  | t4 | radar 101, Blitz 39 |
  | t5 | Pawn 63, Stout 46, Twilight 39 |
  | t6 | Pawn 135 |
  | t7 | Pawn 79, Welder 18 |
  | t8 | radar 105 |
  | t9 | Valiant 41 |
  | t10 | Shuriken 66, Pounder 31, Whirlwind 28 |
  | t11 | Whirlwind 47, Exploiter 20 |
  | t12 | Grunt 145, Shuriken 86 |
  | t13 | nothing |
  | t14 | radar 78, Grunt 46 |
  | t15 | Exploiter 40, Grunt 32 |

- **Jammers:** only t5, with 8 Umbras from 17:50. Each walked with an army group (`[ANV-JAMMER] f=32128 #31256 walks
  with #22427 of 73`). Cortex logged `[ANV-JAM]` 11 times: kills by units it could not see near an Umbra
  (`armjam#31256 hid corveng killed by unseen`).
- **None built on either side:** Metal or Energy Storage, static AA, T3.
- **Radar spam (the largest build fault):** 500 Radar Towers.
  - They came from `[ANV-DECIDE] below nothing: armrad@... v=-138 ... carried out: armrad@... v=-138`: the job is
    carried out at a negative value (417 armrad and 200 corrad by 13:00).
  - The spammers are the seats without an economy (t3, t4, t8, t14). `[ANV-COVER] radars=` at 15:00: t4 83, t8 70,
    t3 59.

### Stances, raids and builders fleeing

- Looks over the game:

  | stance | looks |
  |---|---|
  | intercept | 9,985 |
  | defend | 5,247 |
  | attack | 373 |
  | raid | 301 |
  | retreat | 28 |

- **572 stance changes; 368 of them reversed within 30 s.** By seat: t2 78/49, t1 52/37, t4 49/35, t8 39/31.
- t0's flag: a third of its looks or more changed in 5 minutes (19:00: 31 changes in 60 looks).
- **Raid parties:** 218 sent, 88 killed, 214 ended. t0's flag: 8 of 12 parties beaten where they stood.
- **Builders fled:** 2,259 `[ANV-SAFE]` leave against 1,318 stay; t0's flag counts 143 retreat orders against 56
  kept at work.
- **Guard posts held more units than the body:** at 20:20, t0 had 36 at posts and 1 in the body.
- **No repair:** `rep_hp=0` in every seat flagged, with 36-63% of build power used.
- `[ANV-STUCK]`: 124 lines in all. t5 had 32, t9 20, t7 15, t4 12.
  - t13's commander stood at (11504,8671) all game: the extractors at (11184,8128) and (11392,8160) and the Aircraft
    Plant at (11352,8480) were `out of reach ... reach=177`.

## 4. Faults by metal, largest first

Metal lost by kind, from each seat's tape (`E 10` unit destroyed, with the unit's def and metal cost from the tape's
own answers). The tape counts 39.5k Armada and 26.0k Cortex. That is more than the harness `lost_m` (14.4k and 13.4k),
because the tape also counts frames destroyed while being built and units reclaimed. The order is what matters here.

- **Armada lost** Pawn 5,940 (110), Stormbringer 5,850 (39), Construction Aircraft 2,860 (26), Banshee 2,835 (21),
  Juno 2,560 (4), Blitz 2,200 (20), Extractor 2,050 (41), Twilight 1,800 (9), Lazarus 1,430 (11), Advanced Solar
  1,400 (4), Beamer 1,330 (7), Sentry 1,020 (12).
- **Cortex lost** Incisor 3,360 (28), Exploiter 2,880 (12), Extractor 2,000 (40), Valiant 1,752 (24), Shuriken 1,740
  (30), Advanced Solar 1,110 (3), Solar 1,050 (7), Graverobber 1,040 (8), Thug 980 (7), Grunt 946 (22), Dragon's Maw
  870 (3), Radar Tower 840 (14).
- By seat (tape, metal): t5 9.7k, t6 6.9k, t15 6.1k, t12 5.8k, t1 5.2k, t11 4.8k, t0 4.8k; t13 lost nothing (it had
  nothing).

The faults, largest first:

1. **Seats that never played.**
   - t13 is a whole seat lost: no lab, no extractor, 0 build power used for 22 minutes. Its commander was stuck by
     `out of reach` on every site near its start.
   - t3, t4 and t8 held 2-4 extractors and 10-17 income all game, against the players' 25 extractors. Their metal
     went into radar towers.
   - Against t5's and t11's ~165 income, that is about 600 metal a second of income these four seats never had.
2. **Jobs carried out at a negative value.** 500 radar towers, plus winds, Sentries and converters from the same
   `below nothing` path. A radar tower is cheap, but the build power and the walks were the dead seats' whole game.
3. **Armada's bombers and Banshees** traded badly: Stormbringer 5.9k and Banshee 2.8k lost. Armada built 108
   Stormbringers and 107 Banshees, against Cortex's 66 Valiants. Cortex's Valiant losses were 1.8k.
   - Air builders: 26 Construction Aircraft, 2.9k.
   - Juno: 4 lost for 2.6k; the Juno is 640 metal on the tape.
4. **Pawns: 110 lost for 5.9k.** Armada made 297 Pawns, the most of any kind, the same fault as v1a34 (Pawns into
   Sumos/Arbiters).
5. **Extractors: 81 lost** (Armada 41 plus 9 Twilights, Cortex 40), across 15,232 intercept and defend looks.
6. **Performance** (section 2): `army.raidp` is the part that made the game unplayable past 16:00.

## 5. Sight gaps (what each side knew against the truth)

| time | what | known | truth | share |
|---|---|---|---|---|
| 12:00 | Armada's `enemyArmyKnown` | ~11.4k | Cortex army 26k | 44% |
| 12:00 | Cortex's `enemyArmyKnown` | ~10k | Armada army 19k | 53% |
| 22:00 | Armada's `enemyArmyKnown` (t0-t7) | 45.9-50.1k | Cortex army 82.5k | 56-61% |
| 22:00 | Cortex's `enemyArmyKnown` (t8-t15) | 53.2-54.8k | Armada army 76.4k | 70-72% |

- t0's flag: it reckoned their army smaller than it was by 1.5x or more on 271 of 979 looks; the worst was 4,624
  against 10,268 at 8:20.
- **Class:** in a player's sight and radar, for the part within radar. 500 radar towers did not close the gap, so the
  gap is the army out of sight (deep in their half), which a player would infer from the income shown and the clock,
  not see. Nothing new was found that a player has and Anarvā is blind to. The jammer kills (`killed by unseen`) were
  read correctly as hidden.
