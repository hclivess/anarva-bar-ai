# How it decides

What the rules mean in practice, decision by decision. The full decision tree is in [index.md](index.md).

Anarvā is one Rust library (`core-rs/`) that the engine loads as `SkirmishAI.dll` / `libSkirmishAI.so`. The engine
interface (`ffi`, `game`, `engine`) reads unit and weapon facts from the game's own definitions at start (`defs.rs`)
and the world each frame (`world.rs`); the decisions are in `brain/` (start, economy, construction sites, army). Every map the decisions walk
is a fixed-seed hash map (`det.rs`), so the same game decides the same on every run and every machine: the standard
map's random seed had made one tape give 318 different log lines in two runs (rs267). The
rules (from [CLAUDE.md](../../CLAUDE.md)):

- **No random numbers, no hand-picked constants.** A decision is a live comparison of value
  (metal-equivalent over the planning horizon, minus risk), from measured game state and unit facts. The
  only numbers allowed are game facts (frame rate, a unit's cost, range, speed), unit conversions and
  guards against division by zero.
- **Copy the reasoning behind what top players do, never their numbers.** Every strategic claim cites the
  replays it rests on.

Examples of what that means in practice:

| Decision | How it is computed |
|---|---|
| Planning horizon | how long what we own keeps paying before the enemy can take it: the time they need to build a force worth all we own, plus the time to cross the map. For who grows behind guards (`team::grows`), the longest of its guards' horizons on top: the enemy has to get through them first |
| Who grows, who makes units | in a team of ours, one decision for all of it each round (`team::part`, `who_grows`): those the enemy reaches soonest make units until what they can add in time keeps up with what theirs adds (`side_needs`, with the gap between the standing armies spread over the time planned for). The safest then grows; each further one only where that is covered twice, as we see about half of what theirs makes. Who grows makes fighters only of metal it would otherwise throw away (`grower_makes`), prices its labs for constructors alone and eats a useless one when the store has room (`grower_eats`). A part a teammate asks for in chat (`anarva eco`, `anarva blue army`, `anarva auto`) stands, and the others decide round it. `[ANV-SIDE]`, `[ANV-ROLE]`, `[ANV-ASKED]` |
| Who gets the metal first | when metal or energy is short, work under way is ranked by its worth a metal; a building by that over the share still to pay, a lab's unit by the worth alone, or every cheap fighter nearly done passes an extractor upgrade (`rank` in command.rs). What ranks low works on with what is left over |
| What an attack goes for | the doctrine: what makes their energy first, then their build power (Construction Turrets, constructors), then the rest (`Def::doctrine`); only units that reach what they are sent at count (`reach_share`) |
| What a Commander risks | its part of the game among the Commanders we have standing (`com_stake`), by its walk's dangers, those nobody saw among them as for any builder (`unseen`) |
| Which job a constructor takes | seconds until the job pays back at *shadow prices*: read from one count, the economy model's forecast of what the binding input lacks each second (the engine takes a build step only with both resources held, `CUnit::AddBuildPower`): metal is worth nothing while it overflows, energy is above the converter floor only while it binds, and a job without a yield (lab, turret) is paid from stock and then income |
| How much energy | the energy needed to spend the metal we earn, at the energy/metal ratio of what our factories build. Converters' draw counts as surplus, not need |
| How many constructors | enough to claim the unclaimed extractor spots within the horizon (walk + build per spot), and only while we are not weaker than the enemy army we know of |
| Strength | each known enemy unit counted once, on the same Lanchester measure as ours: sqrt(dps × health). A commander's D-gun counts at most the target's health per shot, no faster than its reload or than the energy income pays for the shot (rs124: BARb's commander D-gunned our attack while it read as one tenth of its force) |
| When to tech | the upgrades' return over the producer life measured in this game (each upgrade earns from when it stands, at all our build power) must beat what the same metal buys as army |
| Reclaiming our own plants | only when a plant we can build now (not vent-bound) makes more energy per metal, and energy stays in surplus without it |
| Faction | from the commander that actually spawned: a random side resolves only then. Before frame 0 (the start), a lobby's `Random` side is read as the engine drew it (`Game::team_side`), not from the script: the script still says `Random`, and the start was sent to (0,0) with no commander known (the owner's 7v7 on All That Glitters, 2026-12-10) |
| Seeing them | an eye is a unit made to see (it moves and sees, no gun, builds nothing: its def's facts), sent each time it is made or stops to the point of their side looked at least lately per second of its flight (`[ANV-EYE]`), a look only when its flight is worth an order's share of the churn gate's minute (6 s), and a route of looks queued in one decision while the route's flight stays under 10 s (`then=` legs, `s=` seconds); the Air Plant searches one facing (its units fly, so it has no door) |
| What gets the metal first | every running job and every factory's unit has a worth for each metal it still needs; the best run on high priority as far as income and store pay for them, the rest build from what is left (`priorities`, `[ANV-PRIO]`) |
| What a factory builds | each unit it can make, in the best number: what that many would take from them and save of ours, less their cost, weighed by what the kind has really destroyed for its losses in this game against our other kinds; constructors and scouts stand in the same ranking at what they bring (`[ANV-FAC]`). Known weakness: kinds are weighed against each other only, so an army that trades badly as a whole is not told so |
| Waiting for energy | a job or a unit is put off while the forecast says its energy draw would run the store dry (`[ANV-EHOLD]`, `[ANV-EWAIT]`) |
| The attack | one for the whole side: each building of theirs we know and their Commander, by what its loss takes from them, what the walk and the fight there cost us and how long it takes; the forecast is cut to what our earlier attacks on such goals really did (`party_does`); free fighters join when they can be there (`raid_party`, `[ANV-RAIDP]`) |
| Coming home | the attack, or a part of it, turns back only for a base of any of our four players that falls without it, holds with it, and is worth more than the goal; the fewest that win there are called (`home_calls`) |
| Their Commander out of sight | stays the goal until one of the party looks at where the Commander was last seen (`still_there`) |
| What a unit shoots at | of the enemies in its reach, the one whose death takes away the most fire for the shots it needs, then the dearest; added is what its misses do to the next one walking behind, so the first of a column is shot at (`lands_behind`) |
| Repair | a builder goes to the hurt unit that gets the most worth back for its walk and work, where that beats its other jobs (`repair_pick`, `[ANV-REPAIR]`) |
| The Juno's pulse | a building whose hand-fired, stockpiled blast kills what the game marks killable by it (`customparams.juno_kill` or `mine`): a shot is worth the metal it kills of theirs, and for a radar or jammer the sight of our army it gave them, less ours in the blast; fired by an attack order at the place, when one is worth its shot's metal and energy (`[ANV-PULSE]`); what a shot hit is not aimed at again until seen (`eyes::pulsed`), built when its blasts over the horizon beat its cost (job kind `pulse`) |
| A long-range cannon | a gun that stands and shoots further than it sees is worth the buildings of theirs it razes in reach over the time left, each at its price and what it would do for them until it stands again (`kill_worth`: metal, energy, its share of their build power), the most worth a second of its fire first, less its cost and its shots' energy; it is told what to shoot (`cannon_fire`) |
| The anti-nuke | a building whose weapon stops shots in flight over the ground it guards (`WeaponDef_getInterceptor`, `getCoverageRange`): worth what of ours their nukes would kill over the horizon and it stops, less its cost and the missiles the game stocks it with by itself (job kind `antinuke`). Their nukes known (`Brain::nukes_known`): every unit of theirs seen, on radar or heard (a ghost) that carries a weapon an anti-nuke stops (`WeaponDef_getTargetable`), and a nuke that landed on ours with no launcher known counts as one (`[ANV-NUKE]`). Each launcher fires from now, one blast each stock time, each aimed where it kills the most of ours that no anti-nuke ready by then guards (the engine's falloff on what each has left). With a nuke known it rides in every decision (`with_threat`), never built as the least bad; with none it is weighed at its cost and no site is sought. v1a66: two Apocalypses (26:03, 29:49), blasts at 33:07 and 36:07 (35,605 metal, the Commander), no Citadel built; it was weighed only in the spending branch, last at 22:21 |
| A jammer's cost to us | a jammer of theirs we know (its position and its def's radius) is charged with each loss of ours to a killer we neither see nor hear standing within its radius plus the killer's reach (`[ANV-JAM] f= <kind>#<id>@(x,z) hid <ours> killed by unseen #<id>: hid= known= worth= again=`); the attack, the raid and the Juno's pulse value it at that metal per second known, over the time they would take to put it back |
| The opening | no fixed opening (owner, 2026-12-08: "remove static openings"): the start from the value of the spots it reaches (`choose_start`), a start our allies sent before us left to them, and every building the same live decision as later on (`decided`) |
| An attack against a raid on our base (the body's own strike, deleted 2026-12-28: a goal now weighs what the front loses without its party, `front_less`, and is called home, `home_calls`) | the attack is valued at the worse of their two answers: their army guards the target, or it raids our base while we are away (the square law's course of the raid, `Force::raided`). Against the raid, the attack also weighs turning back to meet it (`back=1` in `[ANV-ATT]`) and takes the better; priced as if our army never came back, their 8.8k raid read 116k-186k lost at home and our army 6.6 times theirs stood on defend (the gate game, 2026-12-11) |
| Where a member stands in a fight | at its ground reach of the target (`form_up`); one that can't shoot ground (a Falcon) stands behind the deepest row that can, covering the body from their air. Placed at its reach of 0, the gate game's Falcons led each attack into their towers: 53 of 135 lost in 13:20-17:00 |
| A gun heard, not seen | the shot's direction (the engine sends it seen or not) narrows the ghost to the line from the hit toward the gun, within its reach; a miss on that line starts the ghost again. Placed at the middle of its reach round the hit, Punishers 1,300 away read 400 away and the army attacked the empty middle for ten minutes |
| Reclaiming wrecks | one area reclaim, never one order a wreck: over a paying job, the wrecks nearer than the map's own rocks and trees within the builder's reach (six single reclaims of 12-30 metal wrecks churned a Construction Vehicle, sim rb1c 15:59); with nothing that pays, the whole field short of the nearest armed foe's reach (a circle of the build reach held one wreck each time: 11 orders to a Resurrection Bot, the gate's game 2026-12-11) |
| The enemy's tier | their tier is the floor of the `techlevel` of what we have seen of theirs; we go up once theirs is seen above ours (the forecast of what they could have spent unseen never closed in 30 real games, sim es23) (owner: "enemy going t2 and t3 are your greatest worries"; details in [builders.md](builders.md)) |

Every builder choice is logged with its alternatives (`[ANV-PICK]` lines: the job taken and the best job
of each other type, in seconds), so each economic decision can be read from the log.

Every decision, page by page: [docs/wiki/index.md](index.md) (see [The decision tree](index.md)).

## Team games: what one process shares

The engine loads the library once per process: every Anarvā of a game runs on one thread in one copy of it. A fact of
the map is made once and shared by all of them: a move type's pieces (`Ground::coarse`, kept by what they rest on:
the ground's facts, the mover and where it stands, `SHARED`), and the start searches (`START_SEEN`). Each AI made its own
pieces in the owner's 7v7 on All That Glitters (2026-12-10): 14 x 0.94 s on frame 1. The first AI of a side reasons
where the other side starts from their box (`[ANV-THEIRSTART] ms`, each step's time); the box's reading had their
commander alone (no fighters, no constructors), every place it did not walk to read as ours, and the search took 35 s
before frame 0 (g7v7a replayed); with their fighters and constructors from the box's nearest point, 1.1 s, the same
guess.

## Fights that are on, the grower's arms, and the silent (2027-01-02)

- **Theirs come to a fight as ours do** (`with_latecomers`): a fight we call units into is reckoned with everyone of theirs in sight who reaches it before it is over.
- **An attack under way is called off only by one that wins without its units** (`goal_cost`): otherwise it is the same army changing its mind.
- **What a weapon really does** (`defs.rs`): a sweeping beam's pauses (`sweeps`), a shell's bomblets and the ground it leaves burning (`with_extras`) are read from the game's
  own parameters, checked with `tools/real_fire.py`.

- **A fight beside us** (`into_fights`, army.rs, `[ANV-FIGHT]`): each weighing of the hunts first looks for fights that are on, one of theirs and one of ours in reach of each other. Ours nearby go in, soonest first until together they win it, and who arrives before it is over (`wave_of`), where the foes are worth more than that time is elsewhere (`in_body`). A raider that lost a hunter to it is weighed again. Nobody waits for the last in a fight that is on.
- **Who grows and who makes units**: since v1a272 one decision for the whole side (`team::part`; the table above). Whether a growing player may eat an idle lab is asked over the whole planning period (`hold_later`).
- **Joiners of an attack** (`waits_out`, army.rs) are waited for out of the reach of their guns.
- **A player that has told nothing for `SILENT`** drops out of the shares whole: no energy to it, and its army holds nothing.
- **The greeting** names our colours (`remarks::greeting`), unless the game hides who is who.
