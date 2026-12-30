cd /c/Users/cyphernormie/bar; export PYTHONUTF8=1 MSYS_NO_PATHCONV=1; T=$(cygpath -m "$TEMP"); BB=C:/Users/cyphernormie/bar/runs/sim/barb_det_root/recoil_2026.09.03/AI/Skirmish/BARb/stable; cd core-rs
for s in 1 2 3 4 5 6 7 8; do for tp in 251 243 187; do for v in clear shot; do
[ -d ../runs/sim/tn_${tp}_${v}_$s ] || python -I ../runs/sim/idle.py "$T/play_$v.exe" ../runs/v1a$tp/g00/tape_0.txt ../runs/sim/tn_${tp}_${v}_$s --minutes 15 --bonus 0 --barb $BB --barb-profile hard_aggressive --seed $s --barb-seed $s > "$TEMP/tn.out" 2>&1; done; done; echo "seed $s $(date +%T)"; done
