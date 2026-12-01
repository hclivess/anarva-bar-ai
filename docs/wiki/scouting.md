# Scouting

[Back to the tree](index.md)

A player looks at the opponent's base when what they do not know moves more than the look costs. Anarvā does this two
ways: a lab makes a scout ([labs.md](labs.md#scout-133-rs100-rs101)), or one army member is sent (`scout`, army.rs:1056,
called from `army_tick` every second).

## What a look is worth (`look_value`, army.rs:508)

```
look = min(unplaced_m, army metal + our metal income x meet)
```

- `unplaced_m`: the metal they earned that nothing seen accounts for: start metal + their estimated income so far, less
  their buildings seen, their builders seen or killed, their fighters seen and killed ([army.md](army.md#their-army-enemy_ctx-armyrs331)).
- Capped at the metal the decisions it informs move: the army, plus what we spend in one crossing of their fastest raider
  (rs101: capped at the army alone, the look was worth 0 while we had none, and the lab never made a scout).

`member_look_cost` (army.rs:526): the metal-seconds the cheapest army member ties up to reach their base; a lab scout is
made only when it is cheaper than that ([labs.md](labs.md)).

## Sending a member (army.rs ~1150-1250)

**When:** no scout is out.
**Chooses:** which member and where.
**Options:** members that are not away (hunting) or posted, with speed and sight.

**Where** (per member, by its sight `los`):

- **No lab of theirs seen:** their base is at one of the starts they may have taken (`their_starts`, valued at the
  start pick). Starts already looked at (within the look's radius plus their commander's build distance) are out. Of
  the rest, the one whose look rules out the most start value (every start within `los + build distance`) per second
  of travel (rs100, rs101: the starts are near equal in value, and the likeliest alone walked the scout from one empty
  spot to the next).
- **A lab seen:** `enemy_home` when not yet looked at; else the point of their start box, on a grid of step `2 x los`,
  not looked at, nearest `enemy_home`.

**Not down a road a scout died on** (rs123): a death point is on the way when going by it is no longer than the way
itself plus `2 x los` (ground path length by the member's move type). A death point stops counting once we know more of
their economy than when it fell.

**Which member:** the least `value x travel time`.
**Sent when** the guessed metal (`unplaced_m`) is more than the member's value.
**Log:** `[ANV-SCOUT] f= send <name>#id to (x,z) t= cost= guessed= seen= looked=` (army.rs:1245).

## While it goes

- Each time it has moved one sight past the last mark, the ground it stands on is marked looked at.
- **Arrived or stopped:** within its sight of the target, or its queue is empty once the order can have arrived
  (`order_delay`, rs093): the spot is marked, it rejoins the body.
  `[ANV-SCOUT] f= end #id at (x,z) d= los= seen=` (army.rs:1107).
- **Dead on the way:** the trail it walked counts as looked at, not the target (rs100); its death point is kept.
  `[ANV-SCOUT] f= end #id dead at (x,z) on the way to (x,z) seen= trail=` (army.rs:1085).

## Reset

A lab of theirs seen with more lab metal than at the last reset means their base is found or moved: the looked-at
points and death points are cleared (rs099: an outlying extractor cleared the looks and seven scouts died in turn at the
same spot).

## What sight feeds

What the scout sees updates enemy memory, `refine_enemy_home`, their income estimate and the army's estimate
([sight.md](sight.md), [army.md](army.md)).

**Citations:** #133, rs093, rs099, rs100, rs101, rs123.
