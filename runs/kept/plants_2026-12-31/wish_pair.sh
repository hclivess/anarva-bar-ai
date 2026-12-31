cd /c/Users/cyphernormie/bar; export PYTHONUTF8=1 MSYS_NO_PATHCONV=1; T=$(cygpath -m "$TEMP")
BB=C:/Users/cyphernormie/bar/runs/sim/barb_det_root/recoil_2026.09.03/AI/Skirmish/BARb/stable; cd core-rs
for s in 1 2 3 4; do for v in shot2 wish; do
 python -I ../runs/sim/idle.py "$T/play_$v.exe" ../runs/v1a252/g00/tape_0.txt ../runs/sim/pw_${v}_$s --teams 8 --minutes 15 --barb $BB --barb-profile hard_aggressive --bonus 0 --seed $s --barb-seed $s > "$TEMP/pw_$v$s.out" 2>&1; echo "$v $s exit $? $(date +%T)"
done; done; cd ..
python -I -X utf8 tools/score.py old=sim/pw_shot2_ new=sim/pw_wish_ 2>&1 | head -c 3000
