# Replay view: the commander's extractors against the first raiders (Hooked 1.1.1, 2026-12-02)

Question: why do 1v1 winners keep taking extractors with the commander after the enemy lab is up, when any raider
outruns the commander? Measured on the three 1v1 replays on Hooked 1.1.1 in `runs/replays.db` (all three have the deep
capture), then checked on every 1v1 replay with a deep capture (17 games, 12 maps). Read-only analysis: `d_unit`,
`d_pos`, `d_dmg`, `d_state.mm` (each extractor's metal made per second), `d_cmd` in `runs/replays_deep.db`; `stats` in
`runs/replays.db`; `tools/replay_view.py build`. Scripts were scratch only.

Note on the context: rs264-rs267 were played on **Comet Catcher Remake 1.8** (`runs/rs267/g00/_script.txt`), not
Hooked. The library has 3 Comet Catcher 1v1 replays but none with the deep capture (no death times), so this view is on
Hooked plus the 17-game deep set. `tools/vs_winners.py --map "Hooked 1.1.1"` with no run prints only "no games".

## The map

Hooked 1.1.1 is 3072 x 2048 with 6 metal spots (`d_spot`): two rich corners, (32..80, 2000..2016) and (2992..3024,
48..112), at **5.2 M/s** per extractor, and four middle spots (1096..1168 / 1904..2048, 688..784 / 1312..1424) at
**2.0 M/s**. An extractor costs 50 M / 500 E and 6 s of commander build (1800 / 300 BP), so it **pays its metal back in
25 s (middle) or 10 s (corner)**. Energy is tidal; a plateau (height ~200) lies between the sea-level corners, and both
winners' and losers' commanders went to the middle or the enemy side early (heavy transport drops in f644 and f2b2).

## Per game, first 6 minutes

### f644ae6a (2026-09-19_08-16-54-464) - epienriz (Armada, won) vs [AMADO]sakura (Armada units, lost)

1. Winner's extractors (no constructors at all before 6:00; `stats.builders` = 1):
   - commander, start 0:03, done 0:09, corner (32,2016), 159 from start. Died 4:40 to a Banshee (armkam). Lived 271 s,
     made **1410 M** (28x its cost).
   - commander, done 4:46 at the other corner (3024,64), 3421 from start, after the heavy transport carried the
     commander across (2:20-2:40, `d_pos` height 200-300). Alive at 6:00, 382 M.
   - Paired: a Sentry (armllt) at (64,1888), 132 from the corner extractor, done 1:03.
2. Loser's first raider: Rover (armfav) u8 done 0:40, second Rover u11 0:48 (Vehicle Plant done 0:32). Path: middle at
   1:00, the winner's west flank (214,620) at 2:00, then **(171,1432) from 3:20 to 4:20, ~460 from the Sentry, just
   outside its 430 range** (Rover range 180). u11 killed the radar (416,1776) at 3:34. The first enemy in range of the
   extractor was a Banshee at 3:27 (air plant done 3:02). The Banshees killed the Sentry at 4:17 and the solars at
   4:30-4:38, then the extractor at 4:40 (first hit 4:18, 22 s to kill). The Rover entered range only at 4:37, after
   the Sentry was gone. Both Rovers died at 6:00-6:01 to the winner's commander.
3. Winner's commander at the raid: 2933 from the extractor, on the enemy side building a forward Vehicle Plant
   (2640,912, done 3:03), Sentry, solars, AA; it did not come back. It took the far corner instead (4:46).
4. Extractors alive / lost (cumulative), winner | loser: 1:00 1/0 | 1/0; 2:00 1/0 | 1/0; 3:00 1/0 | 1/0; 4:00 1/0 |
   4/0; 5:00 1/1 | 2/2; 6:00 1/1 | 2/2. (The loser's two commander extractors died 4:11 and 4:34 to the winner's
   Shellshockers (armart) from the forward plant.)

### f2b2c46a (2026-10-06_08-36-02-251) - thompha (Cortex, won) vs ComDelivery (Armada, lost)

1. Winner's extractors:
   - commander, start 1:26, done 1:32 at (1168,752), 1478 from start (the commander walked to the middle first: Tidal
     at 0:27, Bot Lab at 0:38-0:54, both ~1000 out). Alive to the end; 536 M by 6:00.
   - constructor (Construction Bot), done 1:39 at (1168,1312); alive to the end, 521 M by 6:00.
   - constructor, done 5:14 at (1904,752); alive past 6:00 (died 9:45 to the commander's death blast).
   - No tower by the extractors; Sentries (corllt) at (1696-1760,1200-1408) from 2:47 guard the lab.
2. Loser's first raider: none from a lab until a Tick (armflea) at 3:40, from a Bot Lab the loser's commander put up at
   the winner's abandoned start (2464,1440). The loser's first raider was **its commander**, dropped by a heavy
   transport (2:20): it D-gunned the winner's Bot Lab (2:23), two Grunts and two Tidals. The Ticks went onto the
   plateau, killed a Storm (corstorm, 4:27) and a radar (4:39), and **never came within range of a winner extractor
   before 6:00**.
3. Winner's commander: ~660 from the commander extractor from 3:20 on, at (1666,1186), building; never needed.
4. Winner | loser: 1:00 0/0 | 1/0; 2:00 2/0 | 1/0; 3:00 2/0 | 1/0; 4:00 2/0 | 0/1; 5:00 2/0 | 0/1; 6:00 3/0 | 1/1.
   The loser's corner extractor (commander, 0:09) died 3:40 to the winner's Storm (rocket bot, range 475) after 211 s
   (1097 M); the loser's Sentry at (128,1680), 350 from it, was outranged and died later (4:27). The loser's commander
   was 2343 away, at the winner's side.

### 1415ee6a (2026-11-06_17-57-40-647) - TM_SlickLikeVik (Armada, won, skill 54.6) vs [MADO]draintic (Armada, lost)

1. Winner's extractors:
   - commander, start 0:14, done 0:20 at (2048,1344), 413 from start. Died 6:55 to Ticks; 340 s and **680 M** by 6:00.
   - constructor, done 2:54, corner (2992,112): died 7:01 to Ticks; 966 M by 6:00.
   - commander, start 3:44, done 3:50 at (1104,688), **490 from the loser's start**, while the commander was pushing
     into the loser's base (it reclaimed / D-gunned the loser's Bot Lab and solars at 2:51-3:05). Sentries at
     (944,592) done 4:10 and (960,736) done 4:28, 148-177 from it. Died 5:30 to a Rocketeer; lived 100 s, **200 M** (4x).
   - constructors, done 5:52 (1936,784, alive) and 5:57 (1168,1328, died 6:40 to the same Rocketeer).
2. Loser's first raider: Tick (armflea) u10 done 0:50 (Bot Lab done 0:45). It went to the middle (1145-1212, 675-938)
   at 1:00-2:15, never came near an extractor (closest winner extractor ~1000 away), and died at 2:23 to a Warrior
   (armwar) - the winner's lab made two Warriors (1:35, 1:58) right after its first constructor. The first Rocketeer
   (armrock, done 1:23) killed a Tidal at 1:49 and died to the commander's D-gun at 2:50. The second Rocketeer (done
   2:17, range 475 > the Sentry's 430) kited the forward cluster: Sentries 4:52 and 5:17, solar 5:23, the commander
   extractor at 5:30 (first hit 5:19, 11 s), the constructor's extractor at 6:40. From 4:24 a second loser lab at
   (160,1728) made a Tick every ~4-6 s; they killed the corner and first extractors at 6:55-7:01.
3. Winner's commander: at 5:19 it was 419 from the forward extractor, walking home; it had left at 4:24 to build Tidals
   and an energy store at (1512-1560, 888-1048) and kept building (`d_cmd` 264-322 s: build armtide x4, armestor,
   GUARD); it did not turn back. At 6:45 (first extractor hit) it was 1677 away on the plateau.
4. Winner | loser: 1:00 1/0 | 1/0; 2:00 1/0 | 1/0; 3:00 2/0 | 1/1; 4:00 3/0 | 1/1; 5:00 3/0 | 1/1; 6:00 4/1 | 1/1.

## Hooked, summed

- The winners' commanders built **5 extractors** before 6:00 (epienriz 2, thompha 1, SlickLikeVik 2). **2 were lost
  before 6:00** (4:40 after 271 s, 5:30 after 100 s). Lives to death or 6:00: 271, 74, 268, 340, 100 s. Metal made:
  1410, 382, 536, 680, 200 = **3208 M against 250 M cost (12.8x)**; the lost ones made 28x and 4x their cost first.
- No first raider (Rover, Tick, Tick) killed a winner's commander extractor. What killed them: a Banshee after the
  Sentry fell (f644), a Rocketeer that outranges the Sentry (1415ee), later massed Ticks (1415ee, 6:55). Time from
  the enemy's first fighter to the first enemy in range of a winner commander extractor: 2:47 (f644), none by 6:00
  (f2b2), 4:31 (1415ee). The raider could have driven there in ~11-14 s (Tick 132 elmo/s from (880,560) to
  (2048,1344); Rover 168 elmo/s).
- When it came, the winner's commander was 419-2933 away and did not walk back.
- Pairing: 2 of the 3 winners put Sentries by a commander extractor (f644 at 132; 1415ee two at 148-177). Against
  Rover (180) / Tick (140) / Grunt (215) the Sentry (430, 75 dmg / 0.5 s vs a 60-105 hp raider) holds outright: the
  Rover waited at ~460 for a minute (3:20-4:20) and went in only after air removed the Sentry. Only units that
  outrange it (Rocketeer/Storm 475, Shellshocker 710, Banshee) killed guarded extractors.

## The whole deep 1v1 set (17 games, 12 maps; same scripts)

| commander's extractors started <= 6:00 | n | lost before 6:00 | life to death or 6:00, median (q1) | metal made / cost, median | total made vs cost |
|---|---|---|---|---|---|
| winners | 57 | 8 (14%) | 257 s (104) | 11.8x | 27904 vs 2850 |
| winners, started after the enemy's first fighter | 25 | 2 (8%) | 102 s (61) | 5.2x | 7104 vs 1250 |
| ... with a tower in reach | 14 | 1 | 102 s | 4.9x (min 1.7x) | |
| ... without | 11 | 1 | 105 s | 5.2x | |
| losers | 56 | 15 (27%) | 217 s (85) | 9.4x | 24836 vs 2800 |
| losers, after the enemy's first fighter | 23 | 7 (30%) | 72 s | 2.9x | |

- Of the winners' 57 commander extractors only **13 (23%) had any enemy fighter in weapon range before 6:00**, a
  median **91 s** after the later of (extractor done, enemy's first fighter done); min 2 s (Angel Crossing 9ec6016b,
  [MADO]maratus, extractor done 4:44, Grunt at 4:46, dead 4:49: the only one that made less than its cost, 16 M).
- Of the 8 lost, 7 made more than their cost first (median life 147 s): e.g. Eye of Horus a398046b Aqo, extractor
  done 0:30, Tick in range 1:33, dead 1:38 (196 M, 3.9x); Death Valley 943e036b BM_akumar6, done 0:10 / 0:17, Rovers
  2:17 / 3:18, dead 2:26 / 3:22 (258 / 351 M); Pinewood 54bc046b PRO_Jamerz, a Cortex bomber (corshad) at 3:07.
- Commander distance at the first hit, winners: 166-4292 (Hooked 419, 1677, 2933; Pinewood 4107-4292; Death Valley
  263-341; Hades Ponds 182-190). Winners do not keep the commander by the cluster; they lose an extractor now and then.
- Losers build as many commander extractors and lose more of them, but still make 9.4x their cost: extractor survival
  is not what separates winners from losers here.

## The reason

1. **An extractor is a 25-second investment** (10 s on Hooked's corners): it returns its 50 M long before a raid
   usually reaches it. The measured life of a winner's commander extractor is a median 257 s (102 s even when built
   after the enemy's first fighter exists); only 1 of 57 died before paying back.
2. **"A raider can be there" is not "a raider is there".** The enemy's first fighters have many targets and go where
   they are sent: the middle, Tidals, radar, a lab, the commander (f644 Rover took the radar; 1415ee Tick and Rocketeer
   went for the middle and a Tidal; f2b2 Ticks the plateau). The first contact with a winner's commander extractor came
   minutes after the raider existed (f644 2:47, 1415ee 4:31, f2b2 not by 6:00; set median 91 s, 77% none by 6:00),
   though a Tick could drive there in ~11 s.
3. **The loss is bounded, the gain is not.** A lost extractor costs 50 M (and a rebuild); not building it forfeits
   the whole stream. The commander is never asked to hold it: winners were 166-4292 away when it was hit and kept
   building. Its defence, when the spot is on a raid route, is a Sentry that outranges the cheap raiders, or the lab's
   first fighters (1415ee Warriors killed the first Tick at 2:23) - not the commander's presence.

## What it implies for the spot value (econ.rs, `mex:` value)

In rs267 (`mex:armmex@1176,3336 ... kept=0/936 safe=1 held=0.00 back=10 won=0.35 ... arr=42 raid=1.0`) the value
reads the spot as lost from the earliest moment a raider *could* arrive (`safe` = ready + distance / fastest raider)
and then held at the fight share (`held`), which is 0 because `holds_spot` drops the commander and there is no army.
The replays say:

- `held` answers "if a raid comes, who wins" - the right question for what happens after contact, not for whether
  and when contact comes. The kept time should be the expected time until a raid actually reaches this spot (the
  enemy's raiders as seen or forecast, how many of our other targets lie nearer to them on their way, the fighters and
  towers on that way), not the earliest possible arrival of the fastest raider their lab could make.
- The commander's failing `holds_spot` should only remove the commander from the force at the spot (it does in
  `fighters_in_time`); it should not make the spot worth nothing. The income before the loss (`rate x (T_loss - done)`)
  is kept whoever holds it, and is ~10x the cost in the replays.
- What is at stake on loss is the extractor's cost and its rebuild, set against a 25 s payback: a spot is worth taking
  whenever the expected time to its loss exceeds the build plus cost / rate.
- A tower whose reach exceeds the raid's (Sentry 430 vs Tick 140 / Rover 180 / Grunt 215) holds against that raid
  outright; only outranging units (475+ or air) take a tower-guarded extractor (f644, 1415ee). The `pair` term should
  read held_t ~1 against short-range raiders.

Sets: Hooked f644ae6a5ebc16ad2db3ce3483138b9e, f2b2c46a64d19917213c79024c4d6fca, 1415ee6a015a94dcc48de1e7be3bc5e7; the
deep 1v1 set adds 0e4afa6a (Faster Than Light), 54bc046b (Pinewood Derby), 6241036b (Canis River), 92b7056b (Hades
Ponds), 943e036b (Death Valley), 978fde6a (Mithril Mountain), 9ec6016b (Angel Crossing), a398046b (Eye of Horus),
c5b7046b (Otago), cb84056b (Devil's Postpiles), d4e9046b (Isidis crack). Lives are to death or 6:00; metal made is
`d_state.mm` (max) x life.
