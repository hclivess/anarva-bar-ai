# The army

[Back to the tree](index.md)

Every armed mobile non-builder that finishes joins the army (`on_finished`). The army is commanded by `army_tick`
(army.rs:1252), every second (2 slow updates). The force model it reads is also what values every fighter a lab makes
([labs.md](labs.md#fighter-batch-rs081-rs082-rs087-rs092-rs093)) and the stakes of every extractor and tower.

## The force model (army.rs:76-775)

### Strength and share

- `Force { dps, hp }`; `strength = sqrt(dps x hp)` (army.rs:76).
- `share(a, b) = a^2 / (a^2 + b^2)`, and 0.5 when both are 0 (army.rs:83). A force twice as strong ends the fight with
  sqrt(3)/2 of itself.
- `stakes_of` (army.rs:94): `2 x inc x H`, `inc` = max(our metal income, our commander's make): both economies' income over
  the horizon, theirs taken as ours while unseen.
- `dps_vs(a, mix)` (army.rs:193): a's dps against a mix, each target weighted by its health, times `in_reach`.
- `in_reach(a, t)` (army.rs:213): the share of its life `a` fires at `t`: an outranged unit walks the range gap under
  fire first (rs064: Pawns ranked over Hammers and Warriors and about 30 died to Pounders and Brutes).
- `group_spacing` (army.rs:230): the median distance from each mobile unit to its nearest mobile neighbour, ours and theirs
  in sight, squared; area damage over a group uses it (`defs.spacing`).

### The two mixes

- `enemy_mix` (army.rs:121): the armed mobile non-builders of theirs we know of, by kind and count. Before any is seen:
  every tier-1 fighter of their faction that flies or can reach us by ground, **once each**.
- `our_mix` (army.rs:147): our army members; with none, each fighter our labs can make once; with no lab, each fighter
  the labs our commander can build would make (rs030-032: with no army, share(0,0) made no lab worth building).

### Their army (`enemy_ctx`, army.rs:331)

Taken once per frame (rs099: rebuilt per spot it slowed the game until the engine stopped the AI).

```
shown   = metal of their fighters seen and still remembered
dead    = metal of their army we killed
up      = their quickest lab's build time at their commander's power
cap     = labs seen (at least 1) x lab build power x the best metal per build second of their tier-1 fighters
made    = cap x max(now + meet - up, 0)
rate    = (shown + dead) / (now - up)     when anything was seen, else cap      (rs124: 43 metal of fighters by 7:00)
budget  = min(shown + rate x meet, max(made - dead, shown))
scaled  = enemy_mix scaled so its metal is the budget
unplaced = max(start metal + their income so far - their buildings seen - their builders seen or killed - shown - dead, 0)
unknown_m = max(max(budget, seen metal) - metal of their fighters in sight or on radar now, 0)
```

The enemy force is the stronger of the seen units and the scaled budget (`enemy_force_vs`, army.rs:291). Each of their
units fires on our army when it can hurt it, else on our buildings (`force_on`, army.rs:308; rs087: Thunderbirds read
Cortex vehicles as no force). Not mirrored from our own spending (rs124: the mirror read 1129 at 7:00 against a real 43;
rs125). Towers are counted where they stand, not in the mix (rs091).

**Note** (`prior_note`, in `[ANV-ARMY]` and `[ANV-FAC]`): `[inc= earned= static= builders= shown= dead= rate= cap= made=
budget= unplaced= ... mix name xN(dps= hp= c=),...]`.

### Meeting and our army then

- `meet_secs` (army.rs:540): distance home-enemy_home / their fastest tier-1 ground raider's speed.
- `our_force_met` (army.rs:570): our army now plus what our labs add by `meet`, at the rate our labs have made fighters
  so far (fighter metal out, alive or dead, over the time since our first lab), capped by our income x meet, spread over
  our mix (rs048, rs050). Cached per frame.

### What fighters are worth

- `force_value(d, n, their_metal)` (army.rs:648): `stakes x (share(ours_met + n of d, met) - share(ours_met, base)) +
  raid_value(d, n)`. The enemy answers with the same metal (`answer`, army.rs:749): it goes into whichever of their tier-1
  fighters makes them strongest against our army with or without the new units; their existing force is taken against
  the army with the new units in it (rs078: area damage on a bigger clump).
- `fighter_value(d)` (army.rs:640): `force_value(d, 1, its own value)`.
- `raid_value(d, n)` (army.rs:677): with raiders of theirs in sight on our side, the stake of our standing buildings
  (value + what they make over H, an extractor at its spot's metal) x the change in our share against those raiders when
  n of d join the army (rs052: a Pawn read 0.009 of its cost while two Incisors took 8 extractors; rs053).

## The army tick (`army_tick`, army.rs:1252)

**Order:** prune the dead; spacing; [hunt](#hunt-detachments-armyrs775) (fast members run raiders down);
[scout](scouting.md); then the body decides, in a loop that peels off posts and skipped raiders and decides again for the
rest.

**Inputs per pass:** `c` = the body's centre, `speed` = its slowest member, `ours` = its force against `enemy_mix`,
`army_m` = its metal, `our_range` = its shortest ground range; `unseen` = the enemy force less the fighters seen;
`meet`; `standing_m` = our buildings' metal; `their_army_m` = max(budget metal, seen metal).

### guard_from(p, t, from)

What can be at `p` by the time we arrive (`t`): every armed enemy remembered (their commander included, rs117) whose reach
plus its walk in `t` plus its position uncertainty covers `p`; an unseen one counts for the share of its disc that reaches
`p` (`(near/u)^2`, rs041). Plus the unseen part of their army that is fast enough to come from their base by then, each
kind by its share of their army's value (rs033, rs072). With `from` (where the units stand otherwise), only what reaches
`p` and not `from` is added.

`base_loss(t) = min(their dps x max(2t - meet, 0), standing_m)`: what their army can destroy at home while ours is out.

### The options, the best value per second wins

All are compared on one scale: metal per second of the trip. The first strictly better candidate replaces the best.

1. **Attack** (rs045, rs076, rs115, rs117, rs142). Candidates: every enemy building (and armed immobile unit) we know of,
   and their commander when deathmode is com (at its last seen place, else at `enemy_home`; unseen, it is added to the
   guard).
   ```
   t        = distance / speed
   gs       = strength of guard(at, t) + towers whose reach crosses the line to the target
   keep     = 1 - (gs / ours)^2                       (none kept: skipped)
   approach = sum over towers on the way or at the target of their dps x (their range - our range) / speed
   loss     = army_m x (1 - sqrt(keep)) + army_m x min(approach / our hp, 1)
   taken    = value of their buildings under the target's covering tower (at least the target's own);
              their commander: all their buildings + their army + itself
   killed   = their_army_m x the guard's hp share of their army          (0 for their commander)
   home_lost = min((their dps - the guard's dps) x max(2t - meet, 0), standing_m)
   v        = (taken + killed - loss - home_lost) / t
   ```
2. **Intercept** (rs041, rs044, rs045, rs051, rs056, rs123, rs144). For each armed mobile ground enemy on our side of the
   midline (not already covered this tick), for each building of ours, unarmed builder, and our commander (deathmode com)
   it can hurt: skip if we arrive after it kills it (`t >= t_kill`, `t_kill` = its walk into reach + hp / its dps).
   ```
   w     = 1, or (reach / u)^2 for an unseen raider (the share of its disc that reaches in time)
   keep  = 1 - (guard(o, t) / ours)^2
   catch = the raider's value when it is slower than the body, else 0
   lost  = the building's value; our commander: all we own + it
   v     = (lost + catch) x w x keep / t_kill
   ```
   For the chosen one, the `save` for a detachment: a raider slower than us and in sight is hunted where it is, for what
   it kills at its rate over H (at least the building, at most all we have standing; rs063, rs065, rs089); a faster or
   unseen one is met at the building, for the buildings it reaches around it (rs071); our commander is met where it
   stands, and the save is everything.
3. **Raid an unseen spot** (rs057). For each metal spot nearer `enemy_home` than `home` with no known building of theirs:
   ```
   share = our extractors / their side's spots (at most 1)     (they expand as we do)
   t_c   = their best constructor's walk from their base + their cheapest extractor's build time
   worth = share x min(seconds since we looked / t_c, 1) x the extractor's value
   loss  = army_m x (1 - sqrt(keep)) + base_loss(t)
   v     = (worth - loss) / t
   ```
4. **Retreat** comes first if the force here beats ours: `here` = guard(c, 0) plus the **hidden** shooter: the unseen
   damage taken in the last second within the body's spread, as that many of their tier-1 ground fighter that outranges
   our shortest sight (else their longest range) (rs058: unseen Wolverines took 60 Pawns to 27 in 7 s). `here > ours`:
   move home.
5. **Defend** when nothing is worth going for: the front is our extractor or extractor claim (a constructor's job) nearest
   `enemy_home` that is not under an enemy tower's reach and where the guard by the time we are there is weaker than ours
   (rs068, rs078, rs123); home when none.

### Detachments: post or skip (army.rs ~1880-1960)

On an intercept, members are added nearest first (only those that arrive before `t_kill`). Each added unit lowers the
loss `l = metal x (1 - sqrt(1 - (gs/a)^2))` (`gs` = guard_from the body's place, rs094); adding stops when one more cuts the
loss by less than it is worth in the body over the hold (`fighter_value / H x t_kill`).

- **Post** when the loss is finite, `save > loss + held`, and not all members are needed: the picked go to the post, the
  raider is covered, the rest decide again. `[ANV-POST] f= #raider at (x,z) n= of N save= loss= held= gs= t_kill=`
  (army.rs:1935).
- **Skip** when no member reaches in time or the save does not pay: the raider is covered (left to the base) and the body
  decides again (rs061, rs067). `[ANV-SKIP] f= #raider at (x,z) n= of N save= loss= held= gs= t_kill=` (army.rs:1949).
- Otherwise all are needed and pay: the whole body intercepts.

### Giving the order

A new order is sent only when the target moved by more than the body's travel in 2 slow updates, or the mode changed:
`move` on a retreat, `fight` otherwise. While unchanged, members with an empty queue get the body's fight order. Posted
members go to their post; a member leaving a post rejoins the body.

**Log** (every tick, kept or changed; rs091): `[ANV-ARMY] f= <mode>[ kept] (x,z) n= spacing= ours= enemy= unseen=
unknown_m= here= hit= <prior_note> meet= att= n_att= [why] second=` (army.rs:1985). `att` is the best attack value whether
taken or not (rs055), `n_att` the number of attack candidates; `why` is the chosen option's inputs:
attack `[com= taken= killed= loss= home_lost= army_m= keep= approach= t=]`, intercept `[raider= seen= v= save= t= t_kill=
w= keep=]`, raid `[v= worth= share= since= t_c= loss= t=]`. `second` is the runner-up's value.

## Hunt: detachments (army.rs:775)

Raiders the body cannot catch are run down by members faster than them (rs046: one Grunt killed 4 extractors alone).

- **Ends** when the hunter or raider is gone, the raider leaves sight and radar, or it is back on their side:
  `[ANV-HUNT] f= end #hunter on #raider <hunter dead|raider dead|raider gone from sight|raider lost|raider home>`
  (army.rs:803; rs054).
- **Targets:** every armed or builder mobile ground enemy in sight or on radar on our side, not already hunted (rs090: a
  Rezzer raising our dead).
- **Hunters:** free members (not away, not on a hunt) faster than the raider, nearest first, added one at a time until a
  set pays:
  ```
  t     = farthest hunter's distance / (slowest hunter's speed - raider's speed)
  skip if t > the raider's run to the midline           (rs050: t=689 s after an Instigator)
  them  = what of theirs can reach the raider by t (unseen: share of its disc)
  skip if our strength <= theirs
  loss  = hunters' metal x (1 - sqrt(1 - (b/a)^2)) + our units hurt by the hunters' blasts until it dies (rs084)
  saved = the raider's value + our buildings it would kill in t, nearest first (run + hp/dps each)
          + spots it denies: the metal of each spot in its reach x the best extractor we have or could build x the time it has stayed (rs108)
  hunt when saved > loss
  ```
  `[ANV-HUNT] f= <name> #raider at (x,z) n= saved= loss= t= us= them= stayed=` (army.rs:1020). Each hunter gets a
  `fight` at the raider's current place every tick.

## Their commander and ours in the army

- Their commander is in every guard (it builds, but it is armed; rs117) and is an attack target worth all they own under
  deathmode com (rs142). Unseen, it is taken at their start.
- Our commander is not an army member. It is a target the army intercepts for (rs144), and the army is cover for it in
  [safety](safety-retreat.md).

**Citations:** rs030-rs033, rs036, rs041, rs044-rs046, rs048, rs050-rs058, rs061, rs063-rs065, rs067, rs068, rs071, rs072,
rs076, rs078, rs084, rs087, rs089-rs091, rs094, rs099, rs108, rs115, rs117, rs123-rs125, rs142, rs144.
