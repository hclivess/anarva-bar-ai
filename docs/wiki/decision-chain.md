# The chain of command

Owner, 2026-12-11: "ONE DECISION CHAIN" / "A USER DOESNT HAVE INDEPENDENT 10 DECISION CHAINS" / "DO YOU KNOW THE CONCEPT
OF THE CHAIN OF COMMAND????"

Orders go down one line and reports come up the same line. Nobody gives orders sideways. A clash between two below is
decided by the one above them, never by the two between themselves.

## The ranks

**1. Command (`Brain::command`): one decision for the whole side, made like a player.**
- It reads the reports: the economy, the scouting, the fights and what each pairing did (`Brain::did`).
- It decides the plan: how the income splits between expanding, the army and tech; whether the army attacks, holds or
  defends, and where; which lab kind; when to move up a tier.
- It hands each branch below **what it has**:
  - its units, so every unit of ours belongs to exactly one branch;
  - its share of metal, energy and build power;
  - its goal.
- It runs when a report changes the picture (an event), never on a timer.

**2. The branches: each one works only inside what command gave it.**
- **Economy**: the builders and construction turrets command gave it, and the build share. It decides what each builds,
  in one pass over all of them, against its share. It never touches a unit of another branch.
- **Production**: the labs and the production share. It decides what each lab makes, in one pass over all labs.
- **Army**: the fighters and the goal (attack, hold or defend there). It decides each unit's move and target together,
  one decision per unit. Micro is part of this decision, not a second one.
- **Commander**: our commander is given to one branch at a time (economy, army or defence) by command. The D-gun is
  the army's or the defence's call while it is theirs.

**3. Units: they carry out orders and report.**
- A unit never decides. Idle, finished, hit, seen, died: each is a report up the line.
- Danger is a report too. A builder under fire reports it. Its branch may move it within its own work. Taking it out of
  its branch (to fight, to rescue) is command's decision, which moves the unit to the other branch.

## The rules that keep it one chain

- Every unit has one branch at a time, set only by command. A branch orders only its own units.
- Every order goes out through one place (`Brain::order`), which refuses a branch ordering a unit that is not its own.
  That is the gate: an order from outside the chain is a bug and is logged as one.
- What a branch spends comes from its share. Command sets the shares from the forecast (`sim::State::run`), so the
  branches cannot over-commit the same metal or energy between them.
- Events only update state and mark who must decide again: command, or a branch.

## What it replaces

| Was | Becomes |
|---|---|
| `pick_next` (one builder per frame, each against a stale budget) | Economy: one pass over its builders, against its share |
| `factories` (labs alone on a cached `Eco`) | Production: one pass over its labs, against its share |
| `micro` and `army_loop` both moving the same members | Army: one decision per unit, the move and target together |
| `safety`, `rescue`, `dgun`, `eat`, turret retasks in event handlers | reports up; command moves units between branches; the owning branch orders |
| the tier choice and the plan each spending alone | command: the split and the tier |
| `Brain::take` (c50cb09, a lock between peers) | removed: command assigns, nobody takes |

## Moving over

1. Command with unit ownership and shares, and `Brain::order` refusing orders from outside a unit's branch (logged).
   At first the old parts run behind it, so every sideways order shows in the log.
2. Economy and Production in one pass each, against their shares.
3. Army with micro folded in.
4. Safety, rescue, D-gun and eat turned into reports up, and command's reassignments.
5. `take` and every leftover sideways order removed. A gate fails any order from outside the chain.

## Step 2 in detail: one plan for the side (design, not in `core-rs/src` yet)

Owner, 2026-12-14: "you will never win if every units decides for itself without any plan or overall awareness".

What it replaces: `Brain::plans` holds one plan per builder, each searched alone and at its own time, with the others'
taken as fixed; the plant picks its next unit apart from all of them; the army's share of the metal is in none.

What it costs, measured in memory (sims cal14_1-16, medians) against the 3 same-map 1v1 winners (57d1df6a, 18a2046b,
ea25036b):

| By 5:00 | Ours | Winners |
|---|---|---|
| metal spent, all | 4,130 | 4,462 |
| into the army | 320 | 1,084 |
| constructors made | 7 | 5 |
| extractors | 14.5 | 10 |
| units out of the plant, metal a second, 3:00-5:00 | 4.5-6 | 7-11 |

The same metal is spent. The split is wrong, and the plant works alone while metal lies in store.

The order of the decisions, each on the one before:

1. **The list**: every job of the side, one entry a site, at one price.
2. **The plant's power**: how many builders stand at it. One more while what it adds is worth more than what the side
   loses by its absence, the other builders taking over its jobs (`Brain::side_loss`, first piece, in trial).
3. **What the plant makes**: a constructor only while the list holds work the builders left cannot reach in time.
4. **Who does what**: the rest of the list handed out, the first free builder to the job worth most a second to it.

It is made again when an event changes the list, the builders or the store, never per builder.

An in-memory game is checked after every step.

## Between allied teams

**Strategy is a coordination of roles** (owner, 2027-01-02: "strategy is a coordination of roles (for example communism 11 minute nuke
launch)"): one aim for the side, each player's part in it, and when it is due. Today there is only the part of it in `team::grows` (one grows or, while
the side doesn't hold, makes units; the others guard) and the sharing of energy; no aim is shared with a time, and no roles of BAR's own (front, tech, air, sea) are read.


Each of our allied teams has its own Brain, and all run in one process. What they tell each other is in `brain/team.rs`: at
the end of an economy round each writes down what its jobs lack of metal and energy (from its own forecast) and what one
more is worth to it. A team whose forecast never touches part of its store sends that to the ally with the highest price
(`Brain::share`, `[ANV-TEAM] send`), at most once a decision round. The amount comes off the ally's need at once, so two
allies don't fill the same gap, and a need ends with the seconds it was forecast for. The gate is `unshared`, the closing
tool `share_close.py`.

**One advanced lab serves the allies.** Each team tells its labs, standing and coming, with the seconds until each is free. A
team weighs an advanced constructor from an ally's lab as it weighs one of its own (the extractors it would upgrade, over
its cost, from when it would arrive), and asks for it where it pays (`Brain::buy`). The lab's owner makes it only where the
order is worth more for its metal than its own best unit (`team::taken`). The buyer sends the price once the lab is at work
on it, and the finished constructor is handed over. What an ally's lab could make is also weighed against a lab of our own
(`from_allies`): a lab that passes our order over is counted no more. Known limits: two allies may order at one lab in the
same round, the wait does not count other allies' orders, and aircraft and transports are not shared yet. The gate is
`loner`, the closing tool `lab_close.py`.

**Metal spots are shared out** (`ally_shares`): the free ones fall to the allied teams in turn, the team holding fewest
extractors next, each taking the one nearest its start. Every team works out the same split from the same facts, so none has
to be told. A spot left to an ally becomes ours as the time played goes on and it stays empty. By nearness alone, one of two
teams in a corner got no spot at all (v1a101).

**Raiders at an ally's base** are hunted as ours are (`raid_ground(true)`): the first team to go tells the others
(`team::hunting`), and they leave that raider to it. Ours are met first as before. The gate is `deserted`, the closing tool
`help_close.py`.

**Metal spots**: a team tells its allies which spot each builder is sent to (`team::going`). The one that set out first keeps
it; the others' plans let the spot go (`its next site taken by an ally's builder`). A builder not done by its own forecast
holds it no longer.

Not shared yet: aircraft, transports, basic constructors.
