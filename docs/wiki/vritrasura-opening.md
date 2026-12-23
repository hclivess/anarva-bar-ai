# Vritrasura's opening script against ours

Vritrasura gave us an opening script (`open.lua`) with design notes (2026-12-23). The owner: "You can get inspired or
compare it to your current approach and see the difference and take notes, or adopt some concepts. nothing hardcoded, all
logic". The notes on the opening (09) were read whole, the script in the parts named here. None of his numbers are taken.

His plan is a list of open choices, not a build order: where the Commander stands, extractors or the lab first, which
energy, whether to ride the energy store down, the cheapest useful lab, who helps whom, what to do with a full store. Two
tests decide them: does the store last until the building is up (stall), and does income or spending hold us back
(conversion). One headquarters decides for every worker, as in [decision-chain.md](decision-chain.md).

## What we do already

| His idea | Ours |
|---|---|
| A stall seen before it comes | The whole plan is run forward (`sim::State::run`), which is what his open question 4 asks for |
| Average wind read from the game, not the middle of its range | `wind_mean` (`game.rs`) |
| An extractor slid off its spot toward the builder | Ours are slid too: the first three by 39 on average toward the start (80 recorded games), players' by 43 (226 extractors) |
| Help on a lab priced before it is given | `assist_lab` (`jobs/nano.rs`): none where its draw would empty the energy store |
| The lab's ground kept free from the start | `lab_sites`: other buildings are placed off the lab's body and door lane (`site.rs`) |
| A lab given to us closes the job | A given or captured unit is counted as ours and finished (`engine.rs`) |

## What we lack

1. **A store is worth the shortage it carries us over.** `job_store` counts only what the forecast throws away. His energy
   store is sized by the worst shortage seen and by how far wind can fall before a replacement stands. As a computed
   value: the build time lost in the shortages the forecast shows, with and without the store.
2. **Wind falls.** We forecast wind at its average. A base on wind can lose most of its income at once; one on Solars
   can't. The forecast should carry the low as well as the average.
3. **A job not begun goes to whoever starts it soonest.** He hands an unstarted job from a walking worker to a free one
   that is nearer. Where ours keep a job on a long walk while a nearer builder stands free, the one plan should swap them.
   To be measured on our games before any code.
4. **A lab already standing.** His plan's "build a lab" is done once a lab stands in the base, whether we built it, it was
   given or captured, or an ally built it there (`hqSatisfied`), so no second one goes up beside a gift. Ours counts one
   given to us. One an ally keeps is never ours: we can't order it and its units are the ally's, so it must not stand in
   for our first lab. It may change which kind of our own is worth most (part of playing with allies, issue #156).

Each is adopted only as a value the plan computes, with its consequences stated first, a test and games.
