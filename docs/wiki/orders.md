# Following an order

[Back to the tree](index.md)

An AI's orders reach units through the net, in the order given, 15-62 frames later in a fast headless game (rs080). A
build order is therefore watched until the unit holds it. This is the order watch in `on_frame` (mod.rs:1697-1840), run
every frame before the slow update.

```mermaid
flowchart TD
    pick["Builder pick sends a build"] --> flight["In flight"]
    flight --> held["Held: in the queue or standing"]
    held --> delay["order_delay: slowest seen, ANV-DELAY"]
    flight --> resent["Older than the slowest: resent once"]
    resent --> held
    resent --> lost["Still not held at twice: never held"]
    lost --> refused["Refused list"]
    lost --> late["Late list"]
    late --> arrived["Arrives late: refused cleared"]
    arrived --> back["Taken back, plan next kept"]
    back --> flight
    held --> gone["Dropped from queue or new job: watch ends"]
    refused --> pick
    delay --> resent
    gone --> dropjob["Dropped job cleared, ANV-DROP"]
    dropjob --> pick
    click pick "#builders"
    click back "#order-search"
```

## States of a build order

| State | Test | Then |
|---|---|---|
| **in flight** | sent, not yet in the unit's queue | the builder keeps its job; `builders()` does not queue it (`in_flight`, econ.rs:4506) |
| **held** | the unit's queue has this build (command id = minus the def), or the building already stands there (rs081) | the slowest delay so far grows to this one when it was seen in the queue, `[ANV-DELAY] f= u= <name> sent f= held after N frames (stands=)` (mod.rs:1759; a building first seen standing is not a delay, rs213); earlier orders to the same unit are no longer late |
| **resent** | not held, not resent yet, older than the slowest delay seen (and some order has been heard) | sent once more with the same facing; `[ANV-ORDER] f= u= build <name> resent: N frames, the slowest order took D` (mod.rs:1683; rs095) |
| **lost** | resent and still not held after twice the slowest delay | `[ANV-ORDER] f= u= build <name> at (x,z) never held: N frames, resent, the slowest order took D` (mod.rs:1680); the site goes on the **refused** list and the order on the late list (rs093, rs096, rs134) |
| **arrived late** | an order on the late list appears in the unit's queue at its site | the delay grows (`[ANV-DELAY] ... late order sent f= held after N frames`, mod.rs:1683); the site leaves the refused list (rs176); `[ANV-ORDER] ... arrived late: N frames` (mod.rs:1684; rs097) |
| **taken back** | the late order's builder has another job by then | the build is sent again and becomes its job; the job picked in its place stays the plan's next (`plan_next`); `[ANV-ORDER] f= u= build <name> at (x,z) taken back` (mod.rs:1812-1839; rs178) |
| **dropped** | held once, then no longer in the queue; or the unit died or took another job | the watch ends |

Measured from the first send, resent or not (rs096). Orders to different units are not held in order (rs082), so only the
age decides "lost". A new pick for a builder drops its older watch and late entries (econ.rs:6595-6601; rs213).

## Refused

A refused (unit, def, site) is left out of that builder's job list (`weigh_builder`, econ.rs:4953-4957), as a player whose
order is refused builds elsewhere (rs134: a Wind Turbine order never held 15 times from 0:37 to 2:40), until the order
arrives late after all (rs176: the commander's Bot Lab read as lost at 15 frames, held at 30, and never offered again).

## Dropped jobs

In `weigh_builder` (econ.rs:4877-4918), a builder whose build job has no order left and is not in flight has the job
cleared and its claim removed: `[ANV-DROP] f= u= <name> at (x,z) after N frames, builder at (x,z) can_build=`
(econ.rs:4909) when nothing of it stands there (rs043, rs079).

## Stuck

A builder whose walk to its site stops shortening is late, and why decides what follows (`late_walk`, econ.rs;
[builders.md](builders.md)):

| Read as | Then |
|---|---|
| caught on a building, a way there | the same order once more: the engine looks for the way anew from where it stands |
| **wedged**: ordered anew, a way there, still no gain | `[ANV-STUCK] ... wedged`: the site is barred from the square it stands on alone, not to its whole kind (v1a94) |
| **shut in**: buildings close the ground about it | `[ANV-PEN]`: the builder is at fault, not the site. The one building that lets it out is taken away; other builders keep their sites (Angel Crossing) |
| **no way** to the site from open ground | `[ANV-STUCK]`: the site is barred from anywhere |

## Idle

`on_idle` (mod.rs:3005) resets the job (`[ANV-ORDER] f= u= build <name> at (x,z) idle after N frames, builder at (x,z)`,
mod.rs:3024, when the building is not standing) and the lab order. A builder on a rescue stays the rescue's.

## Order delay as a measure

`order_delay` is never a constant: it is the slowest delay measured in this game, on orders seen in the queue. Early in
the game it is a floor from one or two orders, so a slow order is resent once rather than read as lost (rs095). It also
sets how long a reclaim order and a stuck walk are waited on ([builders.md](builders.md)).
