# Scouting

[Back to the tree](index.md)

A player looks at the opponent's base when what they do not know moves more than the look costs. Anarvā does this two
ways: a lab makes a scout ([labs.md](labs.md#scout-133-rs100-rs101)), or one army member is sent (`scout`, army.rs:2162,
called from `army_start`, army.rs:3035, every army tick).

```mermaid
flowchart TD
  Eco["their economy: unplaced metal"] --> Look["look_value"]
  Look --> Lab{"lab scout cheaper than a member?"}
  Lab -->|"yes"| LabScout["a lab makes a scout"]
  Lab -->|"no"| Out{"a scout out?"}
  Out -->|"no"| Spot["spot: a start not looked at, their home or the box grid"]
  Spot --> Road["not down a road a scout died on"]
  Road --> Pick["member: least value x travel time"]
  Pick --> Send{"guessed above its value?"}
  Send -->|"yes"| Go["move_to and ANV-SCOUT send"]
  Out -->|"yes"| Watch{"how is it going?"}
  Watch -->|"dead"| Dead["trail looked, death point kept"]
  Watch -->|"moved too little"| Wedged["ANV-WEDGED: stuck, back to the body"]
  Watch -->|"in sight or stopped"| Arrive["spot looked, ANV-SCOUT end, rejoin"]
  Arrive --> Sight["what it saw: enemy memory and home"]
  Dead --> Sight
  Sight --> Reset{"more lab metal seen?"}
  Reset -->|"yes"| Clear["clear looks and death points"]
  Sight --> Eco
  Clear --> Eco
  click LabScout "#labs"
  click Wedged "#army"
  click Sight "#sight"
  click Eco "#army"
```

## What a look is worth (`look_value`, army.rs:810)

```
look = min(unplaced_m, army metal + our metal income x meet)
```

- `unplaced_m`: the metal they earned that nothing seen accounts for: start metal + their estimated income so far, less
  their buildings seen, their builders seen or killed, their fighters seen and killed
  ([army.md](army.md#their-army-enemy_ctx-armyrs467)).
- Capped at the metal the decisions it informs move: the army, plus what we spend in one crossing of their fastest raider
  (`meet_secs`, army.rs:842; rs101: capped at the army alone, the look was worth 0 while we had none, and the lab never
  made a scout).

`member_look_cost` (army.rs:828): the metal-seconds the cheapest army member with speed and sight ties up to reach their
base (its value x distance / speed; none: no cost can be met). A member whose road a dead scout holds (its verdict in
`scout_roads`) is no look: counted, it outbid the Scout plane of the Aircraft Plant built for that held road, whose first
unit was then a Banshee (sim es28 f=15375 `scout=armpeep:2563/1512`, the `comp` stop). A lab scout is made only when it
is cheaper than that ([labs.md](labs.md)).

## Reset (army.rs:2181)

A lab of theirs seen with more lab metal than at the last reset (`looked_eco`) means their base is found or moved: the
looked-at points and the death points are cleared (rs099: an outlying extractor cleared the looks and seven scouts died in
turn at the same spot). A death point is otherwise kept until one of our units sees it and lives (what killed the scout is
then in sight, or gone), or, for a first death there, once we know more of their buildings than at the death. Dropped
on that alone it held one send at most (gate06: ten scouts dead in turn at (3511-4029, 2001-2120), 33 sent to (8076,72),
none got there), so a second death within a sight of one before is held until sight. Held only by sight, one death closed
every road to their starts for 17 minutes (v1a04: a Tick dead at (5215,1529) at 8:52, no scout until 25:59, through
BARb's tier 2 and tier 3 labs).

## While it goes (army.rs:2186-2284)

- **Dead on the way:** the trail it walked counts as looked at, not the target (rs100); its death point is kept.
  `[ANV-SCOUT] f= end #id dead at (x,z) on the way to (x,z) seen= trail=` (army.rs:2212).
- Each time it has moved one sight past the last mark, the ground it stands on is marked looked at (army.rs:2223).
- Nothing is judged before its order can have arrived (`order_delay`, rs093).
- **Wedged:** not within its sight of the target and moved no more than its speed x the order delay since it was sent:
  it is stuck (`army.stuck`), the target is not marked looked, and it goes back to the body, which gives it orders but
  counts no strength or place for it until it moves again ([army.md](army.md)).
  `[ANV-WEDGED] f= #id <name> at (x,z) moved .. of .. (speed .. x delay ..) from (x,z), .. short of (x,z)`
  (army.rs:2241; rs213: a Centurion wedged by the Bot Lab was sent 33 times and each time added strength the body could
  never bring).
- **Arrived or stopped:** within its sight of the target, or its queue is empty: the spot is marked, it rejoins the body
  with a `fight` to the body's target. `[ANV-SCOUT] f= end #id at (x,z) d= los= seen= labs= [their buildings seen]`
  (army.rs:2264).

## Sending a member (army.rs:2261-2474)

**When:** no scout is out.
**Chooses:** which member and where.
**Options:** members that are not away (hunting), not posted and not wedged, with speed and sight (army.rs:2370).

**Where** (per member, by its sight `los`; the spot closure, army.rs:2316):

- **No lab of theirs seen:** their base is at one of the starts they may have taken (`their_starts`, valued at the
  start pick). Starts already looked at (within the look's radius plus their commander's build distance) are out. Of
  the rest, the one whose look rules out the most start value (every start within `los + build distance`) per second
  of travel (rs100, rs101: the starts are near equal in value, and the likeliest alone walked the scout from one empty
  spot to the next).
- **A lab seen:** `enemy_home` when not yet looked at; else the point of their start box, on a grid of step `2 x los`,
  not looked at, nearest `enemy_home`.

**Not down a road a scout died on** (army.rs:2403; rs123): a death point is on the way when going by it is no longer
than the way itself plus `2 x los` (ground path length by the member's move type).
When the likeliest start's road is held, the member looks at the best of the starts left by the same gain per second
whose road no death point lies on (`scout_alts`; v1a05: one Tick dead at (3975,3136) at 2:24 held the road to (6626,3118)
and no scout went out for 8 minutes while (8076,1522) stood 26 below it in value). Starts within a sight of one found held
share its verdict, so a search walks one road per sight of their box; it is kept per member until the death points
change, the member moves half its sight, or the start found is ruled out (a look only takes starts away, so none found
stays none).

**Which member:** the least `value x travel time` (army.rs:2390).
**Sent when** the guessed metal (`unplaced_m`) is more than that cost (army.rs:2497); it gets a move to the spot and its
start is kept for the wedged test.
**Log:** `[ANV-SCOUT] f= send <name>#id to (x,z) t= cost= guessed= seen= looked=` (army.rs:2510).

## One scouting for the whole side

Allies share their sight, so our AIs scout as one (`Brain::tell_scouts`, `Brain::read_scouts` in team.rs, told as
`Anv_allyScouts`). Each tells its looks and the place its scout is on its way to:

- **Under way:** that place is left to the ally's scout (`look_open`), for as long as it is told.
- **Looks** are taken in once, when first told (`scout_news`), into `looked`.
- **Deaths are not shared.** Shared in v1a130, three teams' first dead held every road of all four (T0, T1 and T3 sent
  nobody after 2:00). A team whose every road is held says so: `[ANV-SCOUT] f= held #id every road held, to (x,z) first, by N dead`.

A row older than `REDECIDE_FRAMES` counts for nothing, so a fallen team holds no place. In v1a129 22 of 37 scouts went where an
ally's was still walking to, and 13 more where an ally had looked. A lab may still buy a scout for a look an ally is making.

## Hunting their commander

With none of their buildings left (deathmode com), `scout` takes the commander hunt's point (`com_hunt`, army.rs) when
no spot of their box is left to look at, and it is sent even when the guessed metal is below the trip's cost: the
commander is the game. Each look is kept with its frame (`army.looked: (place, sight, frame)`); a newer look that
contains an older one replaces it, so the list is bounded by the map's area over the sight. See [army.md](army.md). Where the
commander can be is the set of cells it could have walked into since the looks, from where it was last seen (see
[army.md](army.md), *The commander hunt*).

A lab of theirs seen and since killed still counts as their base found (`bases_found` reads `their_built`): with live labs
alone, the kill of Liduric's only Vehicle Plant at 17:39 sent every scout back to the starts round it to 25:00 (sim
sc25_1).

## What sight feeds

What the scout sees updates enemy memory, `refine_enemy_home`, their income estimate and the army's estimate
([sight.md](sight.md), [army.md](army.md)).

**Citations:** #133, rs093, rs099, rs100, rs101, rs123, rs213.

## What a look is credited with

A look's price is weighed by what the whole side's looks found against what they were told (`[ANV-SCOUT] book=`). A scout is credited
with the enemy buildings first known since it was sent that lay within its own sight of its way (`saw_first`): the lines from where it
left, over the places noted each army tick, to where the engine's event says it died (`scout_fell`; before, one dead inside its first
tick was booked nothing and its death put at (0,0): v1a173 f=1057, 310 metal seen and 0 booked). It is never credited with
what others found meanwhile (v1a159: 11,836 booked to three dead scouts, 2,540 new in their looks).
