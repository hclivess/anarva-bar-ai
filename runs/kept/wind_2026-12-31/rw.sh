until grep -q "po *[0-9.]* *games 5" "C:\Users\CYPHER~1\AppData\Local\Temp/po.log" || ! grep -q . "C:\Users\CYPHER~1\AppData\Local\Temp/po.log"; do sleep 20; done
cd /c/Users/cyphernormie/bar; export PYTHONUTF8=1 MSYS_NO_PATHCONV=1; T=$(cygpath -m "$TEMP"); BB=C:/Users/cyphernormie/bar/runs/sim/barb_det_root/recoil_2026.09.03/AI/Skirmish/BARb/stable; cd core-rs
for s in 1 2 3 4 5 6 7 8; do for tp in 251 243 187; do for v in rw; do
python -I ../runs/sim/idle.py "$T/play_$v.exe" ../runs/v1a$tp/g00/tape_0.txt ../runs/sim/tn_${tp}_${v}_$s --minutes 15 --bonus 0 --barb $BB --barb-profile hard_aggressive --seed $s --barb-seed $s > "$TEMP/tn.out" 2>&1; done; done; echo "seed $s $(date +%T)"; done
cd ..; python -I -X utf8 tools/score.py fr=sim/tn_251_fr_,sim/tn_243_fr_,sim/tn_187_fr_ rw=sim/tn_251_rw_,sim/tn_243_rw_,sim/tn_187_rw_ 2>&1 | head -c 2500; echo; echo ONEDONE
cd core-rs; for s in 1 2 3 4 5; do for v in rw; do
 python -I ../runs/sim/idle.py "$T/play_$v.exe" ../runs/v1a254/g00/tape_0.txt ../runs/sim/es_${v}_$s --teams 8 --minutes 20 --barb $BB --barb-profile hard_aggressive --bonus 0 --seed $s --barb-seed $s > "$TEMP/es_$v$s.out" 2>&1; echo "$v $s exit $? $(date +%T)"
done; done; cd ..
python -I -X utf8 tools/score.py hit=sim/es_hit_ rw=sim/es_rw_ 2>&1 | head -c 3000
