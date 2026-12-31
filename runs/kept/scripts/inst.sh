# usage: inst.sh <name>: build main, back the installed DLL up, install, verify, e2e
B=/c/Users/cyphernormie/bar; S="$TEMP/claude/1f222efd237d084e/86fe93c2-078f-475e-8ff2-9eaa6c754784/scratchpad"; export PATH=$PATH:/c/Users/cyphernormie/.cargo/bin
D=/c/Hry/Beyond-All-Reason/data/AI/Skirmish/Anarva/stable/SkirmishAI.dll
git -C "$S/bar_real" checkout -q --detach main || exit 1
# files in Temp older than about a week vanish
git -C "$S/bar_real" checkout -q -- . || exit 1
cd "$S/bar_real/core-rs" && CARGO_TARGET_DIR=C:/Users/cyphernormie/bar/core-rs/target/ag_quick cargo build -q --profile quick -j 12 2>&1 | grep -E "^error" && exit 1
cd $B; mkdir -p runs/installed_before_$1; cp -n "$D" runs/installed_before_$1/
powershell -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w $S/bar_real/tools/install.ps1)" -Latest -Dll "$(cygpath -w $B/core-rs/target/ag_quick/quick/SkirmishAI.dll)" 2>&1 | tail -4 | cut -c1-300
git rev-parse --short main; sha256sum "$D" core-rs/target/ag_quick/quick/SkirmishAI.dll | cut -c1-20
PYTHONUTF8=1 python -I tools/e2e.py runs/e2e_$1 --core "$(cygpath -m "$S/bar_real/core-rs")" 2>&1 | tail -11 | cut -c1-160
