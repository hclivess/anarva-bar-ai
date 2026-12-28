# The front line

[Wiki index](index.md) · code: `core-rs/src/brain/line.rs`, the front choice in `army.rs` · log: `[ANV-LINE]`, and the
`(line=` entries of `[ANV-ARMY] ... [held ...]`

Owner, 2026-12-26: "guarding chokepoints is done with a line of units" / "this constructor protection can be generalized as
a continuous line on the front line consisting of either units or units and turrets" / "that way you only protect the
frontline and that includes every unit and building behind it".

## Why

Before it each army defended a place of its own: one of its team's extractors or its start. In v1a141 (Pinewood Derby)
100 of 151 enemy ground fighters first crossed x=2200 through one gap about 200 wide (z 1000-1200), and 63 of the 151
met no fighter of ours within 600. A team's main body is mostly 1-6 units, so no team can hold such a gap alone, and none
counted the allies who could have stood there with it.

## How the line is worked out (`Brain::line_up`, `stretches`, `closed`)

1. **What is protected:** every building of ours and of our allies, in squares as wide as a fighter covers.
2. **Their ways:** the walk from each of their starts to each such square, for the ground kind they field most of.
3. **Where a way counts:** from where it first comes beside something of ours, on to its end, and only on our side (nearer a
   start of ours than of theirs). The line stands in front of the outermost building, not out on the open map.
4. **The stretches:** the place that the ways to the most metal go through is taken first (the most forward of equals), then
   the most of what is left, until every way is met. Each way belongs to one stretch. The buildings behind a stretch count in
   full, once: they are lost by any one way left open.
5. **The ways round** (`start::ways_round`): from each start of theirs, the walks that stay out of reach of every stretch so far.
   Stretches are added on those, on our side only, until no such way is left. What stands already isn't moved. In v1a189 (Angel
   Crossing) 338 of their fighters came round by the left corner, where the shortest walks had put 1-8 of 132-208 ways.
   A place is added only out of reach of every stretch before it, which ends the search. A start of theirs on ground cut off from
   ours has no way round (both missing, v1a191 froze at 7:43).

A gap gives one stretch and an open map several. Nothing in the code says which map has passages.

Every allied team works this out alone from the same facts and gets the same places, as with the metal spots
([decision-chain.md](decision-chain.md)). What a stretch is *worth* may differ a little (an extractor counts what it still brings).
It is worked out again only when a square gains its first building or loses its first one, a start of theirs is found, or
their commonest kind changes, and at most once in 10 s. The kind of ours it is drawn for stays while one of it is fielded:
read afresh, the line jumped between (1672,1672) and (3192,1656) (v1a141 replayed).

## Who stands on it

Each stretch is weighed in the army's front choice beside our own extractors, labs and start ([army.md](army.md), *Defend*):
worth x what we add x what is left of the horizon after the walk, less what we would lose there.

- What stands there already: our towers, allies' towers, and the allied fighters who are there now.
- **Which allies count:** those standing there now, whatever they do; of the rest only the free ones (`come_by`, `comes_free`):
  a fighter on a hunt or at a post doesn't come. Those ordered to that very stretch (`bound_there`) count as standing there once
  they can be there, so the nearest army holds it and another adds only what is missing. Counted all, the allies were told 3,542 strong where their bodies were 422 (v1a147, 5:00-10:00).
- **What we add** (`line::part`): what we and the allies who can come as soon as we win together, over what stands there
  already, and of that our part by strength. A stretch the allies hold already draws nobody; one that none can hold alone
  is worth something to each of the four. Counted as there already, the others left each army 0.01-0.04 of the fight and all
  stayed home (v1a141 replayed).
- An army under fire weighs the fight with the allies who can fire on the same foes before it is dead. Weighed alone, each
  of the four went home from a fight the four would win.
- The formation faces where the foe's way comes from there, not their base.
- **What it meets there** (`line::meets`, `m=`): the foes that can walk there in the time, that no other front or stretch is
  nearer to, and that haven't been out of sight for longer than that walk takes. A stretch where they are as strong as we and
  the allies near is refused. Until 2026-12-26 every foe that could get there counted at every stretch: 511 of 748 were
  refused though what came was weaker (v1a144, v1a145). It errs low, so some are held that a stronger foe comes to.

## An ally's base already broken into

A foe that is past the line and nearest to a building of an ally's (`breached`: an extractor or the start) counts at that
ally's front, not at our own nearest extractor, and that front is weighed beside ours and the stretches (`/ally` in the
`[ANV-ARMY]` line's `held` list). Where a building of ours is nearer, it stays ours. In v1a192 T0's army walked past the attackers of its
allies' side to a quiet extractor (19:13). Replayed to 27:00 the effect is small: an ally's front was listed in 135 of the
army's looks and chosen in 21. A front too strong for one army alone is still refused, though two together would win it.

From that front the foe walks on to the others, ours and our allies' alike (`both_fronts`, `walks_on`; `/o=` in the list), up to
what its fire can destroy before the body answers it (`/k=`), as from a front of ours. Counted without it, the ally's burning base was told
1,050-2,400 against up to 34,389 for an empty stretch (v1a195 24:45). The foes standing there count as met (`/m=`).

**One time for every place** (`answer_time`): what a foe razes and how far it walks on are counted over the mean of the body's walks to all
the places weighed. Each place used to be timed by our own walk to it, and the walk on by the whole horizon, so the farther a place, the
more there was to save there. In v1a206 at 23:56 T1's army left T3's falling base for an extractor 144 s away: 2,908 of worth, and 162,004
"walked on to". Not modelled: what falls before we arrive (the fire told is 5 to 10 times too high to take off: every gun counts as in
range all the time), so a place that is lost before we get there still reads as worth going to.

## The military terms, and what they are here

Read in FM 3-90 *Tactics*, the 2001 edition ([archive.org](https://archive.org/download/MManuals/Fm3-90Tactics.pdf));
a 2023 edition replaces it. In our own words:

| Term | Meaning | Here |
|---|---|---|
| FLOT, forward line of own troops | where our foremost fighters are | where the armies on the stretches stand |
| FEBA, forward edge of the battle area (8-13) | how far forward most of the force is placed in defence; covering forces go beyond it | the line itself |
| Security area | ground ahead of the line, with a small force to warn and delay | scouts, and escorts ahead of constructors |
| Avenue of approach (8-12) | a way the enemy can come. Borders between units shouldn't split one | each way belongs to one stretch, and the ways round it get their own |
| Battle position (8-14) | a place to defend, turned to the way the enemy comes | a stretch, with `from` |
| Mutual support (8-11) | positions that can help each other | allies who can come as soon as we |
| Economy of force (5-74) | few where little comes, to have many where it matters | what we add, over what stands there |
| Reserve | a force kept back for a breakthrough | **missing** |

## Known limits

- Allies' constructors on the way to a site aren't behind the line until the building's frame stands.
- An ally's fighter on a hunt is counted as one who could come.
- Only a main body on `defend` stands on the line. Posts and hunts are apart, and there is no reserve.
- A stretch where nothing of theirs has been seen is worth nothing to an army yet (`k=0`), so an empty corner isn't taken early.
- An open map gets many stretches (Salt Reef 9 for 5 at the median, v1a165 replayed), and an army picks one.
- Towers aren't placed on the stretches yet, and escorts still pick their own place.
- Ways of what flies, floats or hovers aren't in it: one move type at a time.
- The enemy's ways are the shortest walks, not the ways they were seen to take.
