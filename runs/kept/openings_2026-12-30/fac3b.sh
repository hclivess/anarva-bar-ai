cd /c/Users/cyphernormie/bar; export PYTHONUTF8=1 MSYS_NO_PATHCONV=1; T=$(cygpath -m "$TEMP"); BB=C:/Users/cyphernormie/bar/runs/sim/barb_det_root/recoil_2026.09.03/AI/Skirmish/BARb/stable; cd core-rs
for tp in 243 245 187; do for v in oldb b; do for s in 1 2 3 4 5 6; do tasklist | grep -qiE "^(spring|Beyond)" && { echo "BAR open"; exit; }
python -I ../runs/sim/idle.py "$T/play_$v.exe" ../runs/v1a$tp/g00/tape_0.txt ../runs/sim/f3_${tp}_${v}_$s --minutes 15 --barb $BB --barb-profile hard_aggressive --seed $s --barb-seed $s > "$TEMP/f3.out" 2>&1; done; done; done; cd ..
python -I -X utf8 "$T/f3b.py"
