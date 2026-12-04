# gate01: spectator note

Anarvā (team 0, Armada) against BARb hard (team 1, Cortex) on Comet Catcher Remake 1.8 (8192x6144, 80 metal spots),
started 2026-12-04 09:23 by `tools/swing.py runs/gate01 --map "Comet Catcher Remake 1.8" --side0 Armada --side1 Cortex`
into `runs/gate01/g00`. Start rule: choose in game (`--startpostype 2`). The DLL under test is the one installed at 09:23
(`Anarva/stable/SkirmishAI.dll`, the build of acbd197 and the terrain-speed work of 74e2221).

(This run name was used before, for an 8v8 Anarvā-vs-Anarvā game on Supreme Isthmus v2.1; that note is in git at
b3057f5.)

**Result: no game. The engine crashed inside our AI before frame 0** (`Error: Spring 2026.09.03 (Headless) has
crashed`, `Exception: Access violation (0xc0000005)`, t=0:39.1, f=-1; `results.json` `"result": "crash"`). BARb never
played a frame. There is nothing to set against the 1v1 winners on this map (`runs/replays.db` holds 3 of them,
swing.py loaded them as the yardstick), and no sight gaps or targeting to read.

## 1. Load

- Defs read at t=0:38.8 (`[ANV-DEF]`, 380 lines), then `[ANV-GROUND] heightmap read once: 788225 vertices` (map and engine
  agree at the probe vertex), `[ANV-TIDE] armtide can stand at 0 points` (no water on this map), `[ANV-SPOTS]`,
  `[ANV-REACH]`, `[ANV-SLOPE] labs' least climb: armlab=0.412 armvp=0.109 armsy=1.000 armhp=0.161 armfhp=0.161`.
- `[ANV-INIT] core-rs 0.1.0 defs=594 spots=80 map=8192x6144 ... start=2` at t=0:39.07.
- 11 ms later, the crash. No `[ANV-THEIRSTART]` or `[ANV-START]` line: it died in the start choice's first walk.

## 2. The crash

`tools/symbolize.py` (in `runs/gate01.swing.txt`), innermost first:

| frame | where |
|---|---|
| (0) | `spring-headless.exe` 0x...308e24: the access violation is in the engine, called from our DLL |
| (1) | `core-rs/src/tape.rs:145`: `tape::timed`, the live engine call |
| (2) | `core-rs/src/tape_gen.rs:1158`: `w_UnitDef_MoveData_getDepthMod` |
| (5) | `once.rs:320`: the ground built once (`ground_of`) |
| (6) | `core-rs/src/brain/start.rs:814`: `walk_len` -> `ground_of(b, g)` |
| (9)-(11) | `start.rs:687`, `start.rs:221`, `brain/mod.rs:880`: the start choice at init |

- The call that faulted is the engine's `UnitDef_MoveData_getDepthMod`, asked from `start.rs:743-746` to build each move
  type's depth table (`g.depth_mod(d.id, 0.0 - k)`). This map has no water, so `deepest` is 0 and only `k=0` is asked:
  the very first depth question crashed. The tape holds no `getDepthMod` answer (0 lines), which fits: the first call
  never returned.
- The callback is new (74e2221, "Terrain speed: walks costed by the engine's ground factor", 2026-12-04 08:18), and this
  is the first real game since. Every sim since then answered it from the model or a tape, never from the engine.
- Not verified, two candidates for the cause: the engine's `skirmishAiCallback_UnitDef_MoveData_getDepthMod` dereferences
  a move def that is null for the def asked (`d.id` is the first def of each `path_type`, filtered only by
  `path_type >= 0`), or the slot in `core-rs/src/ffi/callback.rs:629` does not match the engine's callback struct. The
  neighbouring `getSlopeMod` (same struct, asked just before) answered 510 times on the tape, so a whole-struct
  misalignment is unlikely; a per-def null move def, or a wrong argument type for `height`, is the place to look.
  Reading the engine's source for that callback settles it.

## 3. The record

- `infolog.txt` (259 KB) with the stack trace; `tape_0.txt` (13.8 MB, up to the crash; the last line is
  `Economy_getCurrent`, so the tail was still buffered).
- Demo `2026-12-04_08-24-01-744_Comet Catcher Remake 1.8_2026.09.03.sdfz`: 1,106 bytes, no frames. `game_view capture`
  failed on it (`no demo with data`).
- `check_game.txt`: all zero (`opening by 3:00 ... fav=0/10.7 mex=0/5.7 solar=0/4.7 cv=0/2.0 ...`), because no game was played.
  The swing.py label "games stopped by taskkill wrote 0-byte demos" is wrong here. Nothing was killed: the engine crashed
  in loading, and swing.py exited by itself.

## 4. Sight gaps

None to read. No frame was played, so there is no truth to set against what Anarvā knew.

## 5. Bottom line

- **A crash at load, in our new engine question.** `UnitDef_MoveData_getDepthMod` (added 74e2221) faults the engine on its
  first call. Every real game on every map will crash the same way until it is fixed. A one-game headless check after
  install would have caught it: "it compiles and the sims pass" did not test the live callback.
- **The in-memory games could not see it.** They answer engine questions from the model or a tape, so a new callback
  is only exercised live. Every new callback needs one live call before install, for example a headless load to frame 0.
- `check_game` and `game_view` say "stopped by taskkill" for any empty demo. They should name a crash when
  `results.json` says `crash`.
