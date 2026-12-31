cd /c/Users/cyphernormie/bar; export PYTHONUTF8=1 MSYS_NO_PATHCONV=1; T=$(cygpath -m "$TEMP")
BB=C:/Users/cyphernormie/bar/runs/sim/barb_det_root/recoil_2026.09.03/AI/Skirmish/BARb/stable; cd core-rs
for s in 1 2 3 4 5 6; do for v in face; do
 python -I ../runs/sim/idle.py "$T/play_$v.exe" ../runs/v1a252/g00/tape_0.txt ../runs/sim/p20_${v}_$s --teams 8 --minutes 20 --barb $BB --barb-profile hard_aggressive --bonus 0 --seed $s --barb-seed $s > "$TEMP/p20_$v$s.out" 2>&1; echo "$v $s exit $? $(date +%T)"
done; done; cd ..
python -I -X utf8 tools/score.py roll=sim/p20_roll_ late=sim/p20_late_ owed=sim/p20_owed_ face=sim/p20_face_ 2>&1 | head -c 3000
