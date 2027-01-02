# The live page: watching a game

What the page shows, how it is served and how its data is read by tools. Back to the [README](../../README.md).

## Watching a game live

![The live page for v1a95 on Angel Crossing: who was ahead, the battlefield, what decided the game and its largest problems](../live_page.gif)

*`python tools/live.py`, then <http://localhost:8790> (`?run=<run>` for one game; the newest by default). It reads the
game's log and the harness files, asks again every 5 s while a game is played, and never touches the game. Recorded from
v1a274 (Salt Reef, a 4v4 against BARb hard aggressive, its first hour). Regenerate with
`python tools/make_live_gif.py --run <run> --film 75 --to 60 --hide orders --gif-width 900`.*

The first screen says which game it is, how it stands or ended, who is ahead and since when, what decided it and what
cost us most. The bar at the bottom is the whole game: drag it, or use the keys, and everything on the page shows that
moment. Every table and log is behind a title further down. All of it, and what each part is read from:

| Section | What it shows | From |
|---|---|---|
| Header | the result or the clock, the map, both sides with their factions and BARb's level and bonus (`hard aggressive +100%`; `+0%` is none), for a finished game when the last Commander died and to when the replay goes on after it, and in a sentence who led and since when | `[HARNESS] RESULT` and `stats`, the start script; `story.head` |
| At m:ss | metal and energy income, army, buildings, extractors, map control and metal killed of both sides at the moment shown, beside the players who won a 1v1 on the same map at that minute (or a line saying our library has none; never in a team game, where one winner stands against several teams added up). Map control is the share of the map within weapon range of at least one unit or tower, each place counted once; missiles that must be stockpiled don't count | `[HARNESS] stats`, `runs/replays.db`; `winners` |
| Largest problems | what cost us most, ranked by metal, with the enemy's same count beside it (second bar and number): fights lost, fighters, constructors, extractors, Commanders and other buildings lost, income under every same-map winner's (1v1 only), stalls | `story.problems` |
| What decided it | the lead changing hands, the costliest fights and where, the first tech 2 and 3 labs; each a jump to its time | `story.moments` |
| Battlefield | the map's own picture (`/map.png?run=`, made once a map by `map_picture.py`, kept in `runs/maps/`; the recorded heights where the map isn't installed), every unit at the moment shown (the game's own icon for its kind, in its side's color; every icon on the field is named under the map, and beside the unit when zoomed in), zoom and drag; three layers, each switched on or off and each with its sums under the map, both sides beside each other (*The map's layers*) | `live_map.txt`, `live_units_hist.txt`, `live_track.txt`, `script.txt`, `[ANV-ARMY]` |
| Units on the field | every kind each side has, by role; point at a kind and its marks light up on the map while the rest fade | `live_units_hist.txt` |
| The game over time | metal income, energy income, army, extractors, map control, metal killed and lost, with the same-map winners in grey (1v1 only); click a chart to go to that time | `live_series.txt`, `runs/replays.db` |
| More figures | one small chart per stat, every 10 game seconds, in groups: Economy, Combat and movement, Build power, Conversion and reclaim, Produced and wasted, Sight and sensors; a stat the game lacks is named on one line; totals by team | `live_series.txt` (further stats from games of 2026-12-08 on); older: unit history x defs, `[ANV-SIM] conv=` |
| What Anarva decided: timeline | what each lab made, what was finished, the builders' choice, the army's action, scouts, retreats | `[ANV-FAC]`, `[ANV]`, `[ANV-PICK]`, `[ANV-ARMY]`; with several teams of ours, one team at a time (`own`, buttons above) |
| What Anarva decided: charts | the army's inputs (ours, BARb as we reckoned it, BARb real, budget), builders' choices and lab output per minute, compute time per part | `[ANV-ARMY]`, `[ANV-PICK]`, `[ANV-FAC]`, `[ANV-TIME]` |
| Checks minute by minute | each minute: stall or waste, stores, incomes, extractors, army ratio, movement, trades, idle builders and labs | `[ANV-CHECK]`; one team at a time, as above |
| Cover | each minute: the metal of our buildings inside a radar of ours over all of it, the buildings outside every radar, how long ago a building of theirs was in sight | `[ANV-COVER]` |
| Care | each minute: our extractors standing, the metal of hit points missing on what was not hit for a minute, our builders and how many repair, reclaim or stand idle, our resurrectors, the share of our dead they have fielded against us (`turned=`, which an attack's loss is charged with where we do not hold the field after), the stance | `[ANV-CARE]` |
| Jobs given | every job given to a builder, at the order (a decision carried out is followed to it) | `[ANV-GO]` |
| Yards kept clear | a build order whose builder would stop inside one of our labs' yards, sent behind a move to a point in reach outside it (`Brain::build_order`, the one place every build order goes through) | `[ANV-YARD]` |
| One holder per unit | every part that orders a unit (the job pick, rescue, safety, eating a lab, the turrets on a lab frame, the D-gun) takes it first through `Brain::take` with its task's metal-equivalent value: free or its own, taken; held by another part, only for more value, and the old task's job, claim, plan and spend are let go in the same step. Freed on idle, on a fight or rescue's end, an eating's end and a lab frame's finish | `[ANV-TAKE]` (taken from another part), `[ANV-KEEP]` (refused) |
| Chain of command | command gives every finished unit to one branch (`Brain::assign`: economy, production, army, scouting); every order passes `Brain::chain` with the part giving it and goes out only from the unit's commander (`Brain::commander`: its branch's head, the part command handed it to, or within the army the chase, raid, scout or micro holding it). Any other part's order is refused, never sent (owner, 2026-12-11: "do you know what happens to subordinates who do not obey orders in the army?"); a refusal is an order its giver should not have tried, to reach 0 (docs/wiki/decision-chain.md) | `[ANV-CHAIN]` per minute: `refused=part>commander:n` |
| What each draws (in memory) | the world model's truth every 5 s: each builder and lab, its position, what it builds and its metal/energy draw; one holding orders and drawing nothing, its first order and what stands in its yard (`id:name!order[yard=...]`), to set the forecast's flows against | `[HARNESS] draws` |

### `live.py`: the live page
A read-only web page of the game being played, or of any finished run: who is ahead and why, the battlefield, the game over
time, and behind that every decision, gate, note and log. See [Watching a game live](#watching-a-game-live).
`python tools/live.py`, then <http://localhost:8790>. The page is `tools/live.html`; it loads nothing from outside.

A game worked out once is kept in its `overview/` folder. The ten newest real games are worked out ahead by a process of its own when the server starts (`warm`): the first look at one took 20 to 46 s,
and held every other answer up. Sqlite is not what takes the time: 0.5 s of 19.7 (`runs/kept/fire_2026-12-31/page_cost.py`, v1a261); the gates reading the whole log are.

- **Address**: `?run=<run>`, `?t=m:ss` opens at a moment, `?replay` plays from the start, `?theme=dark|light`,
  `?film` leaves only the battlefield, its legend, the figures and the time bar (`make_live_gif.py --film`). `?hide=orders` leaves a layer of the map out.
- **Keys**: space plays and stops, left and right go 10 s, N and P the next and previous moment, G the list of games.
- **Options**: `python tools/live.py 8791` serves a second page beside the running one; `--runs DIR` reads the games of
  another folder, `--cache DIR` keeps the worked-out views there instead of in each run's `overview/`.
- **A live game** is asked for every 5 s and followed at its end; a reader who went back stays at their moment, scroll
  place and open sections until they press *Live*. While another game is on show, a button names the one being played.
- **The map's layers** (owner, 2026-12-26: "this is lackluster as fuck: Losses / Our orders / Starts"):
  - *Radar* and *Jammers* (owner, 2026-12-27: "on the site radar coverage and jammer coverage are not displayed"; the shares
    were only in the folded chart group *Sight and sensors*): the ground inside each side's radar range, and the ground its
    jammers hide, each side's circles as one area with its edge, sonar and sonar jammers dashed; under the map the share of
    the map and the kinds that give it. Both shares also stand in *At m:ss*. From finished units at the moment shown and
    `reach` in `data.json` and `/api/view/reach` ({unit code: [radar, sonar, jammer, sonar jammer, anti-nuke]}). Not taken off: ground
    a hill shadows from the radar, and a radar switched off or without energy.
  - Each cover has its own filling, shown on its button too (`WEAVE`): radar plain, jammers striped, anti-nukes dotted.
  - *Anti-nuke* (owner, 2026-12-28: "add display of antinuke coverage to the page"): the ground each side's finished anti-nukes
    protect, buildings, vehicles and ships alike, drawn and told as the two above, from the same `reach`. Not known: whether one
    has a missile ready, without which it stops nothing.
  - *Losses*: what both sides lost in the two minutes before the moment shown, a circle by its metal, a cross for the last
    20 s, the killer under the pointer; under the map each side's units and metal lost and the three kinds that took most.
    A death whose killer the recorder didn't know (10-15% before v1a166) says only that it died.
  - *Decisions* (owner, 2027-01-01: "do you already mark your decisions on the map or not?"): what our players decided, each at its
    place. A crosshair with a dashed line from its start: an attack, kept until it ends, with why it ended. A diamond: a base
    defended. A ring: a raider hunted. A square: a building ordered. The last three fade over a minute. The pointer shows the team,
    the units sent, the time it was expected to take, and what it was expected to gain and lose, in worth as the decision counts it,
    not metal, and why (owner: "can you add reasoning too?"): an attack's strengths on both sides, what its target and defenders are worth
    and what its units would bring elsewhere; a hunt's raider, what it would take if left alone; a building's metal a second, how sure it is
    to be kept, the builder's risk and what it was chosen over (`build_why`, from `[ANV-PICK]`; missing for about one order in five, whose
    weighing isn't logged, and said so). Below the map: how many of each, and who grows and who makes units (`[ANV-ROLE]`; in games before v1a272 one grew and the rest "guarded").
    Beside the map, *Who does what*: each player's role at the time shown, since when and why (`role_why`), and a strip of its roles through the game. Every base on the map carries its player's name: ours Player 1 to 4 (T0 to T3 in the logs), theirs BARb 1 to 4. `chosen` in `data.json` and
    `/api/view/chosen`, from `chosen()` in `tools/live.py`. Not drawn: what a lab chose, and what was weighed and not done.
  - *Movement*: an arrow for each group walking the same way (fighters solid, wider with their metal; builders dashed), what
    each of our teams set out to do with how many (`T3 intercept, 14`), and each side's fighters walking and in place.
    `/walks.json?run=&t=<seconds>`, `/api/walks?run=&at=m:ss`: {t, us, them}, each {moving, standing, moving_m, standing_m,
    unplaced, arrows: [[kind, x, z, to x, to z, units, metal, which]]}. The recorder writes a unit only when it moved, was
    hurt or got another order, so one without a row stands where it was last told. Not drawn: reclaim and raise orders,
    whose target is no place (`unplaced`), and why a unit walks. A game without `live_track.txt` says so.
  - *Starts*: both start boxes, each team's start, the line to its nearest teammate, how much of the box they spread over.
- **Players** are the 1v1 winners on the same map only (owner: "ALWAYS COMPARE YOURSELF TO PLAYERS, NOT BARB"). A map our
  replay library has no 1v1 on says so and shows none; until 2026-12-23 v1a84 on AcidicQuarry stood beside "all 110 1v1
  winners" of other maps. The issue charts need a winner's deep capture, and say how many have one.

`story` in `data.json` (`/api/view/story`) is the first screen's reading of the game: `head` {text, who, since}; `lead`
[from, to, us/them/even], a side leading while it has both the higher metal income and the larger army; `moments` {t, t1,
kind (fight, lead, tier), side, x, z, title, text}; `problems`, the costliest first: {what, metal, why, t} and the enemy's `them` (metal) and `them_why`. `deaths` is [t, side, code, name, x, z,
metal] per unit killed: from the deep capture where there is one, else the deaths the recorder wrote (`live_track.txt`: finished
units killed by a foe; before v1a166 a death without a known killer, 10-15% of the metal, is left out), else from the unit
snapshots held to the harness's own count of losses. The issues' opening measures (labs, first extractors, energy before the
lab) are told team by team; the others say that our teams are added up. `winners` is {which, players: [{player, replay, seconds, rows}]}, and
`live` the runs being played now.

The sides come from the game's start script (`[teamN]` ally team and faction, `[aiN]` who plays it): ours is team 0's
ally team, the other is the rest, each named by who plays it, an opponent AI with its level from `[options] profile=`, or "(level not recorded)"
("Anarva · Armada" against "BARb hard aggressive · Cortex", or "Anarva ×8"
on both sides in an Anarva 8v8, rs278). A side's numbers are the sum of its teams. With more than one Anarva the
decisions in the log come from all of them and the page says so.

*More figures* (owner, 2026-12-08: "stats are getting crowded"). Every stat is a small chart in a responsive grid, its title
line carrying each side's value at the moment shown. The charts sit in groups that open and close, and the browser keeps
which are open. A stat this game did not record gets no chart: the group names it on one "not recorded in this game"
line. *Totals by team* is the last group. The further stats:
build power standing and in use (and the share in use), energy:metal (energy income per metal income), converter
capacity, energy converting now, energy converted and the metal it made, metal and energy reclaimed, units and metal
revived, distance walked by ground units, the engine's metal/energy produced and wasted, and units killed and lost by
count (beside the metal figures; an enemy's kill only, frozen when a team's last commander dies, as the metal is), and repair
(health its builders gave back to finished units, and its worth in metal at the unit's cost), Juno kills (radars and
jammers, units and buildings, a team's Junos destroyed: the killer's def from `UnitDestroyed`; owner, 2026-12-08: "add
chart for radars and jammers destroyed by juno") and nuke damage dealt and taken (metal-weighted damage of weapons an
anti-nuke can stop, their def's `targetable`, from `UnitDamaged`'s weapon; owner: "add chart for nuke damage"), and damage dealt by weapon kind (owner, 2026-12-08: "in charts separate
damage types (laser, plasma, torpedo, bomb, etc)"): lasers, plasma, missiles, torpedoes, bombs, lightning, flame, D-gun,
EMG, nukes, death blasts and other (debris, crushing), each weapon def's kind from its engine `type`, its `targetable`
(nuke) and the unit defs' death and self-destruct explosions; metal-weighted like the damage above, and damage taken by
target (owner, 2026-12-08: "also split/unify where damage was taken - buildings, light units, air units, heavy units,
hovercrafts, bots, vehicles, t1,t2,t3 etc"): by what it is (buildings, commanders, bots, vehicles, hovercraft, aircraft,
ships, submarines, from the def's move type and flags), by tech level (T1, T2, T3) and by weight (light or heavy: a mobile
unit's health against the median health of the mobile, non-lab defs), each a separate cut of the same damage, so a hit
counts once in each. The harness writes them at
the end of every team line (`bp= bp_used= bp_s= bp_used_s= conv_cap= conv_use= conv_e= conv_m= rec_m= rec_e= rev= rev_m=
walk= m_prod= m_used= m_excess= e_prod= e_used= e_excess= killed_n= lost_n= rep_hp= rep_m= juno_n= nuke_out= nuke_in= dd_<kind>= dt_<target>=`, `-` where the game publishes none) from games played after
2026-12-08 on. Their sources are BAR's `mmCapacity`/`mmUse`/`mmAvgEffi` and `teamStatsReclaimed*` team params, the
builders' `buildSpeed` x `GetUnitCurrentBuildPower`, resurrection at unit creation, a builder's build target that is a finished unit
(`GetUnitIsBuilding`; its health rise each second, counted once), ground unit positions each second,
and `GetTeamStatsHistory`. For an older game, build power comes from the unit history x the unit defs in
`runs/replays_deep.db`, and converter capacity from each Anarva team's `[ANV-SIM] conv=`. Area covered (each side's share of the map
within weapon range of its armed units, of its towers and of either, overlapping ground counted once) is worked out
by the page from the unit history and the longest weapon range of each def (`weapondefs` in `runs/replays_deep.db`), every
5 s, rows of 16 elmos. The same group adds anti-air (weapons kept to aircraft), plasma shields and anti-nuke coverage;
a group *Sight & sensors* shows sight, air sight, radar, sonar, jammers (units and buildings alike), sonar jammers and
seismic (owner, 2026-12-08: "add Area covered: Radars/Sonars" / "add jammer coverage too (from both units and jammer
buildings) and plasma shield coverage, antinuke coverage and any other coverages"). Each is a share of the map, sonar
and sonar jammers a share of its water (none on a map without water, the reason given). The ranges are static def
facts the harness writes once a game as columns 3-12 of `live_names.txt` (radar sonar jammer sonar-jammer seismic sight
air-sight shield anti-nuke anti-air; each under both names engines have used); an older game borrows the newest such
list, else the radar and sight of `unitdefs` in `runs/replays_deep.db`, the rest named as unknown. A radar or jammer
switched off still counts. Everything else is "not recorded"
(never 0), and a side whose teams don't all have the stat shows "–" for it. `data.json` carries `statsrc` (each stat's source)
and `totals`. The in-memory runs (`play.rs`) don't write these fields yet.

A Decoy Commander is named as one and listed with the fighters (`live.decoy`): the game itself calls it "Commander".

A flag names a player of ours whose first lab came more than twice as late as the next slowest's (`first_labs`, v1a231 and v1a232).

*Churn* begins with *Game speed* (owner, 2026-12-28: "add a new chart on the live page: game speed (a multiple of real time) to see
the impact of churn"; `speed` in `data.json`, `/api/view/speed`: [minute's end, times real time, the same had only our AIs' work
taken time, real seconds, our seconds], `live.pace`): from the clock each log line begins with. Builds and other programs on the
computer slow the first line and hardly the second. Its steps are each four times the last, so 1/4× and 4× stand equally far from 1.
*Churn* charts all the work Anarvā does over again, by game minute (owner, 2026-12-23: "Just like questions per minute, make
sure that every other possible part of the churn is well charted on that site"; `/api/view/churn`, all from the log, so
every game that logged a part shows it): the questions by kind and by who asks (`[ANV-TIME] jobs`; a question is any name
that log tells with its asker, `name@who`, so kinds of another version than the checkout's are shown too), the distance checks
where the version counted them (`churn.dist`; else the page says they were not counted), every kind and every asker in a table
with none left out (`churn.asked`: kind, who, all, worst minute's, that minute, minutes at 390), what replays of two games
measured (`/api/view/measured`, from `docs/question_counts.json`, `tools/question_counts.py`), units turned back
(`[ANV-DITHER]`), new orders to army groups (`[ANV-STANCE]`), orders that came to nothing (`[ANV-ORDER]`: never begun, refused,
shot down unfinished; `[ANV-DECIDE]`: one building decided twice), builder plans worked out again and why (`[ANV-PLAN]`), what
builder decisions came to, rounds of command (`[ANV-COMMAND]`), the most orders to one unit in 60 s (the churn gate's count;
from the orders tape in memory, from the deep capture of a real game, so only once it is captured), how many parts ran 390
times or more, our five busiest parts, and the slowest update with how many took over 33 ms. The questions, orders and
busiest-part charts below stand there too; the events, thinking time, energy and wind are in *Work for the engine*.

These charts (owner, 2026-12-08: "the most important chart should be queries per minute" /
"another chart: events per minute" / "an energy draw chart on the web interface split by origin" / "the wind blow chart
should probably also be there"): *Questions per minute* (owner, 2026-12-23: "so I can track it on the replays"; every `ask.*` of `[ANV-TIME] jobs`, of the
engine or of our own code, those about walking distance beside them, each as so many a frame under the pointer; `/api/view/asks`: the minute's
start, all, walks, who asked most walks), *Questions to the engine* (only those that reached it: `[ANV-RATE] q=`, the offline `[ANV-ASK] asked=` for a run without
it), *Events a minute* by kind (`[ANV-RATE] by=`, the game ticks not counted), *Decisions a minute* (`[ANV-RATE] orders=` against the events and the events ÷ 50: the decision gate's `rate`; `/api/view/rate`, the fifth field), *Energy draw by origin* (`[ANV-EUSE]`, a
bar per minute of who draws it as the model counts it, a line across it at the engine's measured use) and *Wind* (the
engine's wind from `[ANV-SIM]`, captioned when the game blocks wind turbines on the map). Above them *Tier advancement* (owner, 2026-12-08: "make a
chart on tier advancement (t2, t3) and first unit popped of that type (same chart)"): a lane per side and per 1v1 winner
on the same map (none when our library has no 1v1 there), a square where the first lab of tech 2 or 3 stood finished and a
circle at the first finished unit of that tech, from the unit history (to within its 5 s) x the defs' tech level; a
winner's lane ends at the minute it won, from the `built` table of `runs/replays.db`. `data.json` carries it as `tiers`
and `wtiers`; `python -I tools/tiers.py <run>` prints the same as text, and `overview.py` runs it. Under the map, in the open: *Destroyed by unit type*
(`kills`, `destroyed()`: the metal each type destroyed by its last shot, from the recorded deaths; owner, 2027-01-02: "also no damage chart on the
live page?"), and where a game has no named killer, the older *Damage by unit
type* (owner, 2026-12-09: "add a new chart: total damage per unit type" / "barchart"): one bar panel a side on one shared
scale, each unit type's damage dealt ranked, the types past the twelfth folded into "other", up to the replay cursor.
Damage is counted in the metal of what was hit (hp taken off, no overkill, x the hit unit's metal per hp), with the hp in
the tooltip. The harness widget sums it in `UnitDamaged`: widgets get no attacker, so the shooter's type is the unit def that
carries the weapon (read once from the defs) and its team the victim's one foe (v1a29, before this: no rows at all); and the memory world sums it from
its own hits (`Play::dealt`). Both write `LuaUI/Config/live_dmg_hist.txt` every 5 s (blocks of `team name human hp
metal`, each headed by its frame). `data.json` and `/api/view/dmg[?at=m:ss]` carry the rows that changed, [t, team,
name, human name, hp, metal]; a type's total at a moment is its last row up to it. A run played in memory has no
map or harness stats; the page shows its decisions, and borrows unit names from the newest real runs. The list of games'
*Real games* and *In memory* tabs list the two apart (the in-memory runs are `runs/sim/<name>`, newest 40). Unit codes never
show (owner: "unit codes suck make them real unit names"): every `armX`/`corX`/`legX` in the notes, the tool outputs
and the log lines is shown under its in-game name from the run's names list.

A theme button in the header switches dark and light. The choice is kept in the browser (`localStorage`), and with no choice
the page follows `prefers-color-scheme` (`?theme=dark|light` wins).

**What it costs.** Every route answers from one working-out of the run (`memo()`), done again only when one of the run's
own files, `live.py`, the asks of the issues, the map's winners or its deep capture changed (`stamp()`). The log, the unit history and the
tape are read on from where the last reading stopped (`Tail`, `Log`): a line still being written waits for its end, and a
file begun again is read from its start. The run lists, notes and gates are laid over it when it is answered (`dress()`),
so a new run folder no longer works every finished game out again. Gates are judged in a process of their own, a live
game's again when it has played another minute. An answer nothing changed is a 304, and the unit history of a live game is sent from the
last frame held (`/history.json?since=<frame>`). Every cache holds a fixed number of entries (`Kept`). A finished game is
kept in `runs/<run>/overview/live_data.pkl`. v1a83 (20 MB of log, 48 MB of tape): first view 20.7 s before 2026-12-23, 6.4 s
after; each refresh while it is played 3.6 s before, about 0.1 s after; the answer 1.69 MB before, 242 KB after.

### Indicators and the logic

Owner, 2027-01-01: "can you please add all your logic and indicators you are using to the page?". Both come from `tools/indicators.py`.

- **Indicators** (`/api/view/ind`, `judged_by()` in live.py): for us, for them and for the winners of players' games of the same size
  (same map where the library has one, else all maps; the median at 3, 5, 8, 10, 15, 20, 25 and 30 min): where the metal went by class,
  tier 2 and 3 fighters, killed for each metal of fighters, extractors, upgrades, wind, construction turrets, advanced factories. Each stands
  with the sentence that says how it is counted (`DEFS`). Then what the AI believes (`told`, from `[ANV-PRIO]`), jobs put off for energy
  (`held`, `[ANV-EHOLD]`), and what a metal is priced at (`price`, `[ANV-FAC]`).
  Known limits: "went into" is what stands plus what a foe killed, so what we reclaimed is missed; the winners' losses count as standing.
- **How Anarva decides** (`/api/logic`, the page's `logic.json`): read from the tables of [how-it-decides.md](how-it-decides.md),
  [gates.md](gates.md) and [logs.md](logs.md) each time it is asked, so a changed wiki row is a changed page. A new decision, gate or log
  line is on the page once it has its row there.
- **A new indicator** we judge by goes into `DEFS` in the same step. Not there yet: fights by odds, hit rates (`ballistics.py`, under
  *Logs and tools*) and metal in reach.

### The live page's API: everything on the page, readable

`tools/live.py` serves, next to the page, `/api?run=<run>` (the index: every view, tool and log tag), `/api/flags`
(what is wrong in this game, read off the views, every amount in metal: the army held home while the larger army
(harness army metal), its reckoning of the enemy army (`budget=`) against the truth, the most units and buildings lost
in one minute (harness `lost_m`), raid parties beaten, builder retreat orders a minute, time short of
metal or energy, any minute the army decided anew (stance or target, an `[ANV-ARMY]` line not `kept`) on a third of
its looks or more (stance thrash), any look whose guard posts held more units than the body (`stances.post_hold`), nothing repaired while build power stood unused (`totals.rep_hp` 0, `bp_used_s` under `bp_s`), the start search over a second before frame 0 (`plan.ms`, from `[ANV-START] ms`; `start_all` holds the other parts), any part of our work more than once a frame (2,160 calls a game minute) and all parts together over 35,000 a game minute (`busy`: minute, busiest part, its calls, its ms, all parts' calls; from `[ANV-TIME] jobs`, the engine's questions too; drawn as
*Busiest part* and *All parts*), and every issue topic below every same-map 1v1 winner at 5, 10 or 15 minutes; none where the map has no such winner), `/api/view/<key>`
(one key of `data.json`, dotted to reach inside one: `stances.raids`; `?at=m:ss` cuts its time rows there), `/api/text/<tool>` (an overview tool's kept text;
`?fresh=1` runs a Python one again) and `/api/log/<TAG>`. The page shows the flags as *What is wrong*. Flags that say the same of
another unit, place or minute are one row: `n` how many, `each` every one of them. *Army on the other
half* (`fwd` of each side in the chart points) is the share of a side's fighters' metal, builders left out, that is nearer the
middle of the other side's starts than of its own; the flag "the heavier army stayed at home" tells the minutes ours was at
least a fifth heavier with less of it over there than of theirs on our half. The flag "our economy stood still while theirs
grew" (`flat()`) tells each stretch of a minute or longer in which our metal made a minute, over five minutes, was no more than
five minutes before while theirs was more.
`/icons.json` is the icon and size of every unit kind, and `/icon/<file>` one picture, both read from the installed game's own
package (`icons()`, `gamedata/icontypes.lua`); with no game installed the map draws dots in the side's color.
`/api/view/version` is the version the game belongs to and every game it played (`version()`): in memory the build, read from the folder's name (`seed_<version>_<seed>` or `<version>_<seed>`), with every other version that played the same seeds and how many; in real games the commit in `code.json`. A version with fewer than 4 finished games, or compared with another over fewer than 4 shared seeds, is a flag (`version`): no version is judged on fewer than 4 games (owner, 2026-12-17). The page shows it in *Gates and version*.
`/api/view/gates` is every gate on the game (`gate_view`, judged by `gates_back.judge`, the same as the backward run):
a row per gate with its tool, its kind (*refuses the install*, *held at 0*, *ratchet*, *issue*), this game's result
(`fail`, `blind` or `pass`), when it first failed, what and the evidence, and how many real and in-memory games fail it
(from `runs/gates_back_sum.json`); the decision gate's copies of the stop gates are one row. The page shows it as
*Gates and version*, the failures that refuse the install first in the order the game met them; its faults are also the
gate flags of `/api/flags`. Every answer carries `outcomes` (each listed run's result, `win`/`loss`/`draw` or null while it plays,
from the harness's `RESULT` line): the word before each run in the page's list of games (won, lost, live, no result).
No answer waits on working a run out (owner, 2026-12-19: "10 hours wait"; v1a77 at 50:00 took 142 s cold). A run never worked out answers at once with `building` and the seconds so far, while a background thread works it out; the page says so and asks again. The views come first with the gates as last judged (`gates.judging`, the page says so); the gates are judged beside them. `coverage` works out only frames new since its last answer, and `decision_gate.faults` is kept per log state, so the stop gates run once per build, not twice.

### `stances.py`: what each part of the AI was set to do

`python -I tools/stances.py <run>` prints, from the game's own log lines, the army's stance minute by minute (`[ANV-ARMY]`:
defend, intercept, raid, retreat; each group's option as it changes in `[ANV-STANCE]` (strike, defend, fall, advance,
join, hold; [stance.md](stance.md)); time in each; our army metal (harness), the enemy army's metal as reckoned
(`budget=`) and of it out of sight (`unknown_m=`), whether the decision changed stance or target (`stances.army`'s last
column, 1) or kept them (0), and the harness truth. The log's `ours=`/`enemy=` are strength,
sqrt(dps x hp), not metal: the API keeps both, the charts and flags use metal), every raid party with its size, target and how it ended
(`[ANV-RAIDP]`, and what each did against its forecast: `[ANV-RAIDB]`), every raider that hit a building or constructor of ours and whether we killed it (`[ANV-HITB]`), every tower ordered with its extractor (`[ANV-PAIR]`), hunts (`[ANV-HUNT]`: the raider, the hunters `n=`, the metal `saved=` (what it would kill after the meeting, to the horizon) against `loss=`, and the meeting `met=`; a hunter due at the meeting guards the building of ours nearest it there, and attacks a raider it only heard once that raider is within its own reach of where the shot came from; `end ... raider not met` when an unseen raider's meeting passed without it), the commander's states (`[ANV-SAFE]` fight/hold/leave, `[ANV-RESCUE]`,
`[ANV-CLOAK]`), builder retreats, guard posts (`[ANV-POST]`) and what the economy was short of (`[ANV-DECIDE]`). The
live page draws the same as the *Stances* under *What Anarva decided*: army metal over a stance band, then one lane per part
on one clock. Last it prints the decision tree as taken (every decision line as part > branch > outcome, with counts:
the army kept or chose again and which stance, the raid planner's "no party" against parties sent and how they ended, the
lab's roles and units, builders' picks and retreats, the plan going on, weighed again or stale and why, the commander,
guard posts); the page draws it as *The decision tree as taken*, a circuit whose links are as wide as the times taken up
to the replay cursor, those of the last 30 s solid. Both are `stances` in `data.json` (`army`, `raids`, `hunts`,
`com`, `flee`, `stay` (builders kept at their job under fire, [t, def, unit]), `posts`, `econ`, `post_hold` rows [t, units at guard posts, units in the body] per look, and `tree` rows [t, part, branch, outcome] indexing `names`). `overview.py` runs it.

### The decision tape on the live page

Owner, 2026-12-08: "ALSO VISUALISE THE DECISION TAPE ON THE WEB INTERFACE". Under the decision tree the page draws the
game's tape (`runs/<run>/g00/tape_0.txt`, the format under *The decision replay*) per 10 game seconds:
- *engine calls*: what the AI asked of the engine, stacked by callback group (`Unit`, `Economy`, `Map`...); orders
  (`order move`, `order build`...) and path questions (`path init`, waypoints) are their own groups, named from the
  command topics in `core-rs/src/ffi/commands.rs`;
- *engine ms*: the time the engine spent answering them (the `T` lines);
- *events*: the engine's events by kind (damaged, enemy in sight, order done...), updates left out.

The panels' scale is the game after its first 10 s: the init reads every def once, and its bar is clipped (marked ▲,
its count in the tooltip). Under them, the callbacks that cost the engine most time over the whole game. The hover shows
each bin's counts, the answers that changed (`K`) and the questions asked for the first time (`D`). It is `tape` in
`data.json` and `/api/view/tape` (`bin`, `groups`, `events`, `rows` [t, calls, ms, changed, new, {group: calls},
{event: n}], `top` [callback, calls, ms], `updates`, `size`, `died` [t, unit] of ours lost, the engine's destroyed events), parsed once per tape and cached by its size and time.
v1a14: 470-850 orders a game minute from 11:00 to 17:00, the army's guard posts and ticks first (`decide` names the part); `Map_findClosestBuildSite`
cost the engine 101 ms over 531 calls, the most of any callback.

**Several teams of ours** write into one log and sign each line `@tN`. `own` in `data()` holds, for each team, what that
team alone decided (`built`, `fac`, `armyd`, `picks`, `scouts`, `checkrows`, `stances` without the decision tree); it is
empty when one team plays. The flags read from those lines are asked once a team and name it. The decision tree, the
builders' retreats and the map's marks are still the whole side's.

**Player colours (2027-01-02).** Every unit, start and decision on the map is drawn in its player's colour, with no name labels (owner: "those Player 1 labels on the page map are horrid, use colors instead (for the army too and everything)"). They are the colours BAR itself gives in a game of two sides (`game_autocolors.lua`): cool ones for the first team's side, warm ones for the other. *Players* under the map says who is which; hovering names the player. Losses and the arrows of walking groups are added up a side, so they keep the side's colour.

A 4v4 is read from the log of all our players (`live.log_path`): `infolog.txt` while it runs, `infolog_all.txt` once `swing.py` has split it by player.
