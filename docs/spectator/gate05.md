# gate05: spectator note

Anarvā (team 0, Armada) against BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8, started 2026-12-04 11:55 by
`tools/swing.py runs/gate05` into `runs/gate05/g00`. Start rule: choose in game. Meant as the gate tape for f03f16a plus
26633d2 (nanoframe health; install.ps1 refuses a stale DLL).

**Result: no game. The AI crashed the engine at load, before frame 0** (`runs/gate05.swing.txt`: `CRASH at 0:00 (frame 0)
in a skirmish AI: Spring has crashed`; `results.json`: `"result": "crash"`). Nothing was played, so there is no economy,
army, fight, decision, perf or sight-gap record to report, and no comparison with the 1v1 winners on this map.

## 0. The right build was installed

- The installed `C:\Hry\Beyond-All-Reason\data\AI\Skirmish\Anarva\stable\SkirmishAI.dll` (11:53) is byte-identical to
  `core-rs/target/release/SkirmishAI.dll` and contains the string `ANV-SEARCH` (gate04's did not). So the gate04 install
  fault is fixed; this game ran the new code.
- The infolog has **0 `[ANV-SEARCH]` lines**, but only because the AI died before its first game minute (no `[ANV-*]` line
  at all, not even `[ANV-INIT]`).
- `[ANV-ASK]`/`[ANV-ASK-AGAIN]`/`[ANV-ASK-ALL]` are not in-game log lines: they are written by `tape.rs` when the tape is
  replayed (`decide --check`, `play`), so they would never appear in the infolog in any case.

## 1. The crash: `FeatureDef_getName(0)` at load (new in f03f16a)

- Infolog 2495-2527: `Exception: Access violation (0xc0000005)` in `spring-headless.exe`, called from `SkirmishAI.dll`,
  at f=-1 (`[EOH::CreateSkirmishAI(id=0)]` at 20.634 s, crash at 20.811 s).
- The DLL frames, symbolized against `core-rs/target/release/SkirmishAI.pdb` (dbghelp):
  - `tape::timed<.., w_FeatureDef_getName>` (tape.rs:148)
  - `tape_gen::w_FeatureDef_getName` (tape_gen.rs:1953)
  - the `map(..).collect()` closure of `Defs::load` (**defs.rs:564**)
  - `Defs::load` (defs.rs:564) ← `Brain::new` (brain/mod.rs:511) ← `engine::start` ← `engine::init` ← `lib.rs::init`.
- The tape (`tape_0.txt`, line 114408-114411) shows why:
  - `D 57203 getFeatureDefs 0 0` → `n999`;
  - `D 57204 getFeatureDefs 1 999` → `a1 2 3 ... 998 0`, `n999`.

  The engine reports 999 feature defs but fills ids 1..998 and leaves the last slot 0 (the engine's feature def ids start
  at 1, as the unit defs' do). `defs.rs:564` asks the name of every slot, so it asks `FeatureDef_getName(0)`, a null def,
  and the engine dereferences it. The tape's last line is `K 58202 1 sgeovent` (def 998); the next call is the crash
  (the tape is a 1 MB `BufWriter`, so the tail might be cut, but the stack trace names the call).
- The same class of fault as rs276/gate01 (def 0 of the unit defs sent to `UnitDef_MoveData_getDepthMod`): **an id
  slot the engine left at 0 used as a def.** The feature-def read (`by_fname`, for the wrecks' metal) was added in f03f16a;
  gate04 ran the older build and its tape has no `getFeatureDefs` call, which is why gate04 loaded.
- Fix (for the code owner, not done here): use only the ids the engine filled (skip `f <= 0`, i.e. index 0 is never a
  def), as `by_id` already does for unit defs; and check the load path offline before installing: `decide`/`play` on a
  tape with this read would have hit the same 0 (the recorded answer contains it).

## 2. Asked to cover, and what can be said

- Economy, army, fights, `[ANV-AIM]`, `[ANV-PICK]`, `[ANV-SEARCH]`, `[ANV-TIME]`: none, the game never reached frame 0.
- Frames over 33 ms: none recorded (no frame ran).
- Attack-move: none (no order was given).
- Querytardation, `[ANV-ASK-ALL]` repeats: no game minute to count.
- gate04's problems (the army flipping between defend points around 12-16 min, the commander re-pick loop with all
  options negative and parked far from home, the metal store full with no energy): **not testable in this game**; they
  stay open until a gate game with the fixed load runs past 16:00.
- Sight gaps: none to compare (no `[HARNESS] stats`, no `[ANV-CHECK]`).

## 3. The record

- `runs/gate05/g00/infolog.txt` (270 KB, crash and stack trace at lines 2490-2531), `tape_0.txt` (3.2 MB, load only),
  `runs/gate05/results.json`, `runs/gate05.swing.txt`.
- Demo `runs/gate05/g00/demos/2026-12-04_10-55-41-881_Comet Catcher Remake 1.8_2026.09.03.sdfz`: 1,106 bytes (setup only,
  no frames). At 11:56 the replay analyzer (`runs/replay_work/...`, PID 28548) had picked it up for playback; it holds no
  game, so `replays.db` gets nothing from it.
- This crash counts as the real game of the current 1-per-50 allowance only if the owner says so; the gate tape for
  f03f16a/26633d2 is still to be recorded once the load is fixed.

## 4. Bottom line

- **No game: crash at load (f=-1), before frame 0.** No result against BARb and no comparison with the 1v1 winners on
  this map.
- **The three findings:**
  1. **`Defs::load` asks `FeatureDef_getName(0)`** (defs.rs:564): `getFeatureDefs` returns 999 with ids 1..998 and a 0 in
     the last slot. A null def → access violation in the engine. Introduced with the wreck-metal read in f03f16a; the fix
     is to skip id 0, as the unit-def table already does.
  2. **The install is now right**: the installed DLL is the current build (byte-identical to `target/release`, contains
     `ANV-SEARCH`), so gate04's stale-build fault is gone. The first game of the new build was this crash, so f03f16a has
     still never played a minute.
  3. **A load check before every install is missing**: two of the last five gate runs (gate01, gate05) died at load on a
     def id 0 from an engine list. Replaying the load from a tape offline (`decide`/`play`), or a short headless load
     after `install.ps1` (CLAUDE.md §3, "verify with a short headless game before saying it is ready"), would have caught
     both before a real game was spent.
