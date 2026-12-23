//! A skirmish AI from its own library, played in memory: BARb's `SkirmishAI.dll` loaded into the in-memory game
//! (`examples/play.rs --barb <dir>`) and given a table that answers from the world, as the engine would (owner,
//! 2026-12-09: "why do you not play against barb too in memory? you have the model and the code").
//!
//! The library is the one the engine loads (`init`, `handleEvent`, `release`, the C AI interface). Its questions go
//! through the same tape layer as ours (`tape::open_world_all`: a wrapper for every callback of the interface, not only
//! those the core calls), so the world answers what it models and every other question is counted as a miss
//! (`tape::misses`). Its orders reach the world through `Engine_handleCommand` as ours do. What the engine gives an AI
//! from its install (its data dir, its options, its files) is answered here from the install itself.
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_short, c_void, CStr, CString};
use std::path::{Path, PathBuf};

use crate::ffi::callback::SSkirmishAICallback;
use crate::ffi::events::*;

type Init = unsafe extern "C" fn(c_int, *const SSkirmishAICallback) -> c_int;
type Handle = unsafe extern "C" fn(c_int, c_int, *const c_void) -> c_int;

/// The system's own library loader. Windows' calls stood here for every system, and the Linux release did not link
/// (no kernel32 there): each system's are its own, gated
#[cfg(windows)]
mod sys {
    use super::*;

    pub const LIBRARY: &str = "SkirmishAI.dll";

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(p: *const u16) -> *mut c_void;
        fn GetProcAddress(h: *mut c_void, n: *const c_char) -> *mut c_void;
        fn AddVectoredExceptionHandler(first: u32, h: unsafe extern "system" fn(*mut ExPointers) -> i32) -> *mut c_void;
    }

    /// The library at `p` loaded, its faults reported (`on_fault`); null when it can't be
    pub fn open(p: &Path) -> *mut c_void {
        let w: Vec<u16> = p.as_os_str().to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: a Windows call with a NUL-terminated wide path
        let h = unsafe { LoadLibraryW(w.as_ptr()) };
        if h.is_null() {
            return h;
        }
        // the library's extent from its PE header (SizeOfImage), for `on_fault`
        // SAFETY: `h` is a loaded module's base: a DOS header, its e_lfanew at 0x3c, the optional header's
        // SizeOfImage at +0x50 from the PE signature
        let size = unsafe { *((h as usize + *((h as usize + 0x3c) as *const u32) as usize + 0x50) as *const u32) } as usize;
        if let Ok(mut m) = MODULE.lock() {
            *m = (h as usize, h as usize + size);
        }
        // SAFETY: a process-wide handler, registered once per load
        unsafe { AddVectoredExceptionHandler(1, on_fault) };
        h
    }

    /// The symbol `n` of the loaded library `h`; null when it has none
    pub fn symbol(h: *mut c_void, n: &CStr) -> *mut c_void {
        // SAFETY: `h` came from `open`, the name is NUL-terminated
        unsafe { GetProcAddress(h, n.as_ptr()) }
    }
}

/// The same by the POSIX loader. A fault inside the hosted AI is not reported as an offset here: that report reads
/// Windows' exception records
#[cfg(not(windows))]
mod sys {
    use super::*;

    pub const LIBRARY: &str = "libSkirmishAI.so";
    /// every symbol bound at the load, so a missing one fails there (`dlfcn.h`)
    const RTLD_NOW: c_int = 2;

    // in libdl before glibc 2.34, in libc since, with an empty libdl kept for the linker
    #[link(name = "dl")]
    unsafe extern "C" {
        fn dlopen(p: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void;
    }

    pub fn open(p: &Path) -> *mut c_void {
        let Ok(p) = CString::new(p.to_string_lossy().as_bytes()) else { return std::ptr::null_mut() };
        // SAFETY: a NUL-terminated path
        unsafe { dlopen(p.as_ptr(), RTLD_NOW) }
    }

    pub fn symbol(h: *mut c_void, n: &CStr) -> *mut c_void {
        // SAFETY: `h` came from `open`, the name is NUL-terminated
        unsafe { dlsym(h, n.as_ptr()) }
    }
}

/// What the engine gives an AI from its install: its own dir, a dir it may write, the game's data dirs (files it reads
/// by the game's names), its info and the options the start script set for it
struct Install {
    dir: PathBuf,
    write: PathBuf,
    data: Vec<PathBuf>,
    info: Vec<(CString, CString)>,
    opts: Vec<(CString, CString)>,
    /// strings handed out stay alive while the AI runs
    keep: Vec<CString>,
    /// the files asked for, for the run's record
    files: Vec<String>,
}

#[cfg(windows)]
#[repr(C)]
struct ExRecord {
    code: u32,
    flags: u32,
    next: *mut ExRecord,
    address: *mut c_void,
    n: u32,
    info: [usize; 15],
}
#[cfg(windows)]
#[repr(C)]
struct ExPointers {
    record: *mut ExRecord,
    context: *mut c_void,
}
/// the hosted library's base and end, for the crash report
#[cfg(windows)]
static MODULE: std::sync::Mutex<(usize, usize)> = std::sync::Mutex::new((0, 0));

/// A fault inside a hosted AI is reported as an offset into its library (a debugger-free way to find what it read
/// wrong); C++ exceptions it throws and catches itself (code 0xE06D7363) pass untouched
#[cfg(windows)]
unsafe extern "system" fn on_fault(p: *mut ExPointers) -> i32 {
    let r = &*(*p).record;
    if r.code == 0xC000_0005 || r.code == 0xC000_001D || r.code == 0xC000_0094 || r.code == 0xC000_00FD {
        let (b, e) = MODULE.lock().map(|m| *m).unwrap_or((0, 0));
        let a = r.address as usize;
        let at = if a >= b && a < e { format!("hosted AI +0x{:x}", a - b) } else { format!("0x{a:x} (outside the hosted AI)") };
        eprintln!("FAULT 0x{:08x} at {at}, {} {:x?}", r.code, if r.code == 0xC000_0005 { "access" } else { "" }, &r.info[..r.n.min(2) as usize]);
        // who called it: the stack's words that point into the hosted library, as offsets, nearest first. The offset
        // alone named `WrappUnit::GetWeapon` reading a mount at -1 (gate runs 2026-12-21, +0x2ec596, twice at 21:28)
        // but not which of BARb's paths handed it that mount. Rsp sits at 0x98 in the x64 CONTEXT
        let ctx = (*p).context as *const u8;
        if !ctx.is_null() && e > b {
            let rsp = *(ctx.add(0x98) as *const usize) as *const usize;
            let calls: Vec<String> = (0..96)
                .map(|i| *rsp.add(i))
                .filter(|&w| w >= b && w < e)
                .map(|w| format!("+0x{:x}", w - b))
                .collect();
            eprintln!("FAULT stack {}", calls.join(" "));
        }
    }
    0 // EXCEPTION_CONTINUE_SEARCH
}

thread_local! {
    static INSTALLS: RefCell<HashMap<c_int, Install>> = RefCell::new(HashMap::new());
}

fn with<R>(id: c_int, f: impl FnOnce(&mut Install) -> R) -> Option<R> {
    INSTALLS.with(|m| m.borrow_mut().get_mut(&id).map(f))
}

/// A path written into the AI's buffer, cut to its size; false when it does not fit
unsafe fn put_path(out: *mut c_char, max: c_int, p: &Path) -> bool {
    let s = p.to_string_lossy().replace('\\', "/");
    if out.is_null() || max <= 0 || s.len() + 1 > max as usize {
        return false;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(s.as_ptr() as *const c_char, out, s.len());
        *out.add(s.len()) = 0;
    }
    true
}

unsafe fn cstr<'a>(p: *const c_char) -> &'a str {
    if p.is_null() { "" } else { unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("") }
}

/// A file by the game's name: the AI's own dir, then the game's data dirs (the engine's VFS reads the same names)
fn find(i: &Install, name: &str) -> Option<PathBuf> {
    // the VFS's names: either slash, any case (the archive's are lower case)
    let name = name.replace('\\', "/").to_lowercase();
    let name = name.trim_start_matches('/');
    std::iter::once(&i.dir).chain(i.data.iter()).map(|d| d.join(name)).find(|p| p.is_file())
}

unsafe extern "C" fn h_locate(
    id: c_int,
    path: *mut c_char,
    max: c_int,
    rel: *const c_char,
    writeable: bool,
    create: bool,
    dir: bool,
    common: bool,
) -> bool {
    let rel = unsafe { cstr(rel) }.to_string();
    with(id, |i| {
        // the engine's `DataDirs_locatePath`: relative to the AI's own data dir (`common`: the AI's shared dir beside it),
        // writeable paths in the dir it may write
        let base = if writeable {
            i.write.clone()
        } else if common {
            i.dir.parent().map_or(i.dir.clone(), |p| p.join("common"))
        } else {
            i.dir.clone()
        };
        let p = base.join(&rel);
        if create {
            let d = if dir { Some(p.as_path()) } else { p.parent() };
            if let Some(d) = d {
                let _ = std::fs::create_dir_all(d);
            }
        }
        let ok = writeable || p.exists();
        if std::env::var("ANV_ASKTRACE").is_ok_and(|t| t == id.to_string()) {
            eprintln!("locate {rel:?} w={writeable} create={create} dir={dir} common={common} -> {} {ok}", p.display());
        }
        unsafe { put_path(path, max, &p) && ok }
    })
    .unwrap_or(false)
}

unsafe extern "C" fn h_roots_size(_id: c_int) -> c_int {
    1
}

unsafe extern "C" fn h_roots_dir(id: c_int, path: *mut c_char, max: c_int, idx: c_int) -> bool {
    with(id, |i| idx == 0 && unsafe { put_path(path, max, &i.write) }).unwrap_or(false)
}

unsafe extern "C" fn h_roots_locate(
    id: c_int,
    path: *mut c_char,
    max: c_int,
    rel: *const c_char,
    _w: bool,
    create: bool,
    dir: bool,
) -> bool {
    let rel = unsafe { cstr(rel) }.to_string();
    with(id, |i| {
        let p = i.write.join(&rel);
        if create {
            let d = if dir { Some(p.as_path()) } else { p.parent() };
            if let Some(d) = d {
                let _ = std::fs::create_dir_all(d);
            }
        }
        unsafe { put_path(path, max, &p) }
    })
    .unwrap_or(false)
}

fn keep(i: &mut Install, s: String) -> *const c_char {
    let c = CString::new(s).unwrap_or_default();
    let p = c.as_ptr();
    i.keep.push(c);
    p
}

unsafe extern "C" fn h_write_dir(id: c_int) -> *const c_char {
    with(id, |i| {
        let s = format!("{}/", i.write.to_string_lossy().replace('\\', "/"));
        keep(i, s)
    })
    .unwrap_or(std::ptr::null())
}

unsafe extern "C" fn h_config_dir(id: c_int) -> *const c_char {
    with(id, |i| {
        let s = format!("{}/", i.dir.to_string_lossy().replace('\\', "/"));
        keep(i, s)
    })
    .unwrap_or(std::ptr::null())
}

unsafe extern "C" fn h_sep(_id: c_int) -> c_char {
    b'/' as c_char
}

unsafe extern "C" fn h_file_size(id: c_int, name: *const c_char) -> c_int {
    let n = unsafe { cstr(name) }.to_string();
    with(id, |i| {
        let f = find(i, &n);
        if std::env::var("ANV_ASKTRACE").is_ok_and(|t| t == id.to_string()) {
            eprintln!("file {n:?} -> {f:?}");
        }
        i.files.push(format!("{n} -> {}", f.as_ref().map_or("missing".into(), |p| p.display().to_string())));
        f.and_then(|p| std::fs::metadata(p).ok()).map_or(-1, |m| m.len() as c_int)
    })
    .unwrap_or(-1)
}

unsafe extern "C" fn h_file_content(id: c_int, name: *const c_char, buf: *mut c_void, len: c_int) -> bool {
    let n = unsafe { cstr(name) }.to_string();
    with(id, |i| {
        let Some(b) = find(i, &n).and_then(|p| std::fs::read(p).ok()) else { return false };
        if buf.is_null() || (len as usize) < b.len() {
            return false;
        }
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), buf as *mut u8, b.len()) };
        true
    })
    .unwrap_or(false)
}

fn pair_at(v: &[(CString, CString)], k: c_int, key: bool) -> *const c_char {
    v.get(k as usize).map_or(std::ptr::null(), |(a, b)| if key { a.as_ptr() } else { b.as_ptr() })
}

fn by_key(v: &[(CString, CString)], k: &str) -> *const c_char {
    v.iter().find(|(a, _)| a.to_str().is_ok_and(|a| a.eq_ignore_ascii_case(k))).map_or(std::ptr::null(), |(_, b)| b.as_ptr())
}

unsafe extern "C" fn h_info_size(id: c_int) -> c_int {
    with(id, |i| i.info.len() as c_int).unwrap_or(0)
}
unsafe extern "C" fn h_info_key(id: c_int, k: c_int) -> *const c_char {
    with(id, |i| pair_at(&i.info, k, true)).unwrap_or(std::ptr::null())
}
unsafe extern "C" fn h_info_value(id: c_int, k: c_int) -> *const c_char {
    with(id, |i| pair_at(&i.info, k, false)).unwrap_or(std::ptr::null())
}
unsafe extern "C" fn h_info_description(_id: c_int, _k: c_int) -> *const c_char {
    c"".as_ptr()
}
unsafe extern "C" fn h_info_by_key(id: c_int, k: *const c_char) -> *const c_char {
    let k = unsafe { cstr(k) }.to_string();
    with(id, |i| by_key(&i.info, &k)).unwrap_or(std::ptr::null())
}
unsafe extern "C" fn h_opt_size(id: c_int) -> c_int {
    with(id, |i| i.opts.len() as c_int).unwrap_or(0)
}
unsafe extern "C" fn h_opt_key(id: c_int, k: c_int) -> *const c_char {
    with(id, |i| pair_at(&i.opts, k, true)).unwrap_or(std::ptr::null())
}
unsafe extern "C" fn h_opt_value(id: c_int, k: c_int) -> *const c_char {
    with(id, |i| pair_at(&i.opts, k, false)).unwrap_or(std::ptr::null())
}
unsafe extern "C" fn h_opt_by_key(id: c_int, k: *const c_char) -> *const c_char {
    let k = unsafe { cstr(k) }.to_string();
    with(id, |i| by_key(&i.opts, &k)).unwrap_or(std::ptr::null())
}

// calls the world has no model for and the generated layer can't wrap (an out-buffer of chars or shorts): answered
// empty, as a miss would be
unsafe extern "C" fn h_exec(_id: c_int, _u: c_int, _g: c_int, _d: *mut c_void) -> c_int {
    -1
}
unsafe extern "C" fn h_team_color(_id: c_int, _t: c_int, out: *mut c_short) {
    if !out.is_null() {
        unsafe { std::ptr::write_bytes(out, 0, 3) };
    }
}
unsafe extern "C" fn h_category_name(_id: c_int, _f: c_int, name: *mut c_char, max: c_int) {
    if !name.is_null() && max > 0 {
        unsafe { *name = 0 };
    }
}
unsafe extern "C" fn h_point_color(_id: c_int, _p: c_int, out: *mut c_short) {
    if !out.is_null() {
        unsafe { std::ptr::write_bytes(out, 0, 3) };
    }
}

unsafe extern "C" fn h_team(id: c_int) -> c_int {
    id
}

/// The engine's version, as the install's engine dir names it (`recoil_2026.09.03`: major 2026, minor 09, patch 03)
fn ver(id: c_int, part: usize) -> *const c_char {
    with(id, |i| {
        let v = i.dir.ancestors().filter_map(|a| a.file_name()?.to_str()?.strip_prefix("recoil_").map(String::from)).next();
        let v = v.unwrap_or_default();
        let s = match part {
            0..=2 => v.split('.').nth(part).unwrap_or("").to_string(),
            _ => v.clone(),
        };
        keep(i, s)
    })
    .unwrap_or(std::ptr::null())
}
unsafe extern "C" fn h_v_major(id: c_int) -> *const c_char {
    ver(id, 0)
}
unsafe extern "C" fn h_v_minor(id: c_int) -> *const c_char {
    ver(id, 1)
}
unsafe extern "C" fn h_v_patch(id: c_int) -> *const c_char {
    ver(id, 2)
}
unsafe extern "C" fn h_v_full(id: c_int) -> *const c_char {
    ver(id, 3)
}

// the game's names, as the engine gives them for BAR (`using game "Beyond All Reason test-..."`, short name BYAR)
unsafe extern "C" fn h_mod_short(_id: c_int) -> *const c_char {
    c"BYAR".as_ptr()
}
unsafe extern "C" fn h_mod_human(_id: c_int) -> *const c_char {
    c"Beyond All Reason".as_ptr()
}

/// An AI played from its own library
pub struct Hosted {
    pub id: c_int,
    init: Init,
    handle: Handle,
    pub cb: &'static SSkirmishAICallback,
}

impl Hosted {
    /// Loads the AI library in `dir` (`sys::LIBRARY`) for AI `id`, its table `world` (the in-memory world's, every callback wrapped) with the
    /// install's own answers put in. `data`: the game's data dirs, for the files it reads by the game's names; `opts`:
    /// the options the start script gives it
    pub fn load(
        id: c_int,
        dir: &Path,
        write: &Path,
        data: Vec<PathBuf>,
        opts: Vec<(String, String)>,
        world: &'static SSkirmishAICallback,
    ) -> Result<Hosted, String> {
        let dll = dir.join(sys::LIBRARY);
        let h = sys::open(&dll);
        if h.is_null() {
            return Err(format!("can't load {}", dll.display()));
        }
        let (i, e) = (sys::symbol(h, c"init"), sys::symbol(h, c"handleEvent"));
        if i.is_null() || e.is_null() {
            return Err(format!("{} has no init/handleEvent", dll.display()));
        }
        let _ = std::fs::create_dir_all(write);
        let short = dir.parent().and_then(|p| p.file_name()).map_or("AI".into(), |s| s.to_string_lossy().to_string());
        let version = dir.file_name().map_or("".into(), |s| s.to_string_lossy().to_string());
        let ds = |p: &Path| format!("{}", p.to_string_lossy().replace('\\', "/"));
        let info: Vec<(CString, CString)> = [
            ("shortName", short.clone()),
            ("version", version),
            ("name", short),
            ("dataDir", ds(dir)),
            ("dataDirCommon", ds(&dir.parent().map_or(dir.to_path_buf(), |p| p.join("common")))),
        ]
        .into_iter()
        .map(|(k, v)| (CString::new(k).unwrap_or_default(), CString::new(v).unwrap_or_default()))
        .collect();
        let opts = opts.into_iter().map(|(k, v)| (CString::new(k).unwrap_or_default(), CString::new(v).unwrap_or_default())).collect();
        INSTALLS.with(|m| {
            m.borrow_mut().insert(
                id,
                Install { dir: dir.to_path_buf(), write: write.to_path_buf(), data, info, opts, keep: vec![], files: vec![] },
            )
        });
        // SAFETY: the table is plain function pointers; a copy patched and kept for the AI's life
        let mut c: SSkirmishAICallback = unsafe { std::ptr::read(world) };
        c.DataDirs_locatePath = Some(h_locate);
        c.DataDirs_Roots_getSize = Some(h_roots_size);
        c.DataDirs_Roots_getDir = Some(h_roots_dir);
        c.DataDirs_Roots_locatePath = Some(h_roots_locate);
        c.DataDirs_getWriteableDir = Some(h_write_dir);
        c.DataDirs_getConfigDir = Some(h_config_dir);
        c.DataDirs_getPathSeparator = Some(h_sep);
        c.File_getSize = Some(h_file_size);
        c.File_getContent = Some(h_file_content);
        c.SkirmishAI_Info_getSize = Some(h_info_size);
        c.SkirmishAI_Info_getKey = Some(h_info_key);
        c.SkirmishAI_Info_getValue = Some(h_info_value);
        c.SkirmishAI_Info_getDescription = Some(h_info_description);
        c.SkirmishAI_Info_getValueByKey = Some(h_info_by_key);
        c.SkirmishAI_OptionValues_getSize = Some(h_opt_size);
        c.SkirmishAI_OptionValues_getKey = Some(h_opt_key);
        c.SkirmishAI_OptionValues_getValue = Some(h_opt_value);
        c.SkirmishAI_OptionValues_getValueByKey = Some(h_opt_by_key);
        c.Engine_executeCommand = Some(h_exec);
        c.SkirmishAI_getTeamId = Some(h_team);
        c.Mod_getShortName = Some(h_mod_short);
        c.Mod_getHumanName = Some(h_mod_human);
        c.Engine_Version_getMajor = Some(h_v_major);
        c.Engine_Version_getMinor = Some(h_v_minor);
        c.Engine_Version_getPatchset = Some(h_v_patch);
        c.Engine_Version_getNormal = Some(h_v_full);
        c.Engine_Version_getFull = Some(h_v_full);
        c.Game_getTeamColor = Some(h_team_color);
        c.Game_getCategoryName = Some(h_category_name);
        c.Map_Point_getColor = Some(h_point_color);
        c.Map_Line_getColor = Some(h_point_color);
        {
            // every slot the AI may call answered: a null one is named here (a hosted AI calling it would crash)
            let names: Vec<&str> = include_str!("ffi/callback.rs").lines().filter_map(|l| l.trim().strip_prefix("pub ").and_then(|r| r.split_once(':')).map(|(n, _)| n)).filter(|n| !n.contains(' ')).collect();
            let n = std::mem::size_of::<SSkirmishAICallback>() / std::mem::size_of::<usize>();
            // SAFETY: the table is `n` pointer-sized Option<fn> slots
            let slots = unsafe { std::slice::from_raw_parts(&c as *const _ as *const usize, n) };
            let null: Vec<&str> = slots.iter().enumerate().filter(|(_, p)| **p == 0).map(|(i, _)| names.get(i).copied().unwrap_or("?")).collect();
            if !null.is_empty() {
                eprintln!("hosted AI {id}: {} of {n} callbacks unanswered: {null:?}", null.len());
            }
        }
        let cb: &'static SSkirmishAICallback = Box::leak(Box::new(c));
        // SAFETY: the exported symbols have the C AI interface's signatures
        let (init, handle) = unsafe { (std::mem::transmute::<*mut c_void, Init>(i), std::mem::transmute::<*mut c_void, Handle>(e)) };
        Ok(Hosted { id, init, handle, cb })
    }

    /// The engine's start of an AI: `init` with its table, then the init event
    pub fn start(&self) -> c_int {
        // its questions and orders are not ours to count (`cause::Other`)
        let _other = crate::cause::Other::new();
        let ev = SInitEvent { skirmishAIId: self.id, callback: self.cb, savedGame: false };
        // SAFETY: the AI's own entry points, called as the engine calls them
        unsafe {
            let r = (self.init)(self.id, self.cb);
            if r != 0 {
                return r;
            }
            (self.handle)(self.id, EVENT_INIT, &ev as *const _ as *const c_void)
        }
    }

    pub fn update(&self, frame: i32) -> c_int {
        // its questions and orders are not ours to count (`cause::Other`)
        let _other = crate::cause::Other::new();
        let ev = SUpdateEvent { frame };
        // SAFETY: as `start`
        unsafe { (self.handle)(self.id, EVENT_UPDATE, &ev as *const _ as *const c_void) }
    }

    /// An event as the world tells it (`[topic, fields...]`, the struct's fields in order; the tape's encoding) handed on
    /// as the engine's struct. Kinds the world never sends are passed over
    pub fn event(&self, e: &[f64]) -> c_int {
        // its questions and orders are not ours to count (`cause::Other`)
        let _other = crate::cause::Other::new();
        let t = e[0] as c_int;
        let n = &e[1..];
        let i = |k: usize| n.get(k).copied().unwrap_or(-1.0) as c_int;
        let x = |k: usize| n.get(k).copied().unwrap_or(0.0) as f32;
        let mut dir = [x(4), x(5), x(6)];
        let call = |p: *const c_void| unsafe { (self.handle)(self.id, t, p) };
        match t {
            EVENT_UNIT_CREATED => call(&SUnitCreatedEvent { unit: i(0), builder: i(1) } as *const _ as *const c_void),
            EVENT_UNIT_FINISHED => call(&SUnitFinishedEvent { unit: i(0) } as *const _ as *const c_void),
            EVENT_UNIT_IDLE => call(&SUnitIdleEvent { unit: i(0) } as *const _ as *const c_void),
            EVENT_UNIT_MOVE_FAILED => call(&SUnitMoveFailedEvent { unit: i(0) } as *const _ as *const c_void),
            EVENT_UNIT_DAMAGED => call(&SUnitDamagedEvent {
                unit: i(0),
                attacker: i(1),
                damage: x(2),
                dir_posF3: dir.as_mut_ptr(),
                weaponDefId: i(3),
                paralyzer: false,
            } as *const _ as *const c_void),
            EVENT_UNIT_DESTROYED => {
                call(&SUnitDestroyedEvent { unit: i(0), attacker: i(1), weaponDefID: i(2) } as *const _ as *const c_void)
            }
            EVENT_UNIT_GIVEN => {
                call(&SUnitGivenEvent { unitId: i(0), oldTeamId: i(1), newTeamId: i(2) } as *const _ as *const c_void)
            }
            EVENT_ENEMY_ENTER_LOS => call(&SEnemyEnterLOSEvent { enemy: i(0) } as *const _ as *const c_void),
            EVENT_ENEMY_LEAVE_LOS => call(&SEnemyLeaveLOSEvent { enemy: i(0) } as *const _ as *const c_void),
            EVENT_ENEMY_ENTER_RADAR => call(&SEnemyEnterRadarEvent { enemy: i(0) } as *const _ as *const c_void),
            EVENT_ENEMY_LEAVE_RADAR => call(&SEnemyLeaveRadarEvent { enemy: i(0) } as *const _ as *const c_void),
            EVENT_ENEMY_DAMAGED => call(&SEnemyDamagedEvent {
                enemy: i(0),
                attacker: i(1),
                damage: x(2),
                dir_posF3: dir.as_mut_ptr(),
                weaponDefId: i(3),
                paralyzer: false,
            } as *const _ as *const c_void),
            EVENT_ENEMY_DESTROYED => call(&SEnemyDestroyedEvent { enemy: i(0), attacker: i(1) } as *const _ as *const c_void),
            EVENT_WEAPON_FIRED => call(&SWeaponFiredEvent { unitId: i(0), weaponDefId: i(1) } as *const _ as *const c_void),
            EVENT_COMMAND_FINISHED => call(&SCommandFinishedEvent { unitId: i(0), commandId: i(1), commandTopicId: i(2) }
                as *const _ as *const c_void),
            EVENT_ENEMY_CREATED => call(&SEnemyCreatedEvent { enemy: i(0) } as *const _ as *const c_void),
            EVENT_ENEMY_FINISHED => call(&SEnemyFinishedEvent { enemy: i(0) } as *const _ as *const c_void),
            _ => 0,
        }
    }

    /// The files it asked for, by the game's names, and where each was found
    pub fn files(&self) -> Vec<String> {
        with(self.id, |i| i.files.clone()).unwrap_or_default()
    }
}

#[cfg(test)]
mod link_tests {
    /// Every link to kernel32 in our source is for Windows alone: gated itself, or in a module that is (the Linux release
    /// did not link)
    #[test]
    fn kernel32_is_linked_on_windows_only() {
        fn sources(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).unwrap().flatten().map(|e| e.path()) {
                if e.is_dir() {
                    sources(&e, out);
                } else if e.extension().is_some_and(|x| x == "rs") {
                    out.push(e);
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = vec![];
        sources(&root.join("src"), &mut files);
        sources(&root.join("examples"), &mut files);
        let indent = |l: &str| l.len() - l.trim_start().len();
        let mut links = 0;
        for f in files {
            let src = String::from_utf8_lossy(&std::fs::read(&f).unwrap()).into_owned();
            let lines: Vec<&str> = src.lines().collect();
            for (i, l) in lines.iter().enumerate().filter(|(_, l)| l.trim().starts_with("#[link(") && l.contains("kernel32")) {
                links += 1;
                // the line above the link, or above the module it stands in
                let module = (0..i).rev().find(|&k| !lines[k].trim().is_empty() && indent(lines[k]) < indent(l));
                let gated = [Some(i), module].into_iter().flatten().any(|k| k > 0 && lines[k - 1].trim() == "#[cfg(windows)]");
                assert!(gated, "{}:{} links kernel32 on every system", f.display(), i + 1);
            }
        }
        assert!(links > 0, "the loader's link is found");
    }
}
