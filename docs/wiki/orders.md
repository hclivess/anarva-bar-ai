# Following an order

[Back to the tree](index.md)

An AI's orders reach units through the net, in the order given, 15-62 frames later in a fast headless game (rs080). A
build order is therefore watched until the unit holds it. This is the order watch at the top of `on_frame`
(mod.rs ~564-660), run every frame.

## States of a build order

| State | Test | Then |
|---|---|---|
| **in flight** | sent, not yet in the unit's queue | the builder keeps its job; `builders()` does not re-pick it |
| **held** | the unit's queue has this build (command id = minus the def), or the building already stands there (rs081) | `order_delay` = the slowest delay seen so far; earlier orders to the same unit are no longer late |
| **arrived late** | an order read as lost appears at its site after all | `order_delay` grows; `[ANV-ORDER] ... arrived late: N frames` (rs097) |
| **resent** | not held, not resent yet, and older than the slowest delay seen (and some order has been heard) | sent once more with the same facing; `[ANV-ORDER] ... resent: N frames, the slowest order took D` (rs095) |
| **lost** | resent and still not held after twice the slowest delay | `[ANV-ORDER] ... never held: N frames, resent, the slowest order took D`; the site goes on the **refused** list (rs093, rs096, rs134) |
| **dropped** | held once, then no longer in the queue; or the unit died or took another job | the watch ends |

Measured from the first send, resent or not (rs096). Orders to different units are not held in order (rs082), so only the
age decides "lost".

## Refused

A refused (unit, def, site) is left out of that builder's job list from then on (`builders()`), as a player whose order is
refused builds elsewhere (rs134: a Wind Turbine order never held 15 times from 0:37 to 2:40).

## Dropped jobs (econ.rs ~3216)

In `builders()`, a builder whose build job has no order left and nothing standing at the site has the job cleared and its
claim removed: `[ANV-DROP] f= u= <name> at (x,z) after N frames, builder at (x,z) can_build=` (rs043, rs079).

## Idle

`on_idle` (mod.rs:1087) resets the job (`[ANV-ORDER] ... idle after N frames` when the building is not standing) and the
lab order.

## Order delay as a measure

`order_delay` is never a constant: it is the slowest delay measured in this game. Early in the game it is a floor from
one or two orders, so a slow order is resent once rather than read as lost (rs095).
