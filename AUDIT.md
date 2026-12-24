# Audit: random numbers and hand-picked constants

The rule is [CLAUDE.md](CLAUDE.md) §2: no random numbers and no constants; every decision is computed from what is
measured, from unit facts or from replays. The list only shrinks.

- **The code that plays** is the Rust core (`core-rs/src/`). Its constants and fixed rules are listed in
  [open-gaps.md](docs/wiki/open-gaps.md), read from the code on 2026-12-02 (800fce3). **That list is out of date**: much of
  the core was rewritten since. It has to be read again from today's code.
- **The first audit** (2026-11-24) covered the AngelScript brain, the JSON configs and the patched C++ core, all of BARb's
  line. They were replaced by the Rust core on 2026-11-30 and none of it plays any more. Its 1,100 lines of tables were
  taken out here on 2026-12-24, because they read as if that code were live. They are in the git history:
  `git show 7bf9569:AUDIT.md`.

What the first audit found is still worth knowing, as faults not to bring back:

- the army picked by dice, and retreat levels drawn at random;
- openings as fixed build orders, and clocks for the Juno, shields and nukes;
- shares of the storage as switches for the economy;
- "near base" multipliers and power margins per task;
- build places moved at random by up to 256 elmos.
