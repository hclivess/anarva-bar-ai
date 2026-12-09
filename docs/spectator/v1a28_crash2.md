# Spectator: v1a28

Anarvā (Armada) vs BARb (Cortex), Comet Catcher Remake 1.8, run by `tools/swing.py runs/v1a28` on 2026-12-09 at 09:02.
The record is `runs/v1a28/g00`: infolog.txt, tape_0.txt (12.8 MB) and a demo that stops before frame 0.

## Result: crashed while loading, second time in a row

No game was played. The engine crashed in Anarvā's start-up, before frame 0, at about 20 s of wall time. This is the same
crash as the earlier attempt of this run. `runs/v1a28.log`:

```
CRASH at 0:00 (frame 0) in a skirmish AI: Spring has crashed
```

From the infolog (`runs/v1a28/g00/infolog.txt`, lines 2540-2573):

```
Error: Exception: Access violation (0xc0000005)
Error: Exception Address: 0x00007ff6a8d1688a
Error: This stacktrace indicates a problem with a skirmish AI.
Error: 	(0) ...\recoil_2026.09.03\spring-headless.exe [0x00007ff6a8d1688a]
Error: 	(1) ...\AI\Skirmish\Anarva\stable\SkirmishAI.dll [0x000000000025f391]
Error: 	(2) ...\Anarva\stable\SkirmishAI.dll [0x00000000001f1c39]
...
Fatal: [ExitSpringProcess] errorMsg="Spring has crashed: Access violation."
```

There is no Rust panic. The fault is inside the engine, in a callback the DLL called (frame 0 is the exe, frame 1 the
DLL). The tape has **no `# read_defs N ms` line**, so `read_defs` (`core-rs/src/tape_gen.rs:9612`) never finished.

## Cause (from the tape): `read_defs` asks the engine about feature def 0

The tape shows how far `read_defs` got:

- Unit defs: `getUnitDefs` gave 574 ids, 1..574. All were read.
- Weapon defs: 858 ids, 0..857. All were read.
- Feature defs: `getFeatureDefs 0 0` gave a **count of 965**. The fill call `getFeatureDefs 1 965` returned the
  ids **1..964 followed by a `0`** (tape line 423529 ends `... 963 964 0`).
- Every per-def question was answered for feature defs 1..964 (964 `FeatureDef_getName` lines). The tape's last
  answer is `FeatureDef_getCustomParams 964 1 1`. The next call is `FeatureDef_getName(0)`, and that is where it
  crashed.

The engine counts its null slot 0 in the size it reports but does not fill it. Its feature def 0 has nothing behind it,
so asking anything about it dereferences null. The loop at `tape_gen.rs:~10607`
(`let n = w_getFeatureDefs(id, null, 0); ... for &f in &feats`) trusts the count and walks the trailing 0.

The fix (for the main thread; I changed no code): in the feature loop, use the count the fill call returns, or skip
`f <= 0`. The generator `tools/gen_tape.py` should do the same for every `get*Defs` list, so the next generated
`tape_gen.rs` can't bring it back. Weapon id 0 is valid (weapon ids start at 0), so a blanket "skip 0" is wrong for
weapons. The safe rule is to keep only the ids the fill call actually wrote.

## What Anarvā did

Nothing in game. The AI loaded and spent its start-up recording defs: 234,900 engine questions, 12.8 MB of tape. Then
it died. No `[ANV-*]` line was logged, and `/api/flags?run=v1a28` returns `{"result": null, "flags": []}`.

## Against the same-map winners

There is nothing to compare. swing.py's yardstick for this map is the median of the 3 players who won 1v1 on Comet
Catcher Remake 1.8 (minutes 1-18), and no minute was played.

## Sight gaps

None to measure: frame 0 was never reached, so there is no harness truth and nothing Anarvā logged that it knew.

## Side note on cost (leanness)

`read_defs` asks 234,900 questions at load: 574 unit defs, 858 weapon defs and 964 feature defs, each with a few dozen
getters. That is once per game, at load, so the per-minute `CALLS_MAX` rule doesn't apply. Still, it makes the tape
12.8 MB before frame 0. Worth checking how long `# read_defs` takes once it runs, and whether every getter (cosmetic
ones like `FeatureDef_getSmokeTime`, `WeaponDef_getCameraShake`) is needed.

## Top 3 things to fix

1. **The `read_defs` feature loop walks the unfilled id 0.** Keep only the ids `getFeatureDefs` filled (or skip
   `f <= 0` for features), and fix it in `tools/gen_tape.py` as well as `tape_gen.rs`. This crash happened in both
   attempts of v1a28.
2. **Make the generator guard every def list the same way** (units, weapons, features, and any other `get*Defs`): trust
   the fill call's return, not the size query. Add a check that runs `read_defs` against the engine's list shape
   before install, for example a replay of this tape's answers in memory, so a start-up crash is caught before a real
   game is spent.
3. **Re-run v1a28 after the fix** and confirm the tape has its `# read_defs N ms` line and the game passes frame 0.
   Then judge the change this run was meant to test.
