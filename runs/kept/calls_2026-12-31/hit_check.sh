cd /c/Users/cyphernormie/bar; export PYTHONUTF8=1 PATH="$PATH:/c/Users/cyphernormie/.cargo/bin"
python -I tools/comment_gate.py | tail -1; git diff --shortstat -- core-rs
(cd core-rs && cargo test --profile quick --lib -j 10 2>&1 | grep -aE "^error|^warning: unus|never used|FAILED$|test result" | head -8 | cut -c1-160)
(cd core-rs && cargo build --profile quick --example play --example decide -j 10 2>&1 | grep -E "^error" | head); cp core-rs/target/quick/examples/play.exe "$TEMP/play_hit.exe"; cp core-rs/target/quick/examples/decide.exe "$TEMP/decide_hit.exe"
cd "$TEMP"; W="$(cygpath -m "$TEMP")"; for r in 255 254; do for t in 0 1 2 3; do "$W/decide_hit.exe" C:/Users/cyphernormie/bar/runs/v1a$r/g00 --team $t --to 25:00 --grep ANV-RAIDP,ANV-HOME > hit_${r}_$t.txt 2>&1; echo $r $t calls $(grep -aE "f=[0-9]+ home n=" hit_${r}_$t.txt | wc -l) panics $(grep -ac panicked hit_${r}_$t.txt); done; grep -ahoE "RAIDP\] f=[0-9]+ stay .*: [a-z ]+" hit_${r}_?.txt | sed 's/.*s: //' | sort | uniq -c | sort -rn; done
grep -ahE "f=3(4[0-9]|5[0-8])[0-9]{2,3} " hit_255_0.txt | grep -oE "(RAIDP\] f=[0-9]+ (stay|home n)|HOME\]).*" | cut -c1-230 | head -9
