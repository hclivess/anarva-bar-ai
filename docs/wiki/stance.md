# The stance, reworked (2026-12-17)

> History: `brain/stance.rs` left the build with the reset of 12-19 (eb31df2) and was deleted on 2026-12-21. The army
> (`brain/army.rs`) decides the fights; its hunts, posts and intercepts write `[ANV-STANCE]` and `[ANV-SENT]` for the fight gates.

## Why it is replaced

The owner, 2026-12-17, after his 3v3 on Lavender Bender v2 (`runs/h3v3a`):

- "you cannot just put your army on top of your center base and expect to win, you need to make more maneuvers"
- "normally a player would walk forward with like 5 thugs"
- "you just wait until you are destroyed"
- "you need to rework the stance bullshit" / "completely"
- "map size matters a lot in this. the smaller the map the faster you should move"

What the old stance did (`army_loop`, about 3,500 lines):

- It moved one body with one mode (attack, raid, intercept, defend, retreat).
- It weighed every attack against what could defend the target. That defence included the *estimated, unseen* part of
  their army, which it placed at every target it could walk to in time.
- It charged every attack with that same whole army razing our base while ours was away.
- Nothing passed. In the 3v3, team 5 logged `att=-` on every round but one, with `gs_min=11254 ... more=5126`: it
  needed 5,126 more strength than it had before any target counted. The three Anarvās held `defend` or `intercept` all
  game, on their base centre, while their builders died in the open.

## What a player does instead

A player:

- walks forward with what they have;
- looks at what they see;
- fights where they win;
- steps back where they lose;
- comes home when they see a raid at home.

The unknown is found by walking into it with the option to step back, not assumed everywhere. A short map makes every
walk short, so the same weighing moves sooner and more often.

## The decision, one round for the whole army

All of it is one decision over the side's one army budget (CLAUDE.md, *One brain*). It is made on an event: a member
added or lost, an enemy seen or lost, a group arrived, a hit from the unseen.

1. **Groups.** Our army members are grouped by where they stand: one within the group's spacing of another is in its
   group. Each group has its force (dps, hp), its slowest speed and its centre.
2. **The local fight at a place.** Against a group arriving at a place in `t` seconds, the place holds:
   - their armed units seen or on radar, and those remembered, each by the share of its possible disc that reaches the
     place by then (as the old `guard_kinds`);
   - their towers whose reach covers it.

   **Not** the estimated unseen army. Square law (`army_exchange`): who wins, and the metal each side loses.
3. **The options for each group**, each valued in metal per second of its walk (on the ground) plus its fight:
   - **strike** a known building or builder of theirs (`kill_worth`) where the local fight is won;
   - **defend**: meet their armed units seen on our ground, for what they would kill of ours before our towers stop them;
   - **fall back** when the local fight where it stands is lost: to the nearest cover (a stronger group of ours, our
     towers), the least walk;
   - **join** the strongest squad when nothing is worth a strike and it is stronger: new units gather on the body,
     never walk at them one at a time (sim canis_od72_1 #6586);
   - **advance**, the strongest squad only, when nothing is worth a strike yet: toward their nearest known building, or their start while none is
     known, along the ground path, as far as the fights seen on the way are won.
4. **One assignment.** The best value per second first. A group whose option needs more than it has takes the nearest
   other group with it, and their forces are summed. Two groups never take two options that need the same force.
5. **Orders only on change.** A member gets a new order only when its group's place moved beyond its reach, or its
   group's option changed. A member idle at its group's place stays: it is there. This ends the churn in the 3v3, where
   one fighter got 13 orders in 1,478 frames at `army.rs:5270`.
   The test is the group's place (`Told::goal`), never the member's slot in the block: groups merge and split as
   members patrol, which deals the slots anew, and a slot test sent a Pawn on their start between a fight-walk and a
   patrol 450 apart every 4-8 s (sim seed_od70_2, #1441, f=11370-12847).
   How a member goes: a fight-walk to the place (it stops to shoot what it meets on the way), a patrol once there, and a
   patrol where it stands when its last fight-walk to the same place made no way. A plain move for a fight-walk the
   engine ended short walked members past what they met; it was taken out (sim od76 against od78: trade 0.559 against
   0.768 on Comet Catcher, 0.404 against 0.480 on Canis River, 8 seeds each). Guns that outreach ours, valued as raids
   with our units counted in what they destroy, made a cheap Gator worth a 59-unit walk and were taken out (od77:
   0.583 against 0.695 on Comet Catcher, 4 seeds).
6. **Logs.** `[ANV-STANCE] f= squad=#lead n= at=(x,z) <act> to=(x,z) [#target] <why>` when a group's option changed
   (`rate= gain= walk= fight= ours= theirs=` for strike and defend, `goal=` for advance, `ahead=` for hold); the
   strongest group's round as `[ANV-ARMY] f= <mode>[ kept] (x,z) n= spacing= ours= enemy= squads= sent=`
   (mode: strike and advance `attack`, defend `intercept`, fall back `retreat`, join and hold `defend`).

## What stays

- Raid parties, hunts and scouts are their own branches; command gives them their units.
- Micro aims in contact.
- Builder safety walks a builder to cover (*Retreat to cover*, [safety-retreat.md](safety-retreat.md)).
