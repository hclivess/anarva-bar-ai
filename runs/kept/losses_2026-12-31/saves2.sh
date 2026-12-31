cd /c/Users/cyphernormie/bar; export PYTHONUTF8=1 MSYS_NO_PATHCONV=1; T=$(cygpath -m "$TEMP")
BB=C:/Users/cyphernormie/bar/runs/sim/barb_det_root/recoil_2026.09.03/AI/Skirmish/BARb/stable; cd core-rs
while MSYS_NO_PATHCONV=1 tasklist /NH | grep -q "^play_"; do sleep 3; done
for s in 1 2 3 4 5; do for v in saves roll; do
 case "$v$s" in roll1|roll2|saves1|saves2) continue;; esac; python -I ../runs/sim/idle.py "$T/play_$v.exe" ../runs/v1a254/g00/tape_0.txt ../runs/sim/es_${v}_$s --teams 8 --minutes 20 --barb $BB --barb-profile hard_aggressive --bonus 0 --seed $s --barb-seed $s > "$TEMP/es_$v$s.out" 2>&1; echo "$v $s exit $? $(date +%T)"
done; done; cd ..
python -I -X utf8 tools/score.py roll=sim/es_roll_ saves=sim/es_saves_ 2>&1 | head -c 3000
