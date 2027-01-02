# Towers

[Back to the tree](index.md)

Towers (Sentry, Guard, Twin Guard, Dragon's Claw and other armed buildings) make no decisions of their own: the engine
aims and fires them. Whether and where to build one is a builder job in `jobs()` (jobs/tower.rs:16-437), valued like any
other job and ranked in the same list ([builders.md](builders.md)). An extractor job can also be weighed with a tower
beside it (the pair, below).

```mermaid
flowchart TD
    paths["Their raid paths to our buildings"] --> cands["Candidate sites"]
    frames["Our frames of this tower"] --> cands
    builds["Our unarmed buildings"] --> cands
    cands --> raid["Raid that can stand there"]
    raid --> behind["What lies behind the site"]
    behind --> have["Our hold: towers, fighters in time, guards"]
    have --> gain["Gain of this tower"]
    alt["Lab fighters for the same metal"] --> value["Value of the best site"]
    gain --> value
    value --> site["Site within half its range"]
    site --> exp["Exposure while it goes up"]
    exp --> pick["Tower job in the list"]
    pick --> builders["Builder pick"]
    builders --> frames
    click raid "#raid-model"
    click paths "#raid-model"
    click builders "#builders"
```

## Options (jobs/tower.rs:48-185)

Each armed building the builder can make, at candidate points spaced a tower's half-reach (range / 2) apart:

- frames of this tower already started (the job there is what is left of it; rs087, rs140);
- every finished unarmed building of ours: with the extractors alone, the base's Solars were never a site (rs214: Incisors
  and a Leveler killed 9 of them and then the commander);
- points on our side of each `raid_paths` path (est/raid.rs:635; their raider's engine path from their base to each
  building), each a half-reach from every site already in: spaced along each path alone, 731 sites were priced for every
  builder (rs265).

The site is the frame itself when the point is a frame; else it is searched within range / 2 of the point (`site`,
site.rs:627; jobs/tower.rs:463-469).

**Citations:** owner 2026-11-30 ("an impenetrable line of combined llts and units ... catch the fish in a net"); Hooked
winners 1415ee6a (a Sentry at (1696,1104) at 0:31, standing all game), f2b2c46a (three at the base mouth by 3:11, a Guard
and a Twin Guard at the middle by 3:02); rs135, rs136 (Incisors and their commander walked that ground unopposed).

## Value (per candidate point; the best point is kept; jobs/tower.rs:190-462)

```
raid    = the first raid that can stand there (raid_first_memo), or, when the tower is up only after it, the raid
          standing there then (raid_then), asked once at the later time; before any raider is known, their mix (rs060)
behind  = our finished buildings whose raid way passes the site within the tower's reach (raid_ways, behind,
          econ.rs:8341; cached per site in behind_cache)
worth   = sum over those buildings of (value + (metal + energy / ev) x left)      (rs214)
hp      = their health;   t_kill = min(hp / raid dps, H)     (how long what stands there lasts; rs186)
have    = our towers behind it in reach, other frames of this tower in reach, other armed buildings framed or ordered in
          reach by other builders (armed_up, rs156), and the fighters that hold this site and arrive within t_kill
          (each fighter holds only the candidate it reaches first, rs137)
guard   = with no fighter of ours but the commander: our lab's first fighters, if they arrive by raid arrival + t_kill
          (guards_by, econ.rs:1987; rs158, rs161, rs170)
raid    behind the front (raid_aimed: their army goes where it has the most lead, the other sites get none of it): the
          living raiders that have hit a building or constructor of ours on our side (raiders_hit), by kind   (v1a32),
          as large as one pack of them (`packs`: two are of one when both can fire on what stands between them; v1a272)
q       = (raiders that hit ours and we killed before they razed anything + 1) / (raiders that hit ours + 1)   (`RaidersHit`; 1 before any hit)
fixed   = have without the fighters: the towers and armed frames in reach only
held    = q x share(have, raid) + (1 - q) x share(fixed, raid)        (rs138, v1a32)
gain    = max(q x share(have + tower, raid) + (1 - q) x share(fixed + tower, raid) - held, 0)   (rs185, v1a32)
          our fighters count at the share of such raiders we have caught: a fighter that never met a raider holds
          nothing against the next one, a tower does
cost    = tower value x (1 - progress of an own frame here)
alt     = the lab's best fighters for the same metal (n = cost x displaced / fighter value, displaced = the part of the
          cost the metal store can't pay): out after their build at the lab's power plus the walk; if they are there by
          max(raid arrival + t_kill, travel + build), what they would hold: max(worth x (q x share_alt + (1 - q) x share(fixed) - held) - cost x
          displaced, 0); else 0     (rs185: 37 towers while the lab stood short of metal)
group   = the count n of towers that pays best per tower (tower_group, v1a192): gain and alt are worked out for n of them,
          gain x (1 - (n - 1) x step / time left), step = max(build, tower metal / metal income) as they go up one after
          another; under n = worth / cost. One alone against all that can come adds next to nothing (v1a192: 0.01 to 0.03)
v       = (worth x gain - n x cost - alt) / n, and the job is the next one of the group
at the best point's site:
exp     = exposure(foe_reach, travel + build)
lost    = tower value x (1 - held) x exp
v       = v - guards x exp - lost       (rs092)
v, face = x price (the extractor's metal price, econ.rs:2376-2379)
from    = raid arrival there: the tower holds nothing before a raid can come (rs151, rs153)
```

Each hit and each such raider's death logs `[ANV-HITB] f= <raider> #id hit <ours> at (x,z): raiders that hit ours=
killed= live=` (mod.rs, `on_damaged` / `on_enemy_destroyed`) and counts as spot news, so the sites are weighed again.
v1a32 before: 1,121 tower sites weighed, 2 above 0 (`bare=0 held=1.000` behind the front while Grunt #19409 killed 4
extractors, a Radar, a Solar and two constructors); replayed with this: 21 of 22 offers above 0.

**Note:** `[group= worth= have= with= en= bare= q= fixed=held/won guard= covers= frame= enw= alt=/n/out/by at=x,z exp= lost= from=]`.
**Citations:** rs060, rs062, rs087, rs092, rs137, rs138, rs140, rs151, rs153, rs156, rs158, rs161, rs170, rs185, rs186,
rs214, rs265.

## The tower beside an extractor (est/hold.rs:96-138)

The extractor job weighs each armed building its builder can make as a pair: the spot is held at its bare share until
the tower stands, at the share with the tower (`held_t`) after. The pair is taken when `gain x (kept_t - kept)` beats
`tower value x (1 + (1 - held_t))` (its metal and the part the raid kills); its build is added to the job's time, and the
note shows `pair=<name> held_t=` ([builders.md](builders.md#extractor-econrs2223-2511)). A player who takes a spot the
raid comes to puts a tower by it within seconds (Hooked winner 1415ee6a: extractor (1104,688) at 3:50, Sentries at 4:10
and 4:28; rs262, rs268).

## Towers in other decisions

- `tower_covers(p, b)` (est/raid.rs:78): whether a seen tower of theirs reaches `p`. An extractor job there is read as lost
  at once and until that tower dies (`tw=1`, `held=0`, `won=0`).
- Safety counts our towers covering a builder or the nearest foe (rs073, rs119; [safety-retreat.md](safety-retreat.md)).
- The army's attack counts their towers on the way and around a target ([army.md](army.md)).
- Their towers: a site under one is lost at once (rs133, rs144); a builder's walk through one is priced (`route_fire`,
  econ.rs:2689, rs111).
- An unseen tower that shoots us is placed as a ghost ([sight.md](sight.md)).
- A building going up or coming down marks the stretch of each raid path it can change, walked again alone, and clears
  the `behind` caches (`forget_ground`; [raid-model.md](raid-model.md)).
