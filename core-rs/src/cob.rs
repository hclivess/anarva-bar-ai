//! BAR's compiled unit scripts (`scripts/Units/*.cob`), run as Recoil runs them, so that what a script makes a unit wait
//! for (a builder's doors and turret before `set INBUILDSTANCE to 1`, a plant's yard, the piece it builds on) is read
//! from the game's own code and not from a hand table.
//!
//! Ported from Recoil `rts/Sim/Units/Scripts/`:
//! - [`CobFile`]: `CobFile.cpp` `CCobFile::CCobFile` (header, script names and offsets, piece names, static count, code);
//! - `Cob::exec`: `CobThread.cpp` `CCobThread::Tick` (every opcode of `CobOpCodes.h`);
//! - [`Cob::call`]: `CobInstance.cpp` `CCobInstance::RealCall` (a call-in runs at once, inline, and is only registered
//!   when it did not finish);
//! - [`Cob::tick`]: `UnitScriptEngine.cpp` `CUnitScriptEngine::Tick` = `CobEngine.cpp` `CCobEngine::Tick` (running
//!   threads, then sleepers woken) followed by `UnitScript.cpp` `CUnitScript::TickAllAnims` and `TickAnimFinished`
//!   (pieces stepped, waiting threads put on the waiting list);
//! - [`Cob::get`] / the script's `set`: `UnitScript.cpp` `CUnitScript::GetUnitVal` / `SetUnitVal`, the unit's state
//!   held as plain values the caller supplies; one not supplied reads 0 and is listed in [`Cob::blind`].
//!
//! One instance stands for one unit's `CCobInstance` with its share of the global `CCobEngine` (its threads, lists and
//! sleepers): the engine's lists only mix units by order, and no script reads another unit's threads, so a unit's
//! timing is the same alone. Thread ids count per instance; Recoil's count is global, which only orders ties among
//! one unit's threads the same way.
//!
//! Time (`Game.cpp` `CGame::SimFrame`): in frame `f` the units update first (`unitHandler.Update`, where call-ins such
//! as `StartBuilding` run) and the scripts tick after (`unitScriptEngine->Tick(1000 / GAME_SPEED)`). So a caller makes
//! frame `f`'s calls with [`Cob::call`]`(f, ..)` and then [`Cob::tick`]`(f)`. The engine's clock (`currentTime`, in ms)
//! grows 33 a tick, so it is `33 * f` during frame `f`'s unit update and `33 * (f + 1)` once its tick began.
//!
//! Not modelled (the caller's, read from [`Cob::sets`]): what a `set` makes the engine do besides holding the value
//! (ACTIVATION calling `Activate`/`Deactivate` again, BUGGER_OFF pushing units off the yard, YARD_OPEN's blocking map),
//! and every Lua call-out (answered as the engine answers without LuaRules).

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::Arc;

/// `GlobalConstants.h` `GAME_SPEED`: sim frames a second
pub const GAME_SPEED: i32 = 30;
/// `Game.cpp` `tickMs = 1000 / GAME_SPEED`: the ms one script tick adds to `CCobEngine::currentTime` (33, so a script's
/// second is 990 ms)
pub const TICK_MS: i32 = 1000 / GAME_SPEED;
/// `CUnitScript::TickAllAnims`: `tickRate = 1000 / deltaTime`, the divisor of every per-second speed (30)
const TICK_RATE: i32 = 1000 / TICK_MS;
/// `CobInstance.h`: a full turn is `COBSCALE` angle units, and a linear unit is `1 / COBSCALE` elmo
pub const COBSCALE: i32 = 65536;
const COBSCALE_HALF: i32 = COBSCALE / 2;
const COBSCALE_INV: f32 = 1.0 / COBSCALE as f32;
/// `CobInstance.h` `MAX_COB_ARGS`: the most arguments a call-in passes or reads back
pub const MAX_COB_ARGS: usize = 16;
/// `LuaHandle.h` `MAX_LUA_COB_ARGS`: the `LUA0..LUA9` slots of a thread
const MAX_LUA_COB_ARGS: usize = 10;

/// `MathConstants.h` `math::PI`, `TWOPI = PI * 2`, `THREEPI = PI * 3`, all `float`
const PI: f32 = std::f32::consts::PI;
const TWOPI: f32 = PI * 2.0;
const THREEPI: f32 = PI * 3.0;
/// `CobInstance.h` `TAANG2RAD = PI / COBSCALE_HALF`, `RAD2TAANG = COBSCALE_HALF / PI`
const TAANG2RAD: f32 = PI / COBSCALE_HALF as f32;
const RAD2TAANG: f32 = COBSCALE_HALF as f32 / PI;

/// The opcodes, `CobOpCodes.h`
#[allow(missing_docs)]
pub mod op {
    pub const MOVE: i32 = 0x10001000;
    pub const TURN: i32 = 0x10002000;
    pub const SPIN: i32 = 0x10003000;
    pub const STOP_SPIN: i32 = 0x10004000;
    pub const SHOW: i32 = 0x10005000;
    pub const HIDE: i32 = 0x10006000;
    pub const CACHE: i32 = 0x10007000;
    pub const DONT_CACHE: i32 = 0x10008000;
    pub const MOVE_NOW: i32 = 0x1000B000;
    pub const TURN_NOW: i32 = 0x1000C000;
    pub const SHADE: i32 = 0x1000D000;
    pub const DONT_SHADE: i32 = 0x1000E000;
    pub const EMIT_SFX: i32 = 0x1000F000;
    pub const SCALE: i32 = 0x100A0000;
    pub const SCALE_NOW: i32 = 0x100A1000;
    pub const WAIT_TURN: i32 = 0x10011000;
    pub const WAIT_MOVE: i32 = 0x10012000;
    pub const WAIT_SCALE: i32 = 0x100A2000;
    pub const SLEEP: i32 = 0x10013000;
    pub const PUSH_CONSTANT: i32 = 0x10021001;
    pub const PUSH_LOCAL_VAR: i32 = 0x10021002;
    pub const PUSH_STATIC: i32 = 0x10021004;
    pub const CREATE_LOCAL_VAR: i32 = 0x10022000;
    pub const POP_LOCAL_VAR: i32 = 0x10023002;
    pub const POP_STATIC: i32 = 0x10023004;
    pub const POP_STACK: i32 = 0x10024000;
    pub const ADD: i32 = 0x10031000;
    pub const SUB: i32 = 0x10032000;
    pub const MUL: i32 = 0x10033000;
    pub const DIV: i32 = 0x10034000;
    pub const MOD: i32 = 0x10034001;
    pub const BITWISE_AND: i32 = 0x10035000;
    pub const BITWISE_OR: i32 = 0x10036000;
    pub const BITWISE_XOR: i32 = 0x10037000;
    pub const BITWISE_NOT: i32 = 0x10038000;
    pub const RAND: i32 = 0x10041000;
    pub const GET_UNIT_VALUE: i32 = 0x10042000;
    pub const GET: i32 = 0x10043000;
    pub const SET_LESS: i32 = 0x10051000;
    pub const SET_LESS_OR_EQUAL: i32 = 0x10052000;
    pub const SET_GREATER: i32 = 0x10053000;
    pub const SET_GREATER_OR_EQUAL: i32 = 0x10054000;
    pub const SET_EQUAL: i32 = 0x10055000;
    pub const SET_NOT_EQUAL: i32 = 0x10056000;
    pub const LOGICAL_AND: i32 = 0x10057000;
    pub const LOGICAL_OR: i32 = 0x10058000;
    pub const LOGICAL_XOR: i32 = 0x10059000;
    pub const LOGICAL_NOT: i32 = 0x1005A000;
    pub const START: i32 = 0x10061000;
    pub const CALL: i32 = 0x10062000;
    pub const REAL_CALL: i32 = 0x10062001;
    pub const LUA_CALL: i32 = 0x10062002;
    pub const BATCH_LUA: i32 = 0x10062004;
    pub const JUMP: i32 = 0x10064000;
    pub const RETURN: i32 = 0x10065000;
    pub const JUMP_NOT_EQUAL: i32 = 0x10066000;
    pub const SIGNAL: i32 = 0x10067000;
    pub const SET_SIGNAL_MASK: i32 = 0x10068000;
    pub const EXPLODE: i32 = 0x10071000;
    pub const PLAY_SOUND: i32 = 0x10072000;
    pub const SET: i32 = 0x10082000;
    pub const ATTACH: i32 = 0x10083000;
    pub const DROP: i32 = 0x10084000;
    pub const SIGNATURE_LUA: i32 = 0x10090000;
}

/// The unit values a script reads with `get` and writes with `set`, `CobDefines.h`
#[allow(missing_docs)]
pub mod val {
    pub const ACTIVATION: i32 = 1;
    pub const STANDINGMOVEORDERS: i32 = 2;
    pub const STANDINGFIREORDERS: i32 = 3;
    pub const HEALTH: i32 = 4;
    pub const INBUILDSTANCE: i32 = 5;
    pub const BUSY: i32 = 6;
    pub const PIECE_XZ: i32 = 7;
    pub const PIECE_Y: i32 = 8;
    pub const UNIT_XZ: i32 = 9;
    pub const UNIT_Y: i32 = 10;
    pub const UNIT_HEIGHT: i32 = 11;
    pub const XZ_ATAN: i32 = 12;
    pub const XZ_HYPOT: i32 = 13;
    pub const ATAN: i32 = 14;
    pub const HYPOT: i32 = 15;
    pub const GROUND_HEIGHT: i32 = 16;
    pub const BUILD_PERCENT_LEFT: i32 = 17;
    pub const YARD_OPEN: i32 = 18;
    pub const BUGGER_OFF: i32 = 19;
    pub const ARMORED: i32 = 20;
    pub const IN_WATER: i32 = 28;
    pub const CURRENT_SPEED: i32 = 29;
    pub const VETERAN_LEVEL: i32 = 32;
    pub const ON_ROAD: i32 = 34;
    pub const MAX_ID: i32 = 70;
    pub const MY_ID: i32 = 71;
    pub const UNIT_TEAM: i32 = 72;
    pub const UNIT_BUILD_PERCENT_LEFT: i32 = 73;
    pub const UNIT_ALLIED: i32 = 74;
    pub const MAX_SPEED: i32 = 75;
    pub const CLOAKED: i32 = 76;
    pub const WANT_CLOAK: i32 = 77;
    pub const GROUND_WATER_HEIGHT: i32 = 78;
    pub const UPRIGHT: i32 = 79;
    pub const POW: i32 = 80;
    pub const PRINT: i32 = 81;
    pub const HEADING: i32 = 82;
    pub const TARGET_ID: i32 = 83;
    pub const LAST_ATTACKER_ID: i32 = 84;
    pub const PLAY_SOUND: i32 = 101;
    pub const LUA0: i32 = 110;
    pub const LUA9: i32 = 119;
    pub const COB_MIN: i32 = 131;
    pub const COB_MAX: i32 = 132;
    pub const ABS: i32 = 133;
    pub const GAME_FRAME: i32 = 134;
    pub const KSIN: i32 = 135;
    pub const KCOS: i32 = 136;
    pub const KTAN: i32 = 137;
    pub const SQRT: i32 = 138;
    pub const PIECE_HEADING: i32 = 139;
    pub const PIECE_PITCH: i32 = 140;

    /// A code's `CobDefines.h` name, "?" for one it does not name
    pub fn name(code: i32) -> &'static str {
        match code {
            1 => "ACTIVATION",
            2 => "STANDINGMOVEORDERS",
            3 => "STANDINGFIREORDERS",
            4 => "HEALTH",
            5 => "INBUILDSTANCE",
            6 => "BUSY",
            7 => "PIECE_XZ",
            8 => "PIECE_Y",
            9 => "UNIT_XZ",
            10 => "UNIT_Y",
            11 => "UNIT_HEIGHT",
            12 => "XZ_ATAN",
            13 => "XZ_HYPOT",
            14 => "ATAN",
            15 => "HYPOT",
            16 => "GROUND_HEIGHT",
            17 => "BUILD_PERCENT_LEFT",
            18 => "YARD_OPEN",
            19 => "BUGGER_OFF",
            20 => "ARMORED",
            28 => "IN_WATER",
            29 => "CURRENT_SPEED",
            32 => "VETERAN_LEVEL",
            34 => "ON_ROAD",
            70 => "MAX_ID",
            71 => "MY_ID",
            72 => "UNIT_TEAM",
            73 => "UNIT_BUILD_PERCENT_LEFT",
            74 => "UNIT_ALLIED",
            75 => "MAX_SPEED",
            76 => "CLOAKED",
            77 => "WANT_CLOAK",
            78 => "GROUND_WATER_HEIGHT",
            79 => "UPRIGHT",
            80 => "POW",
            81 => "PRINT",
            82 => "HEADING",
            83 => "TARGET_ID",
            84 => "LAST_ATTACKER_ID",
            85 => "LOS_RADIUS",
            86 => "AIR_LOS_RADIUS",
            87 => "RADAR_RADIUS",
            88 => "JAMMER_RADIUS",
            89 => "SONAR_RADIUS",
            90 => "SONAR_JAM_RADIUS",
            91 => "SEISMIC_RADIUS",
            92 => "DO_SEISMIC_PING",
            93 => "CURRENT_FUEL",
            94 => "TRANSPORT_ID",
            95 => "SHIELD_POWER",
            96 => "STEALTH",
            97 => "CRASHING",
            98 => "CHANGE_TARGET",
            99 => "CEG_DAMAGE",
            100 => "COB_ID",
            101 => "PLAY_SOUND",
            102 => "KILL_UNIT",
            106 => "SET_WEAPON_UNIT_TARGET",
            107 => "SET_WEAPON_GROUND_TARGET",
            108 => "SONAR_STEALTH",
            109 => "REVERSING",
            120 => "FLANK_B_MODE",
            121 => "FLANK_B_DIR",
            122 => "FLANK_B_MOBILITY_ADD",
            123 => "FLANK_B_MAX_DAMAGE",
            124 => "FLANK_B_MIN_DAMAGE",
            125 => "WEAPON_RELOADSTATE",
            126 => "WEAPON_RELOADTIME",
            127 => "WEAPON_ACCURACY",
            128 => "WEAPON_SPRAY",
            129 => "WEAPON_RANGE",
            130 => "WEAPON_PROJECTILE_SPEED",
            131 => "MIN",
            132 => "MAX",
            133 => "ABS",
            134 => "GAME_FRAME",
            135 => "KSIN",
            136 => "KCOS",
            137 => "KTAN",
            138 => "SQRT",
            139 => "PIECE_HEADING",
            140 => "PIECE_PITCH",
            _ => "?",
        }
    }
}

/// The codes `CobDefines.h` names run 0..=140: the size of the value table (the shared variables, 1024..5119, are not
/// read by `GetUnitVal` and fall to its default)
const VALS: usize = 141;

/// A parsed `.cob` (`CCobFile`)
#[derive(Debug)]
pub struct CobFile {
    pub name: String,
    /// script names, in file order: a script's id is its index
    pub scripts: Vec<String>,
    /// each script's first code word
    offsets: Vec<usize>,
    /// each script's length in words (`scriptLengths`: the next one's offset less its own; a zero length is never run)
    lengths: Vec<i32>,
    /// the script is a Lua call-out: `CCobThread::Tick` `CALL` turns a call to a `lua_` name into `LUA_CALL`
    lua: Vec<bool>,
    /// piece names, lowercased as `CCobFile` does; a piece's script index is its position
    pub pieces: Vec<String>,
    pub statics: usize,
    /// the code words from `OffsetToScriptCode` to the end, with the 4 spare words `CCobFile` adds
    code: Vec<i32>,
}

impl CobFile {
    /// Parse a `.cob`'s bytes (`CCobFile::CCobFile`). The header is 13 little-endian ints (`COBHeader`): version, script
    /// count, piece count, total script length, static count, unused, then the byte offsets of the script code index
    /// array, the script name offset array, the piece name offset array and the code.
    pub fn parse(name: &str, bytes: &[u8]) -> Result<CobFile, String> {
        let word = |at: usize| -> Result<i32, String> {
            bytes
                .get(at..at + 4)
                .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .ok_or_else(|| format!("{name}: read past the end at byte {at}"))
        };
        let cstr = |at: usize| -> Result<String, String> {
            let tail = bytes.get(at..).ok_or_else(|| format!("{name}: name offset {at} past the end"))?;
            let end = tail.iter().position(|&c| c == 0).unwrap_or(tail.len());
            Ok(String::from_utf8_lossy(&tail[..end]).into_owned())
        };
        let n_scripts = word(4)?.max(0) as usize;
        let n_pieces = word(8)?.max(0) as usize;
        let total_len = word(12)?;
        let statics = word(16)?.max(0) as usize;
        let code_index = word(24)? as usize;
        let script_names = word(28)? as usize;
        let piece_names = word(32)? as usize;
        let code_at = word(36)? as usize;
        if n_scripts == 0 {
            return Err(format!("{name}: no scripts"));
        }
        if code_at > bytes.len() {
            return Err(format!("{name}: code offset past the end"));
        }
        // the rest of the file as words, plus 4 spare words (`codeWords = codeBytes / 4 + 4`), zero-filled
        let code_bytes = bytes.len() - code_at;
        let mut code = vec![0i32; code_bytes / 4 + 4];
        for (i, chunk) in bytes[code_at..].chunks(4).enumerate() {
            let mut w = [0u8; 4];
            w[..chunk.len()].copy_from_slice(chunk);
            code[i] = i32::from_le_bytes(w);
        }
        let mut scripts = Vec::with_capacity(n_scripts);
        let mut offsets = Vec::with_capacity(n_scripts);
        for i in 0..n_scripts {
            scripts.push(cstr(word(script_names + i * 4)? as usize)?);
            offsets.push(word(code_index + i * 4)?.max(0) as usize);
        }
        let mut lengths: Vec<i32> = offsets.windows(2).map(|w| w[1] as i32 - w[0] as i32).collect();
        lengths.push(total_len - offsets[n_scripts - 1] as i32);
        // `CCobFile`: a Lua call-out by its name, or by the signature word in place of code
        let lua = (0..n_scripts)
            .map(|i| scripts[i].starts_with("lua_") || code.get(offsets[i]) == Some(&op::SIGNATURE_LUA))
            .collect();
        let mut pieces = Vec::with_capacity(n_pieces);
        for i in 0..n_pieces {
            pieces.push(cstr(word(piece_names + i * 4)? as usize)?.to_lowercase());
        }
        Ok(CobFile { name: name.to_string(), scripts, offsets, lengths, lua, pieces, statics, code })
    }

    /// A script's id by its exact name (`CCobFile::GetFunctionId`), None when the file has none
    pub fn script(&self, name: &str) -> Option<usize> {
        self.scripts.iter().position(|s| s == name)
    }

    /// A piece's script index by its (lowercase) name
    pub fn piece(&self, name: &str) -> Option<usize> {
        self.pieces.iter().position(|p| p == name)
    }
}

/// `CCobThread::State`
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum State {
    #[default]
    Init,
    Sleep,
    Run,
    Dead,
    WaitTurn,
    WaitMove,
    WaitScale,
}

/// `CUnitScript::AnimType`, in the engine's order (`ATurn` 0, `ASpin` 1, `AMove` 2, `AScale` 3): it sorts the
/// animations each tick and so orders the threads they wake
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Kind {
    Turn = 0,
    Spin = 1,
    Move = 2,
    Scale = 3,
}

/// `CCobThread::CallInfo`
#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    /// -1: the thread's own first function, whose `return` ends it
    ret: i64,
    top: usize,
}

/// One thread (`CCobThread`); its stacks are kept when it dies and given to the next (`freeDataStacks`)
#[derive(Clone, Debug)]
struct Thread {
    id: i32,
    pc: usize,
    wake: i32,
    params: i32,
    ret: i32,
    mask: i32,
    wait_piece: i32,
    wait_axis: i32,
    state: State,
    lua: [i32; MAX_LUA_COB_ARGS],
    calls: Vec<Frame>,
    data: Vec<i32>,
}

impl Default for Thread {
    fn default() -> Self {
        Thread {
            id: -1,
            pc: 0,
            wake: 0,
            params: 0,
            ret: -1,
            mask: 0,
            wait_piece: -1,
            wait_axis: -1,
            state: State::Init,
            lua: [0; MAX_LUA_COB_ARGS],
            calls: Vec::new(),
            data: Vec::new(),
        }
    }
}

impl Thread {
    /// `CCobThread::PopDataStack`: an empty stack pops 0
    fn pop(&mut self) -> i32 {
        self.data.pop().unwrap_or(0)
    }
}

/// One animation (`CUnitScript::AnimInfo`); angles in radians, moves in elmos, speeds per second
#[derive(Clone, Copy, Debug)]
struct Anim {
    kind: Kind,
    axis: i32,
    piece: i32,
    speed: f32,
    dest: f32,
    accel: f32,
    done: bool,
    waiting: bool,
}

/// A script piece's pose (the `LocalModelPiece` fields a script moves). `pos` is the offset from the model's own:
/// `AddAnim` adds `original->offset` to a move's destination and `MoveToward` steps the same difference, so the runner
/// carries it without the model
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub rot: [f32; 3],
    pub pos: [f32; 3],
    pub scale: f32,
    pub visible: bool,
}

/// What a script asked that the caller did not supply, read as `GetUnitVal`'s 0, with counts
#[derive(Clone, Debug, Default)]
pub struct Blind {
    /// (`get` code, times)
    pub gets: Vec<(i32, u32)>,
    /// (`set` code the runner has no meaning for, times)
    pub sets: Vec<(i32, u32)>,
    /// (Lua call-out script id, times): a `lua_` call or `BATCH_LUA`; without LuaRules the engine answers
    /// `luaArgs[0] = 0`, as here
    pub lua: Vec<(usize, u32)>,
    /// `rand` draws taken without a hook (each the low bound)
    pub rand: u32,
}

fn count<K: PartialEq>(list: &mut Vec<(K, u32)>, k: K) {
    match list.iter_mut().find(|(c, _)| *c == k) {
        Some((_, n)) => *n += 1,
        None => list.push((k, 1)),
    }
}

/// A script's `set` as it happened: the frame, the code, the value given and the value the unit holds after
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Set {
    pub frame: i32,
    pub code: i32,
    pub given: i32,
    pub held: i32,
}

/// What a call-in left (`CCobInstance::RealCall`)
#[derive(Clone, Copy, Debug)]
pub struct Called {
    /// the file has the script
    pub found: bool,
    /// it finished within the call (`newThread.Tick() == 0`); else its thread lives on, registered
    pub done: bool,
    /// when done, the argument slots read back from the stack bottom (`args[i] = GetStackVal(i)`, the slots past what
    /// the stack holds 0); `out[0]` answers a query such as `QueryBuildInfo`
    pub out: [i32; MAX_COB_ARGS],
    /// the `return` value, -1 without one
    pub ret: i32,
}

/// `gsRNG.NextInt(n)`: a draw in `[0, n)` from the caller's state
pub type RandHook = fn(&mut u64, u32) -> u32;

/// One unit's script (`CCobInstance` with its share of `CCobEngine`)
#[derive(Clone)]
pub struct Cob {
    pub file: Arc<CobFile>,
    statics: Vec<i32>,
    pieces: Vec<Piece>,
    anims: Vec<Anim>,
    /// finished animations with a thread waiting on them, between the two halves of the tick (`doneAnims`)
    done: Vec<Anim>,
    /// registered threads in `threadIDs` order (`AddThreadID` pushes, `RemoveThreadID` erases in place)
    threads: Vec<Thread>,
    /// `tickAddedThreads`: started by `START`, registered at the next `ProcessQueuedThreads`
    added: Vec<Thread>,
    /// `tickRemovedThreads`: killed by a `signal`
    removed: Vec<i32>,
    running: Vec<i32>,
    waiting: Vec<i32>,
    /// (wake time, id), least first (`CCobThreadComp`)
    sleeping: BinaryHeap<Reverse<(i32, i32)>>,
    /// stacks of dead threads (`freeDataStacks`, `freeCallStacks`)
    spare: Vec<Thread>,
    /// `CCobEngine::currentTime`, ms
    now: i32,
    /// `gs->frameNum` as the script sees it
    frame: i32,
    counter: i32,
    vals: [i32; VALS],
    known: [bool; VALS],
    /// the yard can't open (`CanOpenYard` false: something stands in it): `set YARD_OPEN to 1` leaves it shut
    pub yard_blocked: bool,
    /// None: every draw is the low bound, counted in `blind.rand`
    pub rand: Option<RandHook>,
    pub rand_state: u64,
    /// every `set` the script made, for the caller to read and clear
    pub sets: Vec<Set>,
    pub blind: Blind,
    /// script errors (`ShowError`): count and the last one
    pub errors: u32,
    pub last_error: String,
}

impl Cob {
    /// A new instance (`CCobInstance::Init`): statics 0, pieces at rest, no thread. The values the engine owns and the
    /// script sets start as a new `CUnit` holds them (`inBuildStance`, `yardOpen`, `busy`, `armoredState` false)
    pub fn new(file: Arc<CobFile>) -> Cob {
        let n = file.pieces.len();
        let mut known = [false; VALS];
        for c in [val::INBUILDSTANCE, val::YARD_OPEN, val::BUSY, val::ARMORED] {
            known[c as usize] = true;
        }
        Cob {
            statics: vec![0; file.statics],
            pieces: vec![Piece { rot: [0.0; 3], pos: [0.0; 3], scale: 1.0, visible: true }; n],
            anims: Vec::with_capacity(n),
            done: Vec::with_capacity(n),
            threads: Vec::new(),
            added: Vec::new(),
            removed: Vec::new(),
            running: Vec::new(),
            waiting: Vec::new(),
            sleeping: BinaryHeap::new(),
            spare: Vec::new(),
            now: 0,
            frame: 0,
            counter: 0,
            vals: [0; VALS],
            known,
            yard_blocked: false,
            rand: None,
            rand_state: 0,
            sets: Vec::new(),
            blind: Blind::default(),
            errors: 0,
            last_error: String::new(),
            file,
        }
    }

    /// A unit value as the unit holds it
    pub fn value(&self, code: i32) -> i32 {
        self.vals.get(code as usize).copied().unwrap_or(0)
    }

    /// Supply a unit value from the world (MAX_SPEED in `COBSCALE` elmo a frame, HEADING in angle units, HEALTH in %,
    /// ...), so it is no longer blind; also how an engine change is told (`OpenBlockingYard` setting YARD_OPEN)
    pub fn set_value(&mut self, code: i32, v: i32) {
        if let Some(slot) = self.vals.get_mut(code as usize) {
            *slot = v;
            self.known[code as usize] = true;
        }
    }

    pub fn piece(&self, i: usize) -> Option<&Piece> {
        self.pieces.get(i)
    }

    pub fn static_var(&self, i: usize) -> i32 {
        self.statics.get(i).copied().unwrap_or(0)
    }

    /// No thread can run and no piece moves: a tick changes nothing (the engine ticks no anim of it and has none of its
    /// threads on its lists). A thread waiting on a piece that never moves is no work
    pub fn idle(&self) -> bool {
        self.quiet() && self.sleeping.is_empty()
    }

    /// Nothing moves and no thread is due this tick: only sleepers are left (a smoke loop sleeps forever)
    pub fn quiet(&self) -> bool {
        self.anims.is_empty()
            && self.running.is_empty()
            && self.waiting.is_empty()
            && self.added.is_empty()
            && self.removed.is_empty()
    }

    /// At rest as a player sees it: no thread due and nothing moving but spins already at their speed with no one
    /// waiting on them (a light left spinning forever, as `corack`'s `StopBuilding` leaves its cage lights). Unlike
    /// [`Cob::idle`], ticking it still steps those spins
    pub fn settled(&self) -> bool {
        self.running.is_empty()
            && self.waiting.is_empty()
            && self.added.is_empty()
            && self.removed.is_empty()
            && self.anims.iter().all(|a| a.kind == Kind::Spin && a.speed == a.dest && !a.waiting)
    }

    /// The first frame from `frame` on whose tick does anything: `frame` while a piece moves or a thread is due, else
    /// the tick that wakes the first sleeper (`WakeSleepingThreads`: its wake time under the clock), None when idle.
    /// Ticks before it may be skipped: the clock is read from the frame number
    pub fn next_tick(&self, frame: i32) -> Option<i32> {
        if !self.quiet() {
            return Some(frame);
        }
        // frame k's tick runs at currentTime = TICK_MS * (k + 1) and wakes a sleeper whose wake time is under it
        self.sleeping.peek().map(|Reverse((wt, _))| wt.div_euclid(TICK_MS).max(frame))
    }

    // ---------------------------------------------------------------- call-ins (`CCobInstance`)

    /// Run a script by name as a call-in in frame `frame`'s unit update (`CCobInstance::Call` -> `RealCall`): it runs at
    /// once until it ends, sleeps or waits; if it did not end, its thread is registered and goes on in the ticks. A
    /// missing script answers `found: false`, `ret -1`, as `RealCall` does
    pub fn call(&mut self, frame: i32, name: &str, args: &[i32]) -> Called {
        match self.file.script(name) {
            Some(f) => self.call_id(frame, f, args),
            None => Called { found: false, done: true, out: [0; MAX_COB_ARGS], ret: -1 },
        }
    }

    /// `CCobInstance::RealCall` by script id
    pub fn call_id(&mut self, frame: i32, function: usize, args: &[i32]) -> Called {
        self.frame = frame;
        self.now = self.now.max(TICK_MS * frame);
        let n = args.len().min(MAX_COB_ARGS);
        let mut t = self.new_thread();
        t.id = self.gen_id();
        // `CCobThread::Start(functionId, 0, args, false)`: not scheduled, run here
        t.state = State::Run;
        t.pc = self.file.offsets[function];
        t.params = n as i32;
        t.calls.push(Frame { ret: -1, top: 0 });
        t.data.extend_from_slice(&args[..n]);
        let mut out = [0; MAX_COB_ARGS];
        let mut ret = -1;
        let alive = self.exec(&mut t, false);
        if !alive {
            // `CheckStack(numArgs)`: what the stack holds, at most the arguments given; the rest read 0
            let back = n.min(t.data.len());
            out[..back].copy_from_slice(&t.data[..back]);
            ret = t.ret;
            self.free(t);
        } else {
            // `cobEngine->AddThread`: registered (a sleeper is already on the sleep queue from `SLEEP`)
            self.threads.push(t);
        }
        self.process_queued();
        Called { found: true, done: !alive, out, ret }
    }

    /// `CCobInstance::Create`: `Create`, then `SetMaxReloadTime` with the longest weapon reload in ms (0 without
    /// weapons)
    pub fn create(&mut self, frame: i32, max_reload_ms: i32) {
        self.call(frame, "Create", &[]);
        self.call(frame, "SetMaxReloadTime", &[max_reload_ms]);
    }

    /// `CCobInstance::StartBuilding(heading, pitch)`, a builder's: in radians, as `CBuilder::ScriptStartBuilding` gives
    /// them (`ClampRadPi(h - heading)`, `p - pitch`), each turned to a 16-bit angle (`RadAngleToCobShort`)
    pub fn start_building(&mut self, frame: i32, heading: f32, pitch: f32) -> Called {
        self.call(frame, "StartBuilding", &[rad_to_cob_short(heading), rad_to_cob_short(pitch)])
    }

    /// `CCobInstance::QueryBuildInfo`: the piece a plant builds on (`args = {1, -1}`), -1 when the script has none
    pub fn query_build_info(&mut self, frame: i32) -> i32 {
        let c = self.call(frame, "QueryBuildInfo", &[-1]);
        if c.found && c.done {
            c.out[0]
        } else {
            -1
        }
    }

    /// `CCobInstance::QueryNanoPiece`: the piece the next nano beam leaves from (`args = {1, -1}`)
    pub fn query_nano_piece(&mut self, frame: i32) -> i32 {
        let c = self.call(frame, "QueryNanoPiece", &[-1]);
        if c.found && c.done {
            c.out[0]
        } else {
            -1
        }
    }

    // ---------------------------------------------------------------- the tick (`CUnitScriptEngine::Tick`)

    /// Frame `frame`'s script tick, after its unit update: `CCobEngine::Tick(33)` (the clock steps; the running list
    /// runs and the waiting list becomes the next tick's running list; queued threads are taken in; sleepers whose
    /// time is past run; queued threads again), then `TickAllAnims` (every animation steps one frame) and
    /// `TickAnimFinished` (threads waiting on a finished one go on the waiting list, so they run two ticks later).
    /// Allocates nothing once its lists have grown; an idle instance returns at once
    pub fn tick(&mut self, frame: i32) {
        self.frame = frame;
        self.now = self.now.max(TICK_MS * (frame + 1));
        if self.idle() {
            return;
        }
        // `TickRunningThreads`
        let mut running = std::mem::take(&mut self.running);
        for &id in &running {
            self.tick_thread(id);
        }
        running.clear();
        // `std::swap(runningThreadIDs, waitingThreadIDs)`: a thread never runs twice in one tick
        self.running = std::mem::replace(&mut self.waiting, running);
        self.process_queued();
        // `WakeSleepingThreads`
        while let Some(&Reverse((_, id))) = self.sleeping.peek() {
            let Some(i) = self.threads.iter().position(|t| t.id == id) else {
                self.sleeping.pop();
                continue;
            };
            // the thread's own wake time, as the engine reads it
            if self.threads[i].wake >= self.now {
                break;
            }
            self.sleeping.pop();
            match self.threads[i].state {
                State::Sleep => {
                    self.threads[i].state = State::Run;
                    self.tick_thread(id);
                }
                State::Dead => self.remove_thread(id),
                _ => self.error("sleeper in an unknown state"),
            }
        }
        self.process_queued();
        self.tick_anims();
        // `TickAnimFinished`, in the sorted order of the step
        let done = std::mem::take(&mut self.done);
        for a in &done {
            self.anim_finished(a.kind, a.piece, a.axis);
        }
        self.done = done;
    }

    /// `CCobEngine::TickThread`: run a registered thread; one that ends is removed (`RemoveThread`)
    fn tick_thread(&mut self, id: i32) {
        let Some(i) = self.threads.iter().position(|t| t.id == id) else { return };
        // taken out while it runs, its slot left with id -1 (no signal or wake matches it); `exec` handles a signal
        // to itself
        let mut t = std::mem::take(&mut self.threads[i]);
        let alive = self.exec(&mut t, true);
        if alive {
            self.threads[i] = t;
        } else {
            self.threads.remove(i);
            self.free(t);
        }
    }

    /// `CCobEngine::ProcessQueuedThreads`: signalled threads leave, started threads join
    fn process_queued(&mut self) {
        while let Some(id) = self.removed.pop() {
            self.remove_thread(id);
        }
        // in the order they were started
        self.threads.append(&mut self.added);
    }

    fn remove_thread(&mut self, id: i32) {
        if let Some(i) = self.threads.iter().position(|t| t.id == id) {
            let t = self.threads.remove(i);
            self.free(t);
        }
    }

    /// `CCobEngine::GenThreadID`
    fn gen_id(&mut self) -> i32 {
        self.counter += 1;
        self.counter - 1
    }

    fn new_thread(&mut self) -> Thread {
        let mut t = self.spare.pop().unwrap_or_default();
        let (calls, data) = (std::mem::take(&mut t.calls), std::mem::take(&mut t.data));
        Thread { calls, data, ..Thread::default() }
    }

    fn free(&mut self, mut t: Thread) {
        t.calls.clear();
        t.data.clear();
        self.spare.push(t);
    }

    fn error(&mut self, msg: &str) {
        self.errors += 1;
        self.last_error = format!("{} frame {}: {msg}", self.file.name, self.frame);
    }

    // ---------------------------------------------------------------- the VM (`CCobThread::Tick`)

    /// Run a thread until it ends, sleeps or waits; true: it lives on. `registered`: it is in the registry, so a
    /// `signal` reaches it (a call-in's thread is not during its first run, `RealCall`)
    fn exec(&mut self, t: &mut Thread, registered: bool) -> bool {
        if t.state == State::Dead {
            return false;
        }
        t.state = State::Run;
        let file = Arc::clone(&self.file);
        let code = &file.code;
        // `GET_LONG_PC`: `code.at(pc++)`, which throws past the end; the thread dies
        macro_rules! next {
            () => {
                match code.get(t.pc) {
                    Some(&w) => {
                        t.pc += 1;
                        w
                    }
                    None => {
                        self.error("code read past the end");
                        t.state = State::Dead;
                        return false;
                    }
                }
            };
        }
        while t.state == State::Run {
            let opcode = next!();
            match opcode {
                op::PUSH_CONSTANT => {
                    let v = next!();
                    t.data.push(v);
                }
                op::SLEEP => {
                    let ms = t.pop();
                    t.wake = self.now.wrapping_add(ms);
                    t.state = State::Sleep;
                    self.sleeping.push(Reverse((t.wake, t.id)));
                    return true;
                }
                op::SPIN => {
                    let (p, a) = (next!(), next!());
                    let speed = t.pop();
                    let accel = t.pop();
                    // `CCobInstance::Spin`: z spins the other way
                    let speed = if a == 2 { speed.wrapping_neg() } else { speed };
                    self.spin(p, a, speed as f32 * TAANG2RAD, accel as f32 * TAANG2RAD);
                }
                op::STOP_SPIN => {
                    let (p, a) = (next!(), next!());
                    let decel = t.pop();
                    self.stop_spin(p, a, decel as f32 * TAANG2RAD);
                }
                op::RETURN => {
                    t.ret = t.pop();
                    let f = t.calls.last().copied().unwrap_or(Frame { ret: -1, top: 0 });
                    if f.ret == -1 {
                        // the stack stays for the caller to read
                        t.state = State::Dead;
                        return false;
                    }
                    t.pc = f.ret as usize;
                    if t.data.len() > f.top {
                        t.data.truncate(f.top);
                    }
                    t.calls.pop();
                }
                op::SHADE | op::DONT_SHADE | op::CACHE | op::DONT_CACHE => {
                    next!();
                }
                op::SIGNATURE_LUA => {
                    self.error("entered a lua method reference");
                    t.state = State::Dead;
                    return false;
                }
                op::BATCH_LUA => {
                    // `DeferredCall`: its arguments leave the stack; without LuaRules it answers 0
                    let (f, n) = (next!(), next!());
                    let keep = t.data.len().saturating_sub(n.max(0) as usize);
                    t.data.truncate(keep);
                    t.ret = 0;
                    count(&mut self.blind.lua, f.max(0) as usize);
                }
                op::CALL | op::REAL_CALL | op::LUA_CALL => {
                    let (f, n) = (next!(), next!());
                    let Some(&len) = file.lengths.get(f as usize) else {
                        self.error("call of a script that is not there");
                        t.state = State::Dead;
                        return false;
                    };
                    if opcode == op::LUA_CALL || (opcode == op::CALL && file.lua[f as usize]) {
                        // `LuaCall`: the top n values are the Lua arguments and leave the stack; without LuaRules
                        // `luaArgs[0] = 0` (the call failed)
                        let size = t.data.len() as i32;
                        let start = (size - n).max(0);
                        let end = size.min(start + n.min(MAX_LUA_COB_ARGS as i32));
                        for (a, i) in (start..end).enumerate() {
                            t.lua[a] = t.data[i as usize];
                        }
                        t.lua[0] = 0;
                        t.data.truncate(if n >= size { 0 } else { (size - n) as usize });
                        t.ret = t.lua[0];
                        count(&mut self.blind.lua, f as usize);
                        continue;
                    }
                    // zero-length functions are not called
                    if len == 0 {
                        continue;
                    }
                    let top = t.data.len().saturating_sub(n.max(0) as usize);
                    t.calls.push(Frame { ret: t.pc as i64, top });
                    t.params = n;
                    t.pc = file.offsets[f as usize];
                }
                op::POP_STATIC => {
                    let i = next!();
                    let v = t.pop();
                    if let Some(s) = self.statics.get_mut(i as usize) {
                        *s = v;
                    }
                }
                op::POP_STACK => {
                    t.pop();
                }
                op::START => {
                    let (f, n) = (next!(), next!());
                    let Some(&len) = file.lengths.get(f as usize) else {
                        self.error("start of a script that is not there");
                        t.state = State::Dead;
                        return false;
                    };
                    if len == 0 {
                        continue;
                    }
                    let mut s = self.new_thread();
                    s.id = self.gen_id();
                    // `InitStack`: n values popped off the caller and pushed, one by one (so they arrive reversed)
                    for _ in 0..n.max(0) {
                        let v = t.pop();
                        s.data.push(v);
                    }
                    // `Start(r1, signalMask, {0}, true)`: the parent's mask, no parameter count, on the waiting list
                    s.state = State::Run;
                    s.pc = file.offsets[f as usize];
                    s.params = 0;
                    s.mask = t.mask;
                    s.calls.push(Frame { ret: -1, top: 0 });
                    self.waiting.push(s.id);
                    // `QueueAddThread`
                    self.added.push(s);
                }
                op::CREATE_LOCAL_VAR => {
                    if t.params == 0 {
                        t.data.push(0);
                    } else {
                        t.params -= 1;
                    }
                }
                op::GET_UNIT_VALUE => {
                    let c = t.pop();
                    let v = if (val::LUA0..=val::LUA9).contains(&c) {
                        t.lua[(c - val::LUA0) as usize]
                    } else {
                        self.get(c, 0, 0, 0, 0)
                    };
                    t.data.push(v);
                }
                op::JUMP_NOT_EQUAL => {
                    let to = next!();
                    if t.pop() == 0 {
                        t.pc = to as usize;
                    }
                }
                op::JUMP => {
                    t.pc = next!() as usize;
                }
                op::POP_LOCAL_VAR => {
                    let i = next!();
                    let v = t.pop();
                    let at = t.calls.last().map_or(0, |f| f.top) + i as usize;
                    match t.data.get_mut(at) {
                        Some(s) => *s = v,
                        None => self.error("local variable out of the stack"),
                    }
                }
                op::PUSH_LOCAL_VAR => {
                    let i = next!();
                    let at = t.calls.last().map_or(0, |f| f.top) + i as usize;
                    let v = match t.data.get(at) {
                        Some(&v) => v,
                        None => {
                            self.error("local variable out of the stack");
                            0
                        }
                    };
                    t.data.push(v);
                }
                op::BITWISE_AND => {
                    let (a, b) = (t.pop(), t.pop());
                    t.data.push(a & b);
                }
                op::BITWISE_OR => {
                    let (a, b) = (t.pop(), t.pop());
                    t.data.push(a | b);
                }
                op::BITWISE_XOR => {
                    let (a, b) = (t.pop(), t.pop());
                    t.data.push(a ^ b);
                }
                op::BITWISE_NOT => {
                    let a = t.pop();
                    t.data.push(!a);
                }
                op::EXPLODE | op::PLAY_SOUND => {
                    // pieces flung or a sound: nothing the timing reads
                    next!();
                    t.pop();
                }
                op::PUSH_STATIC => {
                    let i = next!();
                    // out of range pushes nothing, as the engine does
                    if let Some(&v) = self.statics.get(i as usize) {
                        t.data.push(v);
                    }
                }
                op::SET_NOT_EQUAL => {
                    let (a, b) = (t.pop(), t.pop());
                    t.data.push((a != b) as i32);
                }
                op::SET_EQUAL => {
                    let (a, b) = (t.pop(), t.pop());
                    t.data.push((a == b) as i32);
                }
                op::SET_LESS | op::SET_LESS_OR_EQUAL | op::SET_GREATER | op::SET_GREATER_OR_EQUAL => {
                    let r2 = t.pop();
                    let r1 = t.pop();
                    let v = match opcode {
                        op::SET_LESS => r1 < r2,
                        op::SET_LESS_OR_EQUAL => r1 <= r2,
                        op::SET_GREATER => r1 > r2,
                        _ => r1 >= r2,
                    };
                    t.data.push(v as i32);
                }
                op::RAND => {
                    let hi = t.pop();
                    let lo = t.pop();
                    // `gsRNG.NextInt(r2 - r1 + 1) + r1`
                    let n = hi.wrapping_sub(lo).wrapping_add(1) as u32;
                    let d = match self.rand {
                        Some(h) => h(&mut self.rand_state, n),
                        None => {
                            self.blind.rand += 1;
                            0
                        }
                    };
                    t.data.push((d as i32).wrapping_add(lo));
                }
                op::EMIT_SFX => {
                    t.pop();
                    next!();
                }
                op::MUL => {
                    let (a, b) = (t.pop(), t.pop());
                    t.data.push(a.wrapping_mul(b));
                }
                op::SIGNAL => {
                    let s = t.pop();
                    self.signal(s);
                    // `CCobInstance::Signal` walks `threadIDs`: a registered thread can kill itself
                    if registered && s & t.mask != 0 {
                        t.state = State::Dead;
                        self.removed.push(t.id);
                    }
                }
                op::SET_SIGNAL_MASK => {
                    t.mask = t.pop();
                }
                op::TURN => {
                    let dest = t.pop();
                    let speed = t.pop();
                    let (p, a) = (next!(), next!());
                    // `CCobInstance::Turn`: z turns the other way; `CUnitScript::Turn`: `fabs(speed)`, `ClampRad(dest)`
                    let dest = if a == 2 { dest.wrapping_neg() } else { dest };
                    let (sp, de) = ((speed as f32 * TAANG2RAD).abs(), clamp_rad(dest as f32 * TAANG2RAD));
                    self.add_anim(Kind::Turn, p, a, sp, de, 0.0);
                }
                op::GET => {
                    let r5 = t.pop();
                    let r4 = t.pop();
                    let r3 = t.pop();
                    let r2 = t.pop();
                    let r1 = t.pop();
                    let v = if (val::LUA0..=val::LUA9).contains(&r1) {
                        t.lua[(r1 - val::LUA0) as usize]
                    } else {
                        self.get(r1, r2, r3, r4, r5)
                    };
                    t.data.push(v);
                }
                op::ADD => {
                    let r2 = t.pop();
                    let r1 = t.pop();
                    t.data.push(r1.wrapping_add(r2));
                }
                op::SUB => {
                    let r2 = t.pop();
                    let r1 = t.pop();
                    t.data.push(r1.wrapping_sub(r2));
                }
                op::DIV => {
                    let r2 = t.pop();
                    let r1 = t.pop();
                    let v = if r2 != 0 {
                        r1.wrapping_div(r2)
                    } else {
                        // the engine's "infinity"
                        self.error("division by zero");
                        1000
                    };
                    t.data.push(v);
                }
                op::MOD => {
                    let r2 = t.pop();
                    let r1 = t.pop();
                    let v = if r2 != 0 {
                        r1.wrapping_rem(r2)
                    } else {
                        self.error("modulo division by zero");
                        0
                    };
                    t.data.push(v);
                }
                op::MOVE => {
                    let (p, a) = (next!(), next!());
                    let dest = t.pop();
                    let speed = t.pop();
                    // `CCobInstance::Move`: x moves the other way
                    let dest = if a == 0 { dest.wrapping_neg() } else { dest };
                    let (sp, de) = ((speed as f32 * COBSCALE_INV).abs(), dest as f32 * COBSCALE_INV);
                    self.add_anim(Kind::Move, p, a, sp, de, 0.0);
                }
                op::MOVE_NOW => {
                    let (p, a) = (next!(), next!());
                    let dest = t.pop();
                    let dest = if a == 0 { dest.wrapping_neg() } else { dest };
                    match self.pieces.get_mut(p as usize).and_then(|pc| pc.pos.get_mut(a as usize)) {
                        Some(v) => *v = dest as f32 * COBSCALE_INV,
                        None => self.error("move-now of a piece that is not there"),
                    }
                }
                op::TURN_NOW => {
                    let (p, a) = (next!(), next!());
                    let dest = t.pop();
                    let dest = if a == 2 { dest.wrapping_neg() } else { dest };
                    // `CUnitScript::TurnNow`: the pose only (clamped); a turn under way goes on
                    match self.pieces.get_mut(p as usize).and_then(|pc| pc.rot.get_mut(a as usize)) {
                        Some(v) => *v = clamp_rad(dest as f32 * TAANG2RAD),
                        None => self.error("turn-now of a piece that is not there"),
                    }
                }
                op::SCALE => {
                    let p = next!();
                    let dest = t.pop();
                    let speed = t.pop();
                    let (sp, de) = ((speed as f32 * COBSCALE_INV).abs(), dest as f32 * COBSCALE_INV);
                    self.add_anim(Kind::Scale, p, -1, sp, de, 0.0);
                }
                op::SCALE_NOW => {
                    let p = next!();
                    let dest = t.pop();
                    match self.pieces.get_mut(p as usize) {
                        Some(pc) => pc.scale = dest as f32 * COBSCALE_INV,
                        None => self.error("scale-now of a piece that is not there"),
                    }
                }
                op::WAIT_TURN | op::WAIT_MOVE => {
                    let (p, a) = (next!(), next!());
                    let kind = if opcode == op::WAIT_TURN { Kind::Turn } else { Kind::Move };
                    if self.needs_wait(kind, p, a) {
                        t.state = if kind == Kind::Turn { State::WaitTurn } else { State::WaitMove };
                        t.wait_piece = p;
                        t.wait_axis = a;
                        return true;
                    }
                }
                op::WAIT_SCALE => {
                    let p = next!();
                    if self.needs_wait(Kind::Scale, p, -1) {
                        t.state = State::WaitScale;
                        t.wait_piece = p;
                        t.wait_axis = -1;
                        return true;
                    }
                }
                op::SET => {
                    let v = t.pop();
                    let c = t.pop();
                    if (val::LUA0..=val::LUA9).contains(&c) {
                        t.lua[(c - val::LUA0) as usize] = v;
                    } else {
                        self.set(c, v);
                    }
                }
                op::ATTACH => {
                    t.pop();
                    t.pop();
                    t.pop();
                }
                op::DROP => {
                    t.pop();
                }
                op::LOGICAL_NOT => {
                    let a = t.pop();
                    t.data.push((a == 0) as i32);
                }
                op::LOGICAL_AND => {
                    let (a, b) = (t.pop(), t.pop());
                    t.data.push((a != 0 && b != 0) as i32);
                }
                op::LOGICAL_OR => {
                    let (a, b) = (t.pop(), t.pop());
                    t.data.push((a != 0 || b != 0) as i32);
                }
                op::LOGICAL_XOR => {
                    let (a, b) = (t.pop(), t.pop());
                    t.data.push(((a != 0) ^ (b != 0)) as i32);
                }
                op::HIDE | op::SHOW => {
                    // a flare shown in a Fire script is the same `show` to the timing
                    let p = next!();
                    match self.pieces.get_mut(p as usize) {
                        Some(pc) => pc.visible = opcode == op::SHOW,
                        None => self.error("show/hide of a piece that is not there"),
                    }
                }
                _ => {
                    self.error(&format!("unknown opcode {opcode:#x} at word {}", t.pc - 1));
                    t.state = State::Dead;
                    return false;
                }
            }
        }
        // out of the loop only by a signal to itself
        t.state != State::Dead
    }

    /// `CCobInstance::Signal`: every registered thread whose mask shares a bit dies at the next `ProcessQueuedThreads`
    fn signal(&mut self, s: i32) {
        for t in &mut self.threads {
            // -1: the running thread's empty slot
            if t.id == -1 || s & t.mask == 0 {
                continue;
            }
            t.state = State::Dead;
            self.removed.push(t.id);
        }
    }

    // ---------------------------------------------------------------- animation (`CUnitScript`)

    fn find_anim(&self, kind: Kind, piece: i32, axis: i32) -> Option<usize> {
        self.anims.iter().position(|a| a.kind == kind && a.piece == piece && a.axis == axis)
    }

    /// `CUnitScript::RemoveAnim`: a thread waiting on it is let go
    fn remove_anim(&mut self, i: usize) {
        let a = self.anims.swap_remove(i);
        if a.waiting {
            self.anim_finished(a.kind, a.piece, a.axis);
        }
    }

    /// `CUnitScript::AddAnim`: a turn replaces a spin of the same axis and a spin a turn; one of the same kind is
    /// overwritten and starts again (a thread waiting on it now waits on the new one)
    fn add_anim(&mut self, kind: Kind, piece: i32, axis: i32, speed: f32, dest: f32, accel: f32) {
        if piece < 0 || piece as usize >= self.pieces.len() {
            self.error("AddAnim: invalid script piece index");
            return;
        }
        let over = match kind {
            Kind::Turn => self.find_anim(Kind::Spin, piece, axis),
            Kind::Spin => self.find_anim(Kind::Turn, piece, axis),
            _ => None,
        };
        if let Some(i) = over {
            self.remove_anim(i);
        }
        let i = match self.find_anim(kind, piece, axis) {
            Some(i) => i,
            None => {
                self.anims.push(Anim { kind, axis, piece, speed: 0.0, dest: 0.0, accel: 0.0, done: false, waiting: false });
                self.anims.len() - 1
            }
        };
        let a = &mut self.anims[i];
        a.dest = dest;
        a.speed = speed;
        a.accel = accel;
        a.done = false;
    }

    /// `CUnitScript::Spin`: a spin under way changes its target speed (at once without an acceleration); a new one
    /// starts at its speed, or from 0 with its acceleration
    fn spin(&mut self, piece: i32, axis: i32, speed: f32, accel: f32) {
        if let Some(i) = self.find_anim(Kind::Spin, piece, axis) {
            let a = &mut self.anims[i];
            a.dest = speed;
            if accel > 0.0 {
                a.accel = accel;
            } else {
                a.speed = speed;
                a.accel = 0.0;
            }
            return;
        }
        if accel <= 0.0 {
            self.add_anim(Kind::Spin, piece, axis, speed, speed, 0.0);
        } else {
            self.add_anim(Kind::Spin, piece, axis, 0.0, speed, accel);
        }
    }

    /// `CUnitScript::StopSpin`: without a deceleration it stops at once
    fn stop_spin(&mut self, piece: i32, axis: i32, decel: f32) {
        let Some(i) = self.find_anim(Kind::Spin, piece, axis) else { return };
        if decel <= 0.0 {
            self.remove_anim(i);
        } else {
            self.anims[i].dest = 0.0;
            self.anims[i].accel = decel;
        }
    }

    /// `CUnitScript::NeedsWait`: wait only on an animation under way, and mark it waited on
    fn needs_wait(&mut self, kind: Kind, piece: i32, axis: i32) -> bool {
        match self.find_anim(kind, piece, axis) {
            Some(i) if !self.anims[i].done => {
                self.anims[i].waiting = true;
                true
            }
            _ => false,
        }
    }

    /// `CCobInstance::AnimFinished` -> `CCobThread::AnimFinished`: a registered thread waiting on it goes on the
    /// waiting list
    fn anim_finished(&mut self, kind: Kind, piece: i32, axis: i32) {
        for t in &mut self.threads {
            if t.wait_piece != piece || t.wait_axis != axis {
                continue;
            }
            let fits = matches!(
                (t.state, kind),
                (State::WaitMove, Kind::Move) | (State::WaitTurn, Kind::Turn) | (State::WaitScale, Kind::Scale)
            );
            if !fits {
                continue;
            }
            t.state = State::Run;
            t.wait_piece = -1;
            t.wait_axis = -1;
            self.waiting.push(t.id);
        }
    }

    /// `CUnitScript::TickAllAnims`: sorted by (piece, kind, axis), every animation steps one frame (per-second speeds
    /// over `tickRate`); the finished ones leave, those waited on kept for `TickAnimFinished`
    fn tick_anims(&mut self) {
        self.done.clear();
        if self.anims.is_empty() {
            return;
        }
        self.anims.sort_unstable_by_key(|a| (a.piece, a.kind, a.axis));
        let rate = TICK_RATE as f32;
        for a in self.anims.iter_mut() {
            let pc = &mut self.pieces[a.piece as usize];
            let fin = match a.kind {
                Kind::Move => move_toward(&mut pc.pos[a.axis as usize], a.dest, a.speed / rate),
                // `TickTurnAnim`, `TickSpinAnim`: the angle is clamped into a turn first
                Kind::Turn => {
                    let r = &mut pc.rot[a.axis as usize];
                    *r = clamp_rad(*r);
                    turn_toward(r, a.dest, a.speed / rate)
                }
                Kind::Spin => {
                    let r = &mut pc.rot[a.axis as usize];
                    *r = clamp_rad(*r);
                    do_spin(r, a.dest, &mut a.speed, a.accel, TICK_RATE)
                }
                Kind::Scale => move_toward(&mut pc.scale, a.dest, a.speed / rate),
            };
            a.done |= fin;
            if a.done && a.waiting {
                self.done.push(*a);
            }
        }
        self.anims.retain(|a| !a.done);
    }

    // ---------------------------------------------------------------- unit values (`GetUnitVal`, `SetUnitVal`)

    /// A held value; one the caller never supplied reads 0 and is counted blind
    fn held(&mut self, code: i32) -> i32 {
        match self.known.get(code as usize) {
            Some(true) => self.vals[code as usize],
            _ => {
                count(&mut self.blind.gets, code);
                0
            }
        }
    }

    /// `CUnitScript::GetUnitVal`: pure arithmetic as the engine computes it; the unit's own values as held; what is about
    /// another unit (an id given), the model or the map is blind
    pub fn get(&mut self, code: i32, p1: i32, p2: i32, _p3: i32, _p4: i32) -> i32 {
        use val::*;
        match code {
            ATAN => (RAD2TAANG * (p1 as f32).atan2(p2 as f32)) as i32,
            HYPOT => (p1 as f32).hypot(p2 as f32) as i32,
            XZ_HYPOT => ((unpack_x(p1) as f32).hypot(unpack_z(p1) as f32) * COBSCALE as f32) as i32,
            XZ_ATAN => {
                let h = self.held(HEADING);
                (RAD2TAANG * (unpack_x(p1) as f32).atan2(unpack_z(p1) as f32) + COBSCALE_HALF as f32 - h as f32) as i32
            }
            COB_MIN => p1.min(p2),
            COB_MAX => p1.max(p2),
            ABS => p1.wrapping_abs(),
            KSIN => (1024.0 * (TAANG2RAD * p1 as f32).sin()) as i32,
            KCOS => (1024.0 * (TAANG2RAD * p1 as f32).cos()) as i32,
            KTAN => nan0(1024.0 * (TAANG2RAD * p1 as f32).tan()),
            SQRT => nan0((p1 as f32).sqrt()),
            POW => nan0((p1 as f32 * COBSCALE_INV).powf(p2 as f32 * COBSCALE_INV) * COBSCALE as f32),
            // `GetUnitVal` answers 0 to these
            BUGGER_OFF | ON_ROAD | PRINT => 0,
            GAME_FRAME => self.frame,
            // another unit's, when p1 names one
            HEALTH | UNIT_XZ | UNIT_Y | UNIT_HEIGHT | HEADING if p1 > 0 => {
                count(&mut self.blind.gets, code);
                0
            }
            // about another unit, the model or the map
            UNIT_TEAM | UNIT_ALLIED | UNIT_BUILD_PERCENT_LEFT | PIECE_XZ | PIECE_Y | PIECE_HEADING | PIECE_PITCH
            | GROUND_HEIGHT | GROUND_WATER_HEIGHT | PLAY_SOUND => {
                count(&mut self.blind.gets, code);
                0
            }
            _ => self.held(code),
        }
    }

    /// `CUnitScript::SetUnitVal`, the unit's side: the flags hold `param != 0`; YARD_OPEN changes only when the yard can
    /// (`CanOpenYard`/`CanCloseYard`, the caller's `yard_blocked`); the standing orders only in range; codes the
    /// engine does not set are ignored; others are held as given. The engine's side effects are the caller's, read
    /// from [`Cob::sets`]
    fn set(&mut self, code: i32, v: i32) {
        use val::*;
        let held = match code {
            INBUILDSTANCE | BUSY | ARMORED | ACTIVATION => Some((v != 0) as i32),
            YARD_OPEN if !self.yard_blocked => Some((v != 0) as i32),
            YARD_OPEN | BUGGER_OFF => None,
            STANDINGMOVEORDERS if (0..=2).contains(&v) => Some(v),
            STANDINGFIREORDERS if (0..=3).contains(&v) => Some(v),
            STANDINGMOVEORDERS | STANDINGFIREORDERS => None,
            HEALTH | PIECE_XZ | PIECE_Y | UNIT_XZ | UNIT_Y | UNIT_HEIGHT | XZ_ATAN | XZ_HYPOT | ATAN | HYPOT
            | GROUND_HEIGHT | GROUND_WATER_HEIGHT | BUILD_PERCENT_LEFT => None,
            c if (c as usize) < VALS && val::name(c) != "?" => Some(v),
            _ => {
                count(&mut self.blind.sets, code);
                None
            }
        };
        if let Some(h) = held {
            self.vals[code as usize] = h;
            self.known[code as usize] = true;
        }
        self.sets.push(Set { frame: self.frame, code, given: v, held: self.value(code) });
    }
}

/// `CobInstance.cpp` `RadAngleToCobShort`: radians to a 16-bit angle, through int so the wrap is defined
pub fn rad_to_cob_short(rad: f32) -> i32 {
    (rad * RAD2TAANG) as i32 as i16 as i32
}

/// The `isnan` guards of `GetUnitVal`'s KTAN, SQRT and POW
fn nan0(r: f32) -> i32 {
    if r.is_nan() {
        0
    } else {
        r as i32
    }
}

/// `CobInstance.h` `UNPACKX`, `UNPACKZ`
fn unpack_x(xz: i32) -> i32 {
    ((xz as u32) >> 16) as u16 as i16 as i32
}
fn unpack_z(xz: i32) -> i32 {
    ((xz as u32) & 0xffff) as u16 as i16 as i32
}

/// `SpringMath.inl` `ClampRad`: the arithmetic modulus into [0, 2pi)
fn clamp_rad(f: f32) -> f32 {
    let f = f + 0.0;
    f - TWOPI * (f / TWOPI).floor()
}

/// `SpringMath.h` `Sign`: zero counts as negative
fn sign(v: f32) -> f32 {
    if v > 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// `CUnitScript::MoveToward` (and `ScaleToward`, its copy)
fn move_toward(cur: &mut f32, dest: f32, speed: f32) -> bool {
    let delta = dest - *cur;
    if delta.abs() <= speed {
        *cur = dest;
        return true;
    }
    *cur += speed * sign(delta);
    false
}

/// `CUnitScript::TurnToward`: the short way round
fn turn_toward(cur: &mut f32, dest: f32, speed: f32) -> bool {
    // C `fmodf` is Rust's float `%` (the remainder, with the dividend's sign)
    let delta = (dest - *cur + THREEPI) % TWOPI - PI;
    if delta.abs() <= speed {
        *cur = dest;
        return true;
    }
    *cur = clamp_rad(*cur + speed * sign(delta));
    false
}

/// `CUnitScript::DoSpin`: the speed eases to its target; done only once stopped
fn do_spin(cur: &mut f32, dest: f32, speed: &mut f32, accel: f32, divisor: i32) -> bool {
    let delta = dest - *speed;
    if delta.abs() <= accel {
        *speed = dest;
        if *speed == 0.0 {
            return true;
        }
    } else {
        // accelerations are per frame at GAME_SPEED
        *speed += accel * (GAME_SPEED as f32 / divisor as f32) * sign(delta);
    }
    *cur = clamp_rad(*cur + *speed / divisor as f32);
    false
}
