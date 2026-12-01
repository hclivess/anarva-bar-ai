#!/bin/bash
# 5 games per change (owner, 2026-11-27): one at a time, swing stop, spectator notes per game.
#   tools/batch_vs_winners.sh rs087 rs088 rs089 rs090 rs091
# Each game goes through tools/swing.py, which after the game runs the post-game assessment: tools/check_game.py
# (runs/<run>/check_game.txt), a crash's frames through tools/symbolize.py, and the deep capture with the blind view
# (runs/<run>/blind.txt) - the capture's engine runs before the next game starts, never beside it.
cd "$(dirname "$0")/.." || exit 1
for r in "$@"; do
  # our own headless engine from the last game may still be closing: wait for it; the owner's client is spring.exe
  for w in $(seq 1 60); do tasklist | grep -qi "spring-headless" || break; sleep 5; done
  if tasklist | grep -iE "^spring\.exe" >/dev/null; then echo "BAR client running - stop before $r"; exit 1; fi
  rm -rf "runs/$r"
  timeout 4800 python tools/swing.py "runs/$r" --map "Comet Catcher Remake 1.8" --minutes 60 > "runs/$r.swing.txt" 2>&1
  echo "$r done: $(head -1 "runs/$r.swing.txt")"
  grep "FAIL\]" "runs/$r.swing.txt" | head -12
done
# the batch against the 1v1 winners, gaps ranked (tools/vs_winners.py) - the next change targets the first line
dirs=""; for r in "$@"; do dirs="$dirs runs/$r"; done
out="runs/vs_winners_$1-${*: -1}.txt"
python tools/vs_winners.py $dirs > "$out" 2>&1
tail -10 "$out"
