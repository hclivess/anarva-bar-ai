cd /c/Users/cyphernormie/bar; export PYTHONUTF8=1 PATH="$PATH:/c/Users/cyphernormie/.cargo/bin"
S="C:/Users/CYPHER~1/AppData/Local/Temp/claude/1f222efd237d084e/86fe93c2-078f-475e-8ff2-9eaa6c754784/scratchpad"
[ -z "$(git status --porcelain -uno)" ] || { echo UNCOMMITTED; exit 1; }
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || { echo NOT PUSHED; exit 1; }
echo CLEAN > "$TEMP/chain255.txt"
bash "$TEMP/inst.sh" v1a255 > "$TEMP/inst_v1a255.txt" 2>&1; grep -a "FAIL\|PASS" "$TEMP/inst_v1a255.txt" | tail -4 | cut -c1-300
grep -aq "PASS: 10 of 10\|9 of 10" "$TEMP/inst_v1a255.txt" || { echo INSTALL FAILED; tail -5 "$TEMP/inst_v1a255.txt" | cut -c1-300; exit 1; }
git -C "$S/bar_real" log -1 --oneline
cd "C:/Users/CYPHER~1/AppData/Local/Temp/claude/1f222efd237d084e/86fe93c2-078f-475e-8ff2-9eaa6c754784/scratchpad/bar_real" && python -I tools/swing.py C:/Users/cyphernormie/bar/runs/v1a255 --map "Salt Reef 1.1" --boxes "0,0.2,0,1;0.8,1,0,1" --side0 Armada --side1 Cortex --n0 4 --n1 4 --no-post > "$TEMP/v1a255swing.txt" 2>&1; echo "game over, exit $?"; tail -2 "$TEMP/v1a255swing.txt" | cut -c1-300; grep -a "RESULT" C:/Users/cyphernormie/bar/runs/v1a255/g00/infolog.txt | tail -1 | cut -c1-160; cat C:/Users/cyphernormie/bar/runs/v1a255/g00/HUNG 2>/dev/null; true
