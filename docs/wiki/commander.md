# The commander

[Back to the tree](index.md)

The commander is a builder: it picks jobs by the same search as every constructor ([builders.md](builders.md),
[order-search.md](order-search.md)) and is protected by the same [safety](safety-retreat.md) check. What is specific to it
is on this page.

## Where it starts

Chosen before the game by `choose_start` ([start.md](start.md)).

## The D-gun (`dgun`, `dgun_saves`, `dgun_worth` in mod.rs)

**When:** every slow update, after safety and before the builders (mod.rs:1683). Only when our commander is finished,
its D-gun has reloaded since the last shot (`dgun_at`), and the energy store holds the shot's cost.
**Chooses:** which enemy in sight to fire at, or none.
**Options:** every enemy in sight within the weapon's range.

```
took(unit) = min(D-gun damage on its armour / its hp, 1) x its value      (the part of it one shot takes)
the shot runs along the line from the commander to the target, to the weapon's range, and hits everything within its
area of that line (rs135: four Energy Converters, two Solars and a Radar Tower of ours died in the same second)
a unit is in the area at its surface: its radius, or for a building half its footprint diagonal (rs173, rs187)
kills = sum of took() over enemies in sight within the area of that line, less what the commander's other weapons take
        of the target in a reload (its underwater laser counts only under water)
saves = what the shot saves of the commander (`dgun_saves`), below
gain = kills + saves
ours = sum of the share taken x (price + an extractor's metal over H) over our units within it, now or where their velocity has them when the shot passes, and any
       within the area round the commander's own body (rs140: Construction Bot #167 died to our commander 19 frames
       after the shot; rs187: the Bot Lab beside it took 4954)
cost = energy cost / energy per metal
v    = gain - ours - cost
```

All of it is in bare metal. The shot is set against the commander's other task at the jobs' prices (`v x pM`), theirs.

**What it saves:** the fight of every foe in reach of the commander (in sight or on radar) against its other weapons, which
kill them one after another: the hp that costs, without the shot and with it.

- The commander wins both ways: its own worth x the share of its hp the shot spares.
- It loses without the shot and wins with it: the game (`at_stake` at bare metal), less the hp it still spends.
- It loses both ways: the shot's share of their fire x the game, if the shots the store still pays for win the fight
  together with it; nothing if they don't.

Why (v1a88): each foe's share of the commander's hp was the same share of the whole game, and ours counted at its price. At
f=13380 three Blitzes the laser was beating read 2,822 against 461 for our last extractor and a Solar, and both died to the
shot. At f=31320 one Centurion read 2,307 against ten Construction Bots at 1,502, and seven died.

**Tie-break:** the best `v > 0`, first strictly better in the order enemies are iterated (a deterministic map, see
[init.md](init.md)).
**Action:** `manual_fire` at the target; `dgun_at` = now.
**Until it leaves** the shot is weighed again at each slow look, on the line from where both stand now and on the one a look later
(`shot_lines`): worth nothing on either, or the target out of reach, and the order is taken back (`off`). v1a170 f=7260: ordered at
a Pawn 258 away, the commander walked after it for 48 frames and shot through our own Vehicle Plant. In all recorded games 123 of
our own died within 4 s of one of 2,249 such orders, eight of them labs.
**Log:** `[ANV-DGUN] f= at <name>#id v= gain= ours= cost= saves=`; `[ANV-DGUN] f= off #id from=(x,z)`; `[ANV-DGUN] f= over #id`: no foe
left in its reach, the Commander given back to the economy (`give_back`), whose round picks for it at the next pass (v1a179).
**Not seen by it:** our army's fire on the foes round the commander (a fight it would win with help reads as lost); the time
the order takes to reach the commander (30-35 frames in v1a88: the line is judged where all stand now); enemies on radar only as targets, and enemies out of sight on the line (see [open-gaps.md](open-gaps.md)).

## What its life is worth (`at_stake`, econ.rs:1178)

Every unit is priced at the jobs' prices (`priced`, econ.rs:1171: `cost_m x pM + cost_e x pE`; rs247: at its bare metal
a Construction Bot's rest read 90 against a stake of 1406126 at pM=86.8). Under deathmode `com` (the default) a
side falls with its last Commander. Ours is the game while no ally's Commander is alive (`com_last`: 1v1, FFA, the last of a
team; always under `own_com`), and then its stake is

```
stake = max(priced(commander), priced(everything we own) + (m_inc x pM + e_inc x pE) x H)
```

(rs073: it went 1700 out for an extractor on `risk=0`, priced at its own 2500 metal, and its death lost the game at
17:21; rs244: with its energy left out the stake read 7800 while the middle's Tidal read 32465). Under any other
deathmode, and while an ally's Commander stands, it is its own priced value. Until 2026-12-27 each of four Commanders was priced
as the game: `com_risk` to 228,508 in v1a192, 9,195 since.

### Its hold (`com_hold`, econ.rs:1209)

`hold = share(our home mix against their mix, the bound of their army we can't rule out)`: cover saves the commander only
as far as it holds (rs243: the army beside a site in the middle, 216 against 691, made the walk there read
`com_risk=101`; it died there at 4:51 to six Grunts and two Thuds).

### Three things its risk no longer counts (v1a170, 8 minutes idle with every job priced below nothing)

- **Home is not safe by being home:** against a raid we have not seen, home holds as far as what stands there beats it
  (`cover_holds`), not surely. Staying had read 0 against 39,270 for a job beside it.
- **The raid is charged once:** `jobs/mex.rs` charged the commander's extractor again for the raid `com_risk` already held.
- **Their commander comes by a chance, not surely** (`com_comes` in est/raid.rs): from how long it has stayed away against the
  job's seconds, and whether it was ever nearer our home than theirs; whole where its gun already reaches the place.

Closed on v1a167, 168, 170 (`com_close.py --log`): true over priced 0.67 before, 1.10 after. Too hopeful still in v1a168: twelve
trips priced 0.08 of the stake truly cost 0.64.

### Its jobs (`com_risk`, econ.rs:1221; applied in `jobs()` at econ.rs:2592-2612)

For every non-extractor job of the commander:

```
cover    = every army member at `hold`, home at 1, and our finished labs and armed buildings at 1 (rs247: home as
           one point, the commander 150 from it at our own lab read caught, com_risk=251327); while their armed units
           stand in reach of home, home and what stands in that fight hold at our share there (ours in that circle
           against theirs), not 1 (vs106 f=59400-60660: staying at a home under fire read no risk, every walk off it
           read caught, and the commander died standing at its start)
reach(q) = min(ready + distance from enemy_home / raider speed, foe_reach(q))
caught(q, r) = min over cover of 1 - (1 - min(walk back / max(r, walk back), 1)) x its hold
on_way   = max over the engine's path points w of exposure(reach(w), t at w) x caught(w) x (1 - alone(w))
           alone(w) = the commander's share alone against raid_by(w, t) (rs204: it died on its third trip up the only
           path past their base, the army's share read for it)
at site  = (1 - max(hold, alone)) x exposure(reach, busy) x caught(site), alone against raid_by by the job's end
           (rs247: one Rascal-class raider 1.4 s off kept it from a Sentry at our base it would have won alone)
risk     = stake x max(at site, on_way)
```

`exposure` is the share of the job's time spent after the enemy can be there.

That is for the raid in sight. For the raid **not** in sight, `exposure` is replaced by the chance it is met (`raid_met`,
est/raid.rs): the ground the commander sweeps with its sight in the seconds they can be there, over the ground they can be on
(round where one was last seen, its walk since; the whole map for one never seen). `raid_by` says who *can* be there; priced
as all of them there, everywhere at once, it read 0.63 of the stake against 0.05 true (`com_close.py`, 20 memory games).

What a job is charged is that risk less `stay`: the same risk for standing where the commander is for the same seconds
(the walk there plus the job), since idling is a choice too (`com_risk_rel`; the picks, the reclaim walk and the
assists all read it). A job that takes the commander home is then worth the safety it buys. Charged in full, a commander
out in the middle read every home job as the walk's risk alone and stayed there idle (gate18 f=13846, 7:41: a Solar at
home `com_risk=199949 way=0.56`, every job below zero, metal full 6:00-16:00). Note `[com_risk= stay= way= pts=]`.
rs075 (it died picking a radar and a lab 2200-2700 out, neither carrying any risk), rs077 (`com_risk=4821` 460 from home
with no enemy within 2570, before reach used the raid's approach).

### Its extractors (jobs/mex.rs:11-236)

An extractor job carries its own terms ([builders.md](builders.md)); for the commander:

- **The commander's lead.** `other = other_builder_at(spot)` (econ.rs:1965): when another builder can first be there,
  a constructor we have or the first one our lab makes. The commander's extractor is worth only the income it brings
  forward of that: `lead = clamp(other - travel - build, 0, left)`,
  `kept = min(kept x lead / left + con_build_secs x rest x share, kept)`, where `rest` is the open spots' metal after
  this one over its own (each spot after moves forward by the constructor's build it saves), and `paid = 0` (its cost
  is paid whoever builds it). rs171: counted over the whole horizon the corner extractor read 16067 against the lab's
  3967 and the lab went up in the corner; rs172: counted for this spot alone the middle read `kept=24/1580`; the winner
  1415ee6a's commander took the middle at 0:20.
- **The paired tower** (est/hold.rs:96-138). For a spot not under their tower and not held (`held < 1`) with a raid
  coming, each armed tower the commander builds is weighed: `held_t` (the spot held with the tower), `kept_t` (held at
  the bare share until the tower stands, at `held_t` after), its cost `tower value x (1 + (1 - held_t))` (its metal and
  the part the raid kills). The best `extra = gain x (kept_t - kept) - cost > 0` is taken: the job's busy time adds the
  tower's build, its value less the tower's metal, and the note shows `pair=<name> held_t=`. The Hooked winner
  1415ee6a put two Sentries by each raided extractor within seconds (3:50 then 4:10 and 4:28; 7:27 then by 7:46); rs262
  held one extractor 20 of 29 minutes with the best spot at `held=0.00`.
- **Kept, then left.** `share = kept / left` is read from the chosen option, with its tower when paired, for the lead,
  the spots moved forward and the rebuild (rs268 f=630: the pair `armllt held_t=0.99` read `kept=3/1835`, the commander
  built no extractor all game).
- **Its hold out there.** `held_b = spot_held` against `raid_by` over the time it is out: walk there, build, walk home
  (rs249 0:36: their whole army at once held it at its home share before their first lab was up; rs075 late in a game).
- **Risk** = `stake x max((1 - held_b) x raid_comes(reach, travel + build), met)`, `met` the spot's own record. Risk and
  idle time go back to metal (`/ pM`) before the price, or pM counts twice (rs269 f=6285: `risk=2058` against 1352 metal
  kept, every free middle spot below zero).

### Elsewhere

- **`foe_reach(p)`** (econ.rs:1628): seconds before an armed mobile enemy in sight or on radar now (their commander
  included) can have `p` in reach, less its position uncertainty. Only those seen now: one remembered long ago may be
  anywhere and soon covers the base itself (rs076: every commander job read `com_risk=23379` from 10:55).
- **Fire on the way** (`route_fire`, econ.rs:2689; applied at econ.rs:2617-2642): a job whose walk crosses an enemy
  tower's reach loses the stake when the damage on the way reaches its health, else its priced value x damage / health
  (rs111: sent to a Tidal Generator past a Guard, it died at 5:01).
- **Holding a spot** (`holds_spot`, est/hold.rs:130): in `fighters_in_time` and the retake the commander counts only
  against raiders that can't open its reach while it walks there; a faster one sees it coming, leaves and comes back
  (rs263 f=2550: `armck=14.9` over `armham=4.4` at 1:25, three Construction Bots before a second fighter).
- **`lab_held`** (est/hold.rs:293) counts it walking from home, not from where it weighs the job.
- **The cloak on a leave**: worth everything we own x the share lost on the walk ([safety-retreat.md](safety-retreat.md)).
- **The army's intercept**: a raider on it is worth all we own ([army.md](army.md)).

## In a fight (safety)

Safety ([safety-retreat.md](safety-retreat.md)) has three terms for the commander alone:

- **A fight nothing needs must pay its hp** (econ.rs:3677-3690). With nothing of ours under fire, the fight is the
  commander's own choice: taken only if what it kills, at pM, is worth more than `min(taken / hp, 1) x stake` (rs246
  f=21060-22399: `taken=1630` of 2931 for one tower in their half read as won, and it walked on at 1410 hp to die).
- **It finishes their only commander.** Where a stand would give no order in a fight it loses, it goes for their only
  commander if that one is in sight and dies by our weapons before ours does, the walk into reach included (`finishes`;
  v1a167: theirs walked off at 7% health while ours stood without an order until dead). **Log:** `finish=#id`.
- **It leaves home-ward** (econ.rs:3875-3932). Every cover (each army member, home, the point straight off the foes, and
  home under fire as no cover) is priced `min(fire on the walk / hp, 1) x stake + com_risk along the path`, and the
  cheapest is taken (rs246 f=20430: with raiders at our base the only leave left was straight off them, into their half;
  it fought a tower for 55% of its hp and died). **Log:** `[ANV-SAFE] ... cover=[home:shot (x,z):price ...]`.

## Their commander

- Learned from the lobby's faction (`their_com`, `commander_of` mod.rs:617), or when seen (`learn_commander`,
  mod.rs:692).
- Its start: from the best-reply chain over their box ([start.md](start.md)); its memory is reset when the spot is seen
  empty ([sight.md](sight.md)).
- In `raid_by`, never seen, it walks its start route (`their_com_route`, place to place) and is free to walk from its
  last place after (rs167, rs224) ([raid-model.md](raid-model.md)).
- In the army: part of every guard, and an attack target worth all they own under deathmode com, taken at their start
  while unseen (rs117, rs142; [army.md](army.md)). That prize counts only when the fight kills it (`razed >= 1`,
  army.rs:4206): a commander left wounded is repaired and takes nothing (rs255 f=10350: `com=1 taken=4031 loss=838
  keep=0.01 razed=0.02`, the army went out and lost 15 for 3 Grunts).
- Its clock sets when their first lab and fighter can be out (`their_first`, [raid-model.md](raid-model.md)).

**Citations:** rs073, rs075, rs076, rs077, rs111, rs117, rs135, rs140, rs142, rs167, rs171, rs172, rs173, rs187, rs204,
rs224, rs243, rs244, rs246, rs247, rs249, rs255, rs262, rs263, rs268, rs269; winner 1415ee6a (TM_SlickLikeVik, Hooked);
owner 2026-11-30 (cloak).

```mermaid
flowchart TD
    Eco["prices pM pE and income"] --> Stake["at_stake: all we own plus income over H"]
    Army["home mix against their army bound"] --> Hold["com_hold"]
    Raid["raid_by and foe_reach"] --> Risk["com_risk: at site and on the way"]
    Stake --> Risk
    Hold --> Risk
    Cover["cover: army, home, labs, towers"] --> Risk
    Risk --> Jobs["its non-extractor jobs"]
    Stake --> Mex["its extractors: lead, paired tower, held_b"]
    Raid --> Mex
    Fire["route_fire past their towers"] --> Jobs
    Jobs --> Pick["job pick and order search"]
    Mex --> Pick
    Pick --> LogPick["log ANV-PICK with com_risk and pair"]
    Stake --> Safe["safety: fight must pay its hp, leave home-ward"]
    Risk --> Safe
    Safe --> LogSafe["log ANV-SAFE cover="]
    Energy["energy store and reload"] --> Dgun["dgun: gain less ours less cost"]
    Dgun --> LogDgun["log ANV-DGUN"]
    LogPick --> Eco
    click Raid "#raid-model"
    click Army "#army"
    click Pick "#builders"
    click Safe "#safety-retreat"
```
