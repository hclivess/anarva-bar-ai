exec(open('runs/kept/old_energy_2026-12-31/old_edit.py',encoding='utf8').read().split("ed('core-rs/src/build.rs'")[0])
t=open('PROGRESS.md',encoding='utf8',newline='').read().replace('\r\n','\n')
i=t.index("  - Still open: that share is told 0.50-0.83"); j=t.index("- AN EXTRACTOR IS ANOTHER BUILDER'S ONLY WHERE",i)
ed('PROGRESS.md',[(t[i:j],"""  - That share was told 0.50-0.83 and was 0.10-0.47 (v1a256 T2 and T3, 7:30-20:00; income itself is told right): only the plants' own draw was taken off, not that of the
    Construction Turrets helping them. Now every draw without an end counts: told 0.19-0.61 (0.005 for T2 at 7:30). Worth 4.4 and 6.0, still too high.
  - Each advanced constructor of ours was booked for 1,600-5,300 s by the upgrades in its own plan, and the same upgrades then all stood open for a new one. Now a planned job that is among those
    weighed books nobody (`booked`). Worth per cost 1.3 and 1.1; advanced constructors chosen after 8:00 in the replays: T2 10 -> 9, T3 5 -> 3 (a replay's orders aren't carried out, so these are choices, not units).
  - 729 tests pass; three new tests, `able` and `booked` seen failing by mutation, `builders_share` not. Lines in core-rs with the extractor fix below: +188/-249.
  - Practice games (`able_2026-12-31/po.sh`: 24 1v1s v ee5e54f, five 4v4s on Salt Reef v ad94c08) running. Not decided, not installed. Allies' advanced constructors are still not counted: NEXT.
""")])
ed('REPLAYS.md',[("- Not evidence of a cause: the winners' maps are mixed","""- **Advanced constructors, a team of four, by 20:00** (medians; ten recorded team games, `runs/kept/space_2026-12-31/adv_con.py`): winners made 5, the first at 11.3 min, for 17 advanced extractors.
  Ours in v1a254, 256 and 258: 14, 22 and 17 for 9, 20 and 18. More constructors didn't upgrade more: nothing paid for the work.
- Not evidence of a cause: the winners' maps are mixed""")])
